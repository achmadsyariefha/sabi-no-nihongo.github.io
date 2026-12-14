//! JLPT levels (N5, easiest, to N1) for words, from Jonathan Waller's JLPT
//! lists as kept by the open-anki-jlpt-decks project. The JLPT has published
//! no official word lists since 2010, so these levels are a guide.
//!
//! `public/dict/jlpt-*.tsv` holds one word per line:
//! `level <TAB> spellings <TAB> readings`, the lists comma-separated and the
//! spellings empty for kana-only words. `crates/dict-build` writes it.

use std::collections::{BTreeSet, HashMap};

use crate::dict::{Dictionary, Word};
use crate::model::DailyEntry;
use crate::romaji::to_hiragana;

pub const HEADER: &str = "# sabi-jlpt 1";

/// Levels from easiest to hardest.
pub const LEVELS: [u8; 5] = [5, 4, 3, 2, 1];

/// "N5" for level 5.
pub fn label(level: u8) -> String {
    format!("N{level}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JlptWord {
    pub level: u8,
    /// Spellings with kanji (or other non-kana characters).
    pub written: Vec<String>,
    /// Kana readings, never empty.
    pub readings: Vec<String>,
}

impl JlptWord {
    pub fn to_line(&self) -> String {
        format!("{}\t{}\t{}", self.level, self.written.join(","), self.readings.join(","))
    }

    fn from_line(line: &str) -> Option<Self> {
        let mut parts = line.split('\t');
        let level: u8 = parts.next()?.parse().ok().filter(|l| (1..=5).contains(l))?;
        let list = |s: &str| -> Vec<String> { s.split(',').filter(|x| !x.is_empty()).map(str::to_owned).collect() };
        let written = list(parts.next()?);
        let readings = list(parts.next()?);
        (!readings.is_empty()).then_some(Self { level, written, readings })
    }
}

/// Other ways to look a cleaned row up in the dictionary when it isn't
/// found as it is: without a trailing する (`案内` / `あんないする` is the
/// noun あんない), then without a polite お or ご (`お酒` → `酒`).
pub fn fallback_forms(written: &[String], readings: &[String]) -> Vec<(Vec<String>, Vec<String>)> {
    let mut out = Vec::new();
    let no_suru: Vec<String> =
        readings.iter().filter_map(|r| r.strip_suffix("する").filter(|r| !r.is_empty()).map(str::to_owned)).collect();
    if !no_suru.is_empty() {
        out.push((written.iter().map(|w| w.strip_suffix("する").unwrap_or(w).to_owned()).collect(), no_suru));
    }
    let strip = |s: &String| ["お", "ご", "御"].iter().find_map(|p| s.strip_prefix(p)).filter(|r| !r.is_empty()).map(str::to_owned);
    let plain: Vec<String> = readings.iter().filter_map(strip).collect();
    if !plain.is_empty() {
        out.push((written.iter().map(|w| strip(w).unwrap_or_else(|| w.clone())).collect(), plain));
    }
    out
}

impl JlptWord {
    /// Whether a saved word (spelling, reading keys) is this list word. Kana
    /// spellings were already matched by reading when looking up candidates.
    fn matches(&self, japanese: &str, readings: &[String]) -> bool {
        is_kana(japanese)
            || (self.written.iter().any(|w| w == japanese)
                && (readings.is_empty() || self.readings.iter().any(|r| readings.contains(&key(r)))))
    }
}

fn reading_keys(reading: &str) -> Vec<String> {
    forms(reading).iter().map(|r| key(r)).collect()
}

fn is_kana(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| matches!(c, '\u{3040}'..='\u{30ff}'))
}

/// How forms are compared: trimmed, katakana as hiragana.
fn key(s: &str) -> String {
    to_hiragana(s.trim())
}

/// Splits a field that may list several forms ("足; 脚", "回る、回す").
fn forms(field: &str) -> Vec<String> {
    field
        .split([';', '；', '、', ',', ' ', '　'])
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Cleans one row of a JLPT list: drops notes in brackets ("こす (みずを～)")
/// and splits alternatives. Prefixes and suffixes ("～派", "故～") give
/// `None`, so they don't label the plain word. So does a row with no kana.
pub fn clean_row(expression: &str, reading: &str) -> Option<(Vec<String>, Vec<String>)> {
    let strip = |s: &str| -> String {
        let mut out = String::new();
        let mut depth = 0;
        for c in s.chars() {
            match c {
                '(' | '（' => depth += 1,
                ')' | '）' if depth > 0 => depth -= 1,
                _ if depth == 0 => out.push(c),
                _ => {}
            }
        }
        out
    };
    let (expression, reading) = (strip(expression), strip(reading));
    if [&expression, &reading].iter().any(|s| s.contains(['～', '〜'])) {
        return None;
    }
    let spelled = forms(&expression);
    let mut readings: Vec<String> = forms(&reading).into_iter().filter(|r| is_kana(r)).collect();
    let mut written = Vec::new();
    for f in spelled {
        if is_kana(&f) {
            if !readings.contains(&f) {
                readings.push(f);
            }
        } else if f.chars().any(|c| !c.is_ascii_punctuation() && !"×○".contains(c)) {
            written.push(f);
        }
    }
    (!readings.is_empty()).then_some((written, readings))
}

#[derive(Debug, Default)]
pub struct JlptList {
    words: Vec<JlptWord>,
    /// Any spelling or reading (see [`key`]) → words that have it.
    by_form: HashMap<String, Vec<usize>>,
}

impl JlptList {
    pub fn new(words: Vec<JlptWord>) -> Self {
        let mut by_form: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, w) in words.iter().enumerate() {
            for f in w.written.iter().chain(&w.readings) {
                let list = by_form.entry(key(f)).or_default();
                if !list.contains(&i) {
                    list.push(i);
                }
            }
        }
        Self { words, by_form }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        if lines.next() != Some(HEADER) {
            return Err("This is not a Sabi no Nihongo JLPT list.".into());
        }
        let words = lines.filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(JlptWord::from_line).collect();
        Ok(Self::new(words))
    }

    pub fn to_text(words: &[JlptWord], comment: &str) -> String {
        let mut text = format!("{HEADER}\n{comment}");
        for w in words {
            text.push_str(&w.to_line());
            text.push('\n');
        }
        text
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    pub fn words(&self) -> &[JlptWord] {
        &self.words
    }

    /// Indexes (into [`JlptList::words`]) of the words at one level, in list order.
    pub fn at_level(&self, level: u8) -> Vec<usize> {
        (0..self.words.len()).filter(|&i| self.words[i].level == level).collect()
    }

    fn candidate_ids(&self, form: &str) -> impl Iterator<Item = usize> + '_ {
        self.by_form.get(&key(form)).into_iter().flatten().copied()
    }

    fn candidates(&self, form: &str) -> impl Iterator<Item = &JlptWord> {
        self.candidate_ids(form).map(|i| &self.words[i])
    }

    /// Which list words (indexes) are already in the journal: an entry
    /// matches as in [`JlptList::level_of`].
    pub fn in_journal(&self, entries: &[DailyEntry]) -> BTreeSet<usize> {
        entries
            .iter()
            .flat_map(|e| {
                let readings = reading_keys(&e.reading);
                let japanese = e.japanese.trim();
                self.candidate_ids(japanese).filter(move |&i| self.words[i].matches(japanese, &readings)).collect::<Vec<_>>()
            })
            .collect()
    }

    /// The dictionary word for each list word (same order as `ids`): one with
    /// a shared reading and, unless either is kana-only, a shared spelling.
    /// Prefers the word whose main spelling and reading match the list's.
    pub fn dictionary_words<'a>(&self, ids: &[usize], dict: &'a Dictionary) -> Vec<Option<&'a Word>> {
        let wanted: BTreeSet<String> = ids.iter().flat_map(|&i| self.words[i].readings.iter().map(|r| key(r))).collect();
        let mut by_reading: HashMap<String, Vec<&'a Word>> = HashMap::new();
        for w in dict.words() {
            for r in &w.readings {
                let k = key(r);
                if wanted.contains(&k) {
                    by_reading.entry(k).or_default().push(w);
                }
            }
        }
        ids.iter()
            .map(|&i| {
                let j = &self.words[i];
                let found: Vec<&Word> = j
                    .readings
                    .iter()
                    .flat_map(|r| by_reading.get(&key(r)).into_iter().flatten().copied())
                    .filter(|w| j.written.is_empty() || w.written.is_empty() || j.written.iter().any(|s| w.written.contains(s)))
                    .collect();
                best_match(&j.written, &j.readings, &found)
            })
            .collect()
    }
}

/// The dictionary word that best fits a list word: the one with exactly its
/// spellings and readings (the list is built from dictionary words), then
/// the same main spelling (kana-only for a kana word), then the same main
/// reading.
pub fn best_match<'a>(written: &[String], readings: &[String], found: &[&'a Word]) -> Option<&'a Word> {
    found
        .iter()
        .copied()
        .min_by_key(|w| {
            let exact = w.written == written && w.readings == readings;
            let same_spelling = match written.first() {
                Some(s) => w.written.first() == Some(s),
                None => w.written.is_empty(),
            };
            let same_reading = w.readings.first().map(|r| key(r)) == readings.first().map(|r| key(r));
            (!exact, !same_spelling, !same_reading)
        })
}

impl JlptList {
    /// The level of a dictionary word: a listed word with one of its
    /// readings and, if both have kanji spellings, one of its spellings.
    /// The easiest level wins when several match.
    pub fn level_of_word(&self, word: &Word) -> Option<u8> {
        let readings: Vec<String> = word.readings.iter().map(|r| key(r)).collect();
        word.readings
            .iter()
            .flat_map(|r| self.candidates(r))
            .filter(|j| j.readings.iter().any(|r| readings.contains(&key(r))))
            .filter(|j| j.written.is_empty() || word.written.is_empty() || j.written.iter().any(|w| word.written.contains(w)))
            .map(|j| j.level)
            .max()
    }

    /// The level of a saved word, from what it's written as and its reading
    /// (which may list several, like "きれい、キレイ"). With no reading, or a
    /// word written in kana, the spelling alone decides.
    pub fn level_of(&self, japanese: &str, reading: &str) -> Option<u8> {
        let japanese = japanese.trim();
        if japanese.is_empty() {
            return None;
        }
        let readings = reading_keys(reading);
        self.candidates(japanese).filter(|j| j.matches(japanese, &readings)).map(|j| j.level).max()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(written: &[&str], readings: &[&str]) -> Word {
        Word {
            written: written.iter().map(|s| s.to_string()).collect(),
            readings: readings.iter().map(|s| s.to_string()).collect(),
            pos: Vec::new(),
            usually_kana: false,
            senses: Vec::new(),
        }
    }

    #[test]
    fn finds_words_in_the_journal() {
        let l = list();
        let entry = |jp: &str, rd: &str| {
            let draft = crate::EntryDraft { japanese: jp.into(), reading: rd.into(), translation: "t".into(), ..Default::default() };
            draft.build(None, || jp.into(), "2026-12-01".parse().unwrap(), 1).unwrap()
        };
        let got = l.in_journal(&[entry("逢う", "あう"), entry("コーヒー", ""), entry("何", "いずれ")]);
        let names: Vec<String> = got.iter().map(|&i| l.words()[i].to_line()).collect();
        // 逢う is a spelling of the N5 word (not the kana-only N1 あう); 何 needs a matching reading.
        assert_eq!(names, vec!["5\t会う,逢う\tあう", "5\t\tコーヒー"]);
    }

    #[test]
    fn matches_dictionary_words() {
        let l = list();
        let mut au = word(&["会う"], &["あう"]);
        au.senses = vec![vec!["to meet".into()]];
        let dict = Dictionary::from_words(vec![word(&["合う"], &["あう"]), au, word(&[], &["なに"])]);
        let found = l.dictionary_words(&[0, 2], &dict);
        assert_eq!(found[0].map(|w| w.headword()), Some("会う"), "the same main spelling wins");
        assert_eq!(found[1].map(|w| w.reading()), Some("なに"), "a kana-only dictionary word matches by reading");
        let draft = found[0].unwrap().to_draft();
        assert_eq!((draft.romaji.as_str(), draft.translation.as_str(), draft.is_favorite), ("au", "to meet", false));
        assert!(draft.tags.is_empty(), "no Favorite tag on an unstarred word");
    }

    fn list() -> JlptList {
        let text = "# sabi-jlpt 1\n# comment\n5\t会う,逢う\tあう\n5\t\tコーヒー\n3\t何\tなに,なん\n2\t脂\tあぶら\n4\t油\tあぶら\n1\t\tあう\n";
        JlptList::parse(text).unwrap()
    }

    #[test]
    fn cleans_rows() {
        assert_eq!(clean_row("足; 脚", "あし"), Some((vec!["足".into(), "脚".into()], vec!["あし".into()])));
        assert_eq!(clean_row("こす (みずを～)", "こす (みずを～)"), Some((vec![], vec!["こす".into()])));
        assert_eq!(clean_row("回る、回す", "まわる、まわす").unwrap().1, ["まわる", "まわす"]);
        assert_eq!(clean_row("アイデア; アイディア", "アイデア; アイディア").unwrap().1, ["アイデア", "アイディア"]);
        assert_eq!(clean_row("～派", "～は"), None, "suffixes are left out");
        assert_eq!(clean_row("故～", "こ～"), None);
        assert_eq!(clean_row("×", "ばつ"), Some((vec![], vec!["ばつ".into()])));
    }

    #[test]
    fn fallback_forms_drop_suru_and_polite_prefix() {
        let v = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(fallback_forms(&v(&["案内"]), &v(&["あんないする"])), vec![(v(&["案内"]), v(&["あんない"]))]);
        assert_eq!(fallback_forms(&v(&[]), &v(&["けがする"])), vec![(v(&[]), v(&["けが"]))]);
        assert_eq!(fallback_forms(&v(&["お酒"]), &v(&["おさけ"])), vec![(v(&["酒"]), v(&["さけ"]))]);
        assert!(fallback_forms(&v(&["食べる"]), &v(&["たべる"])).is_empty());
        assert!(fallback_forms(&v(&[]), &v(&["する"])).is_empty(), "する itself stays");
    }

    #[test]
    fn levels_for_dictionary_words() {
        let l = list();
        assert_eq!(l.len(), 6);
        assert_eq!(l.level_of_word(&word(&["会う", "逢う"], &["あう"])), Some(5), "easiest level wins over 1");
        assert_eq!(l.level_of_word(&word(&[], &["コーヒー"])), Some(5));
        assert_eq!(l.level_of_word(&word(&["脂"], &["あぶら"])), Some(2), "spelling decides between 脂 and 油");
        assert_eq!(l.level_of_word(&word(&["油"], &["あぶら"])), Some(4));
        assert_eq!(l.level_of_word(&word(&["猫"], &["ねこ"])), None);
    }

    #[test]
    fn levels_for_saved_words() {
        let l = list();
        assert_eq!(l.level_of("会う", "あう"), Some(5));
        assert_eq!(l.level_of("逢う", ""), Some(5), "no reading: the spelling decides");
        assert_eq!(l.level_of("何", "なん"), Some(3));
        assert_eq!(l.level_of("何", "なに、なん"), Some(3));
        assert_eq!(l.level_of("何", "いずれ"), None, "a different reading is a different word");
        assert_eq!(l.level_of("こーひー", ""), Some(5), "katakana and hiragana match");
        assert_eq!(l.level_of("油", "あぶら"), Some(4));
        assert_eq!(l.level_of("", "あう"), None);
    }

    #[test]
    fn round_trips() {
        let words = vec![JlptWord { level: 5, written: vec!["会う".into()], readings: vec!["あう".into()] }];
        let text = JlptList::to_text(&words, "# test\n");
        assert_eq!(JlptList::parse(&text).unwrap().len(), 1);
        assert!(JlptList::parse("# sabi-dict 1\n").is_err());
    }
}

#[cfg(test)]
mod shipped {
    use super::*;
    use crate::dict::Dictionary;

    fn read(prefix: &str) -> String {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../public/dict");
        let file = std::fs::read_dir(&dir)
            .expect("public/dict exists")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .find(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(prefix) && n.ends_with(".tsv")))
            .expect("a list in public/dict");
        std::fs::read_to_string(file).unwrap()
    }

    /// The lists the web app ships, from `public/dict`.
    #[test]
    fn shipped_list_gives_familiar_levels() {
        let jlpt = JlptList::parse(&read("jlpt-")).unwrap();
        let dict = Dictionary::parse(&read("jmdict-")).unwrap();
        let level = |q: &str| dict.search(q, 1).first().and_then(|w| jlpt.level_of_word(w));
        assert_eq!(level("食べる"), Some(5));
        assert_eq!(level("行く"), Some(5));
        assert_eq!(level("コーヒー"), Some(5));
        assert_eq!(level("勉強"), Some(5));
        assert_eq!(level("経済"), Some(4), "as in the source's N4 list");
        assert_eq!(level("拘束"), Some(3));
        assert_eq!(jlpt.level_of("食べる", "たべる"), Some(5));
        assert_eq!(jlpt.level_of("たべる", ""), Some(5));
        let labelled = dict.words().iter().filter(|w| jlpt.level_of_word(w).is_some()).count();
        assert!(labelled > 6_000, "{labelled} words have a level");
    }

    /// Nearly every listed word can be added: it has a dictionary meaning.
    #[test]
    fn shipped_list_words_have_meanings() {
        let jlpt = JlptList::parse(&read("jlpt-")).unwrap();
        let dict = Dictionary::parse(&read("jmdict-")).unwrap();
        for level in LEVELS {
            let ids = jlpt.at_level(level);
            let found = jlpt.dictionary_words(&ids, &dict);
            let missing = found.iter().filter(|w| w.is_none()).count();
            eprintln!("N{level}: {} words, {missing} without a dictionary entry", ids.len());
            // The rest are rare spellings (浮ぶ) or words the common-word list
            // lacks, more of them at N1.
            let most = if level == 1 { ids.len() / 6 } else { ids.len() / 15 };
            assert!(missing < most, "N{level}: {missing} of {} have no meaning", ids.len());
        }
        let n5 = jlpt.at_level(5);
        let found = jlpt.dictionary_words(&n5, &dict);
        let head = |q: &str| {
            let i = n5.iter().position(|&i| jlpt.words()[i].written.first().map(String::as_str) == Some(q)).unwrap();
            found[i].map(|w| (w.headword().to_owned(), w.reading().to_owned()))
        };
        assert_eq!(head("食べる"), Some(("食べる".into(), "たべる".into())));
        assert_eq!(head("今日"), Some(("今日".into(), "きょう".into())));
    }
}
