//! Builds the web app's offline word list and kanji list from
//! jmdict-simplified, and its example sentences from Tatoeba.
//!
//! ```text
//! cargo run -p sabi-dict-build -- jmdict-eng-common-<version>.json [kanjidic2-en-<version>.json]
//! cargo run -p sabi-dict-build -- examples jpn_indices.csv jpn_sentences.tsv eng_sentences.tsv
//! cargo run -p sabi-dict-build -- jlpt n5.csv n4.csv n3.csv n2.csv n1.csv
//! ```
//!
//! Download the `jmdict-eng-common-*.json.zip` and `kanjidic2-en-*.json.zip`
//! assets from <https://github.com/scriptin/jmdict-simplified/releases> and
//! unzip them first; give either file or both. The tool writes
//! `public/dict/jmdict-eng-common-<date>.tsv` and
//! `public/dict/kanjidic2-en-<date>.tsv`, removes older lists there, and
//! points `index.html` at the new files. The names change with every
//! dictionary date so the offline cache picks them up.
//!
//! For `examples`, download `jpn_indices.tar.bz2`,
//! `per_language/jpn/jpn_sentences.tsv.bz2` and
//! `per_language/eng/eng_sentences.tsv.bz2` from
//! <https://downloads.tatoeba.org/exports/> and unpack them. The tool
//! matches sentences to the current word list and writes
//! `public/dict/examples-tatoeba-<date>.tsv`.
//!
//! For `jlpt`, download `src/n1.csv` … `src/n5.csv` from
//! <https://github.com/jamsinclair/open-anki-jlpt-decks> (keep the names:
//! they give the level). The tool matches them to the current word list and
//! writes `public/dict/jlpt-waller-<date>-<hash>.tsv`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use sabi_core::dict::{Dictionary, HEADER, Word};
use sabi_core::examples::{self, Example, ExampleList};
use sabi_core::jlpt::{JlptList, JlptWord, best_match, clean_row, fallback_forms};
use sabi_core::romaji::to_hiragana;
use sabi_core::kanji::{self, Kanji, KanjiList};
use serde::Deserialize;
use serde::de::IgnoredAny;

const OUT_DIR: &str = "public/dict";
const INDEX_HTML: &str = "index.html";
const META_NAME: &str = "sabi-dict";
const KANJI_META_NAME: &str = "sabi-kanji";
const EXAMPLES_META_NAME: &str = "sabi-examples";
const JLPT_META_NAME: &str = "sabi-jlpt";
/// Sentences kept per word, and the longest one kept (in characters).
const MAX_EXAMPLES: usize = 3;
const MAX_SENTENCE_CHARS: usize = 45;
/// Readings and meanings kept per kanji.
const MAX_READINGS: usize = 6;
const MAX_MEANINGS: usize = 6;
/// Senses and glosses kept per word; more rarely helps a journal entry.
const MAX_SENSES: usize = 5;
const MAX_GLOSSES: usize = 5;
/// Spellings JMdict marks as search-only, irregular, outdated or rare.
const SKIP_FORM_TAGS: &[&str] = &["sK", "sk", "iK", "ik", "io", "oK", "ok", "rK"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Source {
    version: String,
    dict_date: String,
    common_only: bool,
    words: Vec<SourceWord>,
}

#[derive(Deserialize)]
struct SourceWord {
    kanji: Vec<Form>,
    kana: Vec<Form>,
    sense: Vec<Sense>,
}

#[derive(Deserialize)]
struct Form {
    text: String,
    tags: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sense {
    part_of_speech: Vec<String>,
    misc: Vec<String>,
    gloss: Vec<Gloss>,
}

#[derive(Deserialize)]
struct Gloss {
    text: String,
}

/// Just enough of a file to tell JMdict from KANJIDIC.
#[derive(Deserialize)]
struct Probe {
    words: Option<IgnoredAny>,
    characters: Option<IgnoredAny>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KanjiSource {
    version: String,
    dict_date: String,
    characters: Vec<SourceKanji>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SourceKanji {
    literal: String,
    misc: KanjiMisc,
    reading_meaning: Option<ReadingMeaning>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KanjiMisc {
    grade: Option<u8>,
    stroke_counts: Vec<u8>,
    frequency: Option<u16>,
}

#[derive(Deserialize)]
struct ReadingMeaning {
    groups: Vec<ReadingGroup>,
}

#[derive(Deserialize)]
struct ReadingGroup {
    readings: Vec<KanjiReading>,
    meanings: Vec<KanjiMeaning>,
}

#[derive(Deserialize)]
struct KanjiReading {
    #[serde(rename = "type")]
    kind: String,
    value: String,
}

#[derive(Deserialize)]
struct KanjiMeaning {
    lang: String,
    value: String,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let inputs: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if inputs.first().is_some_and(|a| a.as_os_str() == "examples") {
        return match &inputs[1..] {
            [indices, japanese, english] => build_examples(indices, japanese, english),
            _ => Err("usage: cargo run -p sabi-dict-build -- examples jpn_indices.csv jpn_sentences.tsv eng_sentences.tsv\n\
                      Download them from https://downloads.tatoeba.org/exports/"
                .into()),
        };
    }
    if inputs.first().is_some_and(|a| a.as_os_str() == "jlpt") {
        return match &inputs[1..] {
            lists if !lists.is_empty() => build_jlpt(lists),
            _ => Err("usage: cargo run -p sabi-dict-build -- jlpt n5.csv n4.csv n3.csv n2.csv n1.csv\n\
                      Download them from https://github.com/jamsinclair/open-anki-jlpt-decks/tree/main/src"
                .into()),
        };
    }
    if inputs.is_empty() {
        return Err("usage: cargo run -p sabi-dict-build -- jmdict-eng-common-<version>.json [kanjidic2-en-<version>.json]\n\
                    Download them from https://github.com/scriptin/jmdict-simplified/releases"
            .into());
    }
    let mut words = None;
    let mut kanji_raw = None;
    for input in &inputs {
        let raw = fs::read_to_string(input).map_err(|e| format!("could not read {}: {e}", input.display()))?;
        let probe: Probe =
            serde_json::from_str(&raw).map_err(|e| format!("{} is not a jmdict-simplified JSON file: {e}", input.display()))?;
        match (probe.words.is_some(), probe.characters.is_some()) {
            (true, _) => words = Some(build_words(&raw)?),
            (_, true) => kanji_raw = Some(raw),
            _ => return Err(format!("{} is neither JMdict nor KANJIDIC", input.display())),
        }
    }
    if let Some(raw) = kanji_raw {
        // Keep the kanji the word list uses, plus every school kanji.
        let words = match words {
            Some(w) => w,
            None => current_words()?,
        };
        build_kanji(&raw, &words)?;
    }
    Ok(())
}

/// Writes the word list and returns its words.
fn build_words(raw: &str) -> Result<Vec<Word>, String> {
    let source: Source = serde_json::from_str(raw).map_err(|e| format!("not a JMdict file: {e}"))?;
    if !source.common_only {
        eprintln!("note: this is the full dictionary, not the common-words file; the word list will be large");
    }

    let words: Vec<Word> = source.words.iter().filter_map(convert).collect();
    let kind = if source.common_only { "common words" } else { "all words" };
    let mut text = format!(
        "{HEADER}\n\
         # JMdict ({kind}, English), dictionary date {date}, via jmdict-simplified {version}.\n\
         # JMdict is the property of the Electronic Dictionary Research and Development Group,\n\
         # used in conformance with the Group's licence (CC BY-SA 4.0): https://www.edrdg.org/edrdg/licence.html\n\
         # Generated by crates/dict-build. Do not edit by hand.\n",
        date = source.dict_date,
        version = source.version,
    );
    for w in &words {
        text.push_str(&w.to_line());
        text.push('\n');
    }

    // Check the file reads back the same before writing it.
    let check = Dictionary::parse(&text)?;
    if check.len() != words.len() {
        return Err(format!("wrote {} words but read back {}", words.len(), check.len()));
    }

    let suffix = if source.common_only { "-common" } else { "" };
    let name = format!("jmdict-eng{suffix}-{}.tsv", source.dict_date);
    fs::create_dir_all(OUT_DIR).map_err(|e| format!("could not create {OUT_DIR}: {e}"))?;
    remove_old_lists(Path::new(OUT_DIR), "jmdict-", &name)?;
    let out = Path::new(OUT_DIR).join(&name);
    fs::write(&out, &text).map_err(|e| format!("could not write {}: {e}", out.display()))?;
    point_index_at(META_NAME, &format!("dict/{name}"))?;

    println!("{} words, {} KB → {}", words.len(), text.len() / 1024, out.display());
    Ok(words)
}

/// The words of the list `index.html` points at now.
fn current_words() -> Result<Vec<Word>, String> {
    let href = meta_content(META_NAME)?;
    let path = Path::new("public").join(&href);
    let text = fs::read_to_string(&path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
    Ok(Dictionary::parse(&text)?.words().to_vec())
}

fn build_kanji(raw: &str, words: &[Word]) -> Result<(), String> {
    let source: KanjiSource = serde_json::from_str(raw).map_err(|e| format!("not a KANJIDIC file: {e}"))?;
    let used: HashSet<char> = words.iter().flat_map(|w| w.written.iter().flat_map(|f| f.chars())).collect();

    let mut list: Vec<Kanji> = source.characters.iter().filter_map(|c| convert_kanji(c, &used)).collect();
    list.sort_by_key(|k| k.literal);
    let mut text = format!(
        "{header}\n\
         # KANJIDIC2 (English), dictionary date {date}, via jmdict-simplified {version}.\n\
         # KANJIDIC2 is the property of the Electronic Dictionary Research and Development Group,\n\
         # used in conformance with the Group's licence (CC BY-SA 4.0): https://www.edrdg.org/edrdg/licence.html\n\
         # Generated by crates/dict-build. Do not edit by hand.\n",
        header = kanji::HEADER,
        date = source.dict_date,
        version = source.version,
    );
    for k in &list {
        text.push_str(&k.to_line());
        text.push('\n');
    }
    let check = KanjiList::parse(&text)?;
    if check.len() != list.len() {
        return Err(format!("wrote {} kanji but read back {}", list.len(), check.len()));
    }

    let name = format!("kanjidic2-en-{}.tsv", source.dict_date);
    fs::create_dir_all(OUT_DIR).map_err(|e| format!("could not create {OUT_DIR}: {e}"))?;
    remove_old_lists(Path::new(OUT_DIR), "kanjidic2-", &name)?;
    let out = Path::new(OUT_DIR).join(&name);
    fs::write(&out, &text).map_err(|e| format!("could not write {}: {e}", out.display()))?;
    point_index_at(KANJI_META_NAME, &format!("dict/{name}"))?;

    let missing = used.iter().filter(|&&c| kanji::is_kanji(c) && check.get(c).is_none()).count();
    println!("{} kanji, {} KB → {} ({missing} kanji in the word list not in KANJIDIC)", list.len(), text.len() / 1024, out.display());
    Ok(())
}

fn convert_kanji(c: &SourceKanji, used: &HashSet<char>) -> Option<Kanji> {
    let mut chars = c.literal.chars();
    let literal = chars.next().filter(|_| chars.next().is_none())?;
    if !used.contains(&literal) && c.misc.grade.is_none() {
        return None;
    }
    let groups = c.reading_meaning.as_ref().map(|rm| rm.groups.as_slice()).unwrap_or_default();
    let readings = |kind: &str| -> Vec<String> {
        groups
            .iter()
            .flat_map(|g| &g.readings)
            .filter(|r| r.kind == kind)
            .map(|r| clean(&r.value))
            .take(MAX_READINGS)
            .collect()
    };
    let meanings = groups
        .iter()
        .flat_map(|g| &g.meanings)
        .filter(|m| m.lang == "en")
        .map(|m| clean(&m.value))
        .take(MAX_MEANINGS)
        .collect();
    Some(Kanji {
        literal,
        strokes: *c.misc.stroke_counts.first()?,
        grade: c.misc.grade,
        frequency: c.misc.frequency,
        on: readings("ja_on"),
        kun: readings("ja_kun"),
        meanings,
    })
}

fn convert(w: &SourceWord) -> Option<Word> {
    let keep = |f: &&Form| !f.tags.iter().any(|t| SKIP_FORM_TAGS.contains(&t.as_str()));
    let readings: Vec<String> = w.kana.iter().filter(keep).map(|f| clean(&f.text)).collect();
    let first = w.sense.first()?;
    let senses: Vec<Vec<String>> = w
        .sense
        .iter()
        .take(MAX_SENSES)
        .map(|s| s.gloss.iter().take(MAX_GLOSSES).map(|g| clean(&g.text)).filter(|g| !g.is_empty()).collect())
        .filter(|s: &Vec<String>| !s.is_empty())
        .collect();
    if readings.is_empty() || senses.is_empty() {
        return None;
    }
    Some(Word {
        written: w.kanji.iter().filter(keep).map(|f| clean(&f.text)).collect(),
        readings,
        pos: first.part_of_speech.iter().map(|p| clean(p)).collect(),
        usually_kana: first.misc.iter().any(|m| m == "uk"),
        senses,
    })
}

/// Keeps text from breaking the line format: `;` separates glosses, `|`
/// senses, tabs and newlines columns and lines, `,` part-of-speech codes.
/// Matches Tatoeba sentences to the current word list and writes the
/// example list.
fn build_examples(indices: &Path, japanese: &Path, english: &Path) -> Result<(), String> {
    let read = |p: &Path| fs::read_to_string(p).map_err(|e| format!("could not read {}: {e}", p.display()));
    let words = current_words()?;
    // `head` → words it may mean: any spelling, or the reading of a word
    // written in kana.
    let mut by_head: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, w) in words.iter().enumerate() {
        for form in &w.written {
            by_head.entry(form).or_default().push(i);
        }
        if w.written.is_empty() || w.usually_kana {
            for r in &w.readings {
                by_head.entry(r).or_default().push(i);
            }
        }
    }

    let tsv = |text: &str| -> HashMap<u32, String> {
        text.lines()
            .filter_map(|l| {
                let mut cols = l.splitn(3, '\t');
                let id = cols.next()?.parse().ok()?;
                let _lang = cols.next()?;
                Some((id, cols.next()?.trim().to_owned()))
            })
            .collect()
    };
    let japanese_text = tsv(&read(japanese)?);
    let index_raw = read(indices)?;
    let index: Vec<(u32, u32, &str)> = index_raw
        .lines()
        .filter_map(|l| {
            let mut cols = l.splitn(3, '\t');
            Some((cols.next()?.parse().ok()?, cols.next()?.parse().ok()?, cols.next()?))
        })
        .collect();
    // Only the English sentences the index points at.
    let wanted: HashSet<u32> = index.iter().map(|(_, en, _)| *en).collect();
    let english_text: HashMap<u32, String> = tsv(&read(english)?).into_iter().filter(|(id, _)| wanted.contains(id)).collect();

    // Candidates per word, best first by: used in its first meaning,
    // checked as a good example, then length near 16 characters.
    type Rank = (bool, bool, usize, u32);
    let mut candidates: HashMap<usize, Vec<(Rank, u32, u32)>> = HashMap::new();
    for &(jp_id, en_id, line) in &index {
        let (Some(jp), Some(_)) = (japanese_text.get(&jp_id), english_text.get(&en_id)) else { continue };
        let len = jp.chars().count();
        if !(6..=MAX_SENTENCE_CHARS).contains(&len) {
            continue;
        }
        for token in examples::index_words(line) {
            let Some(hits) = by_head.get(token.head) else { continue };
            let mut seen = HashSet::new();
            for &i in hits {
                if token.reading.is_some_and(|r| !words[i].readings.iter().any(|w| w == r)) || !seen.insert(i) {
                    continue;
                }
                let rank = (token.sense.is_some_and(|s| s != 1), !token.checked, len.abs_diff(16), jp_id);
                candidates.entry(i).or_default().push((rank, jp_id, en_id));
            }
        }
    }

    let mut sentences: Vec<Example> = Vec::new();
    let mut number: HashMap<u32, u32> = HashMap::new();
    let mut word_lines: Vec<(String, Vec<u32>)> = Vec::new();
    for (i, word) in words.iter().enumerate() {
        let Some(list) = candidates.get_mut(&i) else { continue };
        list.sort();
        let mut picked: Vec<u32> = Vec::new();
        for &(_, jp_id, en_id) in list.iter() {
            if picked.len() == MAX_EXAMPLES {
                break;
            }
            let n = *number.entry(jp_id).or_insert_with(|| {
                sentences.push(Example { id: jp_id, japanese: japanese_text[&jp_id].clone(), english: english_text[&en_id].clone() });
                (sentences.len() - 1) as u32
            });
            if !picked.contains(&n) {
                picked.push(n);
            }
        }
        // Words that share a spelling and reading share one line.
        let key = examples::word_key(word);
        match word_lines.iter_mut().find(|(k, _)| *k == key) {
            Some((_, ids)) => {
                for n in picked {
                    if ids.len() < MAX_EXAMPLES && !ids.contains(&n) {
                        ids.push(n);
                    }
                }
            }
            None => word_lines.push((key, picked)),
        }
    }

    let date = file_date(indices);
    let text = ExampleList::to_text(
        &sentences,
        &word_lines,
        &format!(
            "# Example sentences from the Tatoeba corpus (https://tatoeba.org), export of {date},\n\
             # licensed under CC BY 2.0 FR (https://creativecommons.org/licenses/by/2.0/fr/).\n\
             # Matched to the word list through Tatoeba's Japanese index. Generated by crates/dict-build. Do not edit by hand.\n"
        ),
    );
    let check = ExampleList::parse(&text)?;
    if check.len() != sentences.len() || check.word_count() != word_lines.len() {
        return Err("the example list did not read back the same".into());
    }

    let name = format!("examples-tatoeba-{date}.tsv");
    fs::create_dir_all(OUT_DIR).map_err(|e| format!("could not create {OUT_DIR}: {e}"))?;
    remove_old_lists(Path::new(OUT_DIR), "examples-", &name)?;
    let out = Path::new(OUT_DIR).join(&name);
    fs::write(&out, &text).map_err(|e| format!("could not write {}: {e}", out.display()))?;
    point_index_at(EXAMPLES_META_NAME, &format!("dict/{name}"))?;
    println!(
        "{} sentences for {} of {} words, {} KB → {}",
        sentences.len(),
        word_lines.len(),
        words.len(),
        text.len() / 1024,
        out.display()
    );
    Ok(())
}

/// FNV-1a, 64-bit: a small stable hash for file names.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// The JLPT level of a list file named like `n5.csv`.
fn level_from_name(path: &Path) -> Result<u8, String> {
    let name = path.file_stem().and_then(|n| n.to_str()).unwrap_or_default().to_ascii_lowercase();
    name.strip_prefix('n')
        .and_then(|n| n.parse().ok())
        .filter(|l| (1..=5).contains(l))
        .ok_or(format!("{}: name the file n1.csv … n5.csv so its level is known", path.display()))
}

/// Fields of one CSV line, with "quoted, fields" kept together.
fn csv_fields(line: &str) -> Vec<String> {
    let mut fields = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                fields.last_mut().expect("one field").push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => fields.push(String::new()),
            _ => fields.last_mut().expect("one field").push(c),
        }
    }
    fields
}

/// Matches the JLPT lists to the word list and writes `jlpt-waller-<date>-<hash>.tsv`.
/// A matched word is written with all its spellings and readings, so a word
/// saved under another spelling still gets its level; unmatched rows are
/// kept as they are. A word on several lists gets the easiest level.
fn build_jlpt(lists: &[PathBuf]) -> Result<(), String> {
    let words = current_words()?;
    let mut by_reading: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, w) in words.iter().enumerate() {
        for r in &w.readings {
            by_reading.entry(to_hiragana(r)).or_default().push(i);
        }
    }

    let mut levels: HashMap<(Vec<String>, Vec<String>), u8> = HashMap::new();
    let (mut rows, mut skipped, mut matched) = (0, 0, 0);
    for path in lists {
        let level = level_from_name(path)?;
        let text = fs::read_to_string(path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
        for line in text.lines().skip(1).filter(|l| !l.trim().is_empty()) {
            rows += 1;
            let fields = csv_fields(line);
            let Some((written, readings)) = clean_row(&fields[0], fields.get(1).map_or("", String::as_str)) else {
                skipped += 1;
                continue;
            };
            let lookup = |written: &[String], readings: &[String]| -> Vec<&Word> {
                let same_reading: Vec<&Word> =
                    readings.iter().flat_map(|r| by_reading.get(&to_hiragana(r)).into_iter().flatten()).map(|&i| &words[i]).collect();
                let found: Vec<&Word> = same_reading
                    .iter()
                    .copied()
                    .filter(|w| {
                        if written.is_empty() {
                            w.written.is_empty() || w.usually_kana
                        } else {
                            written.iter().any(|f| w.written.contains(f))
                        }
                    })
                    .collect();
                // A row in kana with one dictionary word of that reading
                // (けが → 怪我) is that word, even if it's usually in kanji.
                if found.is_empty() && written.is_empty() && same_reading.len() == 1 { same_reading } else { found }
            };
            let mut found = lookup(&written, &readings);
            if found.is_empty() {
                // あんないする → あんない, おさけ → さけ.
                found = fallback_forms(&written, &readings)
                    .iter()
                    .map(|(w, r)| lookup(w, r))
                    .find(|f| !f.is_empty())
                    .unwrap_or_default();
            }
            // One row is one word: when several dictionary words fit (ああ is
            // both "like that" and "ah!"), keep the best.
            let entry = match best_match(&written, &readings, &found) {
                Some(w) => {
                    matched += 1;
                    (w.written.clone(), w.readings.clone())
                }
                None => (written, readings),
            };
            let best = levels.entry(entry).or_insert(level);
            *best = (*best).max(level);
        }
    }

    let mut list: Vec<JlptWord> =
        levels.into_iter().map(|((written, readings), level)| JlptWord { level, written, readings }).collect();
    list.sort_by(|a, b| b.level.cmp(&a.level).then_with(|| a.readings.cmp(&b.readings)).then_with(|| a.written.cmp(&b.written)));

    let date = file_date(&lists[0]);
    let text = JlptList::to_text(
        &list,
        &format!(
            "# JLPT levels (5 = N5, easiest, to 1 = N1) from Jonathan Waller's JLPT lists (CC BY, tanos.co.uk),\n\
             # as kept by open-anki-jlpt-decks (MIT, https://github.com/jamsinclair/open-anki-jlpt-decks), downloaded {date}.\n\
             # Unofficial: the JLPT has published no word lists since 2010. Generated by crates/dict-build. Do not edit by hand.\n"
        ),
    );
    if JlptList::parse(&text)?.len() != list.len() {
        return Err("the JLPT list did not read back the same".into());
    }

    // The app caches lists by name for good, so a changed list needs a new
    // name even from the same download: add a hash of the contents.
    let name = format!("jlpt-waller-{date}-{:08x}.tsv", fnv1a(text.as_bytes()) as u32);
    fs::create_dir_all(OUT_DIR).map_err(|e| format!("could not create {OUT_DIR}: {e}"))?;
    remove_old_lists(Path::new(OUT_DIR), "jlpt-", &name)?;
    let out = Path::new(OUT_DIR).join(&name);
    fs::write(&out, &text).map_err(|e| format!("could not write {}: {e}", out.display()))?;
    point_index_at(JLPT_META_NAME, &format!("dict/{name}"))?;
    println!(
        "{rows} rows ({skipped} prefixes/suffixes skipped), {matched} matched to the word list → {} words, {} KB → {}",
        list.len(),
        text.len() / 1024,
        out.display()
    );
    Ok(())
}

/// The day a file was last changed (UTC), as `YYYY-MM-DD`: for Tatoeba's
/// exports, the export date.
fn file_date(path: &Path) -> String {
    let secs = fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    let (y, m, d) = civil_from_days((secs / 86_400) as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Days since 1970-01-01 to a calendar date (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn clean(text: &str) -> String {
    text.replace(['\t', '\n', '\r'], " ").replace(';', ",").replace('|', "/").trim().to_owned()
}

fn remove_old_lists(dir: &Path, prefix: &str, keep: &str) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        if name.starts_with(prefix) && name.ends_with(".tsv") && name != keep {
            fs::remove_file(&path).map_err(|e| format!("could not remove {}: {e}", path.display()))?;
            println!("removed {}", path.display());
        }
    }
    Ok(())
}

/// The `content` of `<meta name="{name}">` in index.html.
fn meta_content(name: &str) -> Result<String, String> {
    let html = fs::read_to_string(INDEX_HTML).map_err(|e| format!("could not read {INDEX_HTML}: {e}"))?;
    let marker = format!("<meta name=\"{name}\" content=\"");
    let start = html.find(&marker).ok_or(format!("{INDEX_HTML} has no {marker}…\"> tag"))? + marker.len();
    let end = start + html[start..].find('"').ok_or(format!("unclosed {name} meta tag"))?;
    Ok(html[start..end].to_owned())
}

/// Sets `<meta name="{name}" content="…">` in index.html, which the app
/// reads to find the word and kanji lists.
fn point_index_at(name: &str, href: &str) -> Result<(), String> {
    let html = fs::read_to_string(INDEX_HTML).map_err(|e| format!("could not read {INDEX_HTML}: {e}"))?;
    let marker = format!("<meta name=\"{name}\" content=\"");
    let start = html.find(&marker).ok_or(format!("{INDEX_HTML} has no {marker}…\"> tag"))? + marker.len();
    let end = start + html[start..].find('"').ok_or(format!("unclosed {name} meta tag"))?;
    let updated = format!("{}{href}{}", &html[..start], &html[end..]);
    if updated != html {
        fs::write(INDEX_HTML, updated).map_err(|e| format!("could not write {INDEX_HTML}: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::civil_from_days;

    #[test]
    fn converts_days_to_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_427), (2025, 12, 5));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }
}
