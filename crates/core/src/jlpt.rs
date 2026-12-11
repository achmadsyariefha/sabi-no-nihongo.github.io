//! JLPT levels (N5, easiest, to N1) for words, from Jonathan Waller's JLPT
//! lists as kept by the open-anki-jlpt-decks project. The JLPT has published
//! no official word lists since 2010, so these levels are a guide.
//!
//! `public/dict/jlpt-*.tsv` holds one word per line:
//! `level <TAB> spellings <TAB> readings`, the lists comma-separated and the
//! spellings empty for kana-only words. `crates/dict-build` writes it.

use std::collections::HashMap;

use crate::dict::Word;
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

    fn candidates(&self, form: &str) -> impl Iterator<Item = &JlptWord> {
        self.by_form.get(&key(form)).into_iter().flatten().map(|&i| &self.words[i])
    }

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
        let readings: Vec<String> = forms(reading).iter().map(|r| key(r)).collect();
        let kana = is_kana(japanese);
        self.candidates(japanese)
            .filter(|j| kana || j.written.iter().any(|w| w == japanese))
            .filter(|j| readings.is_empty() || kana || j.readings.iter().any(|r| readings.contains(&key(r))))
            .map(|j| j.level)
            .max()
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
}
