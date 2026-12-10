//! Builds the web app's offline word list and kanji list from
//! jmdict-simplified.
//!
//! ```text
//! cargo run -p sabi-dict-build -- jmdict-eng-common-<version>.json [kanjidic2-en-<version>.json]
//! ```
//!
//! Download the `jmdict-eng-common-*.json.zip` and `kanjidic2-en-*.json.zip`
//! assets from <https://github.com/scriptin/jmdict-simplified/releases> and
//! unzip them first; give either file or both. The tool writes
//! `public/dict/jmdict-eng-common-<date>.tsv` and
//! `public/dict/kanjidic2-en-<date>.tsv`, removes older lists there, and
//! points `index.html` at the new files. The names change with every
//! dictionary date so the offline cache picks them up.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use sabi_core::dict::{Dictionary, HEADER, Word};
use sabi_core::kanji::{self, Kanji, KanjiList};
use serde::Deserialize;
use serde::de::IgnoredAny;

const OUT_DIR: &str = "public/dict";
const INDEX_HTML: &str = "index.html";
const META_NAME: &str = "sabi-dict";
const KANJI_META_NAME: &str = "sabi-kanji";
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
