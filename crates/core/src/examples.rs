//! Example sentences for dictionary words, from the Tatoeba corpus.
//!
//! The list (`public/dict/examples-tatoeba-<date>.tsv`) is built by
//! `crates/dict-build` from Tatoeba's Japanese index ("B lines"), which says
//! which dictionary words each sentence uses. Format, one item per line:
//!
//! ```text
//! # sabi-examples 1
//! S <tab> tatoeba id <tab> Japanese <tab> English    (sentence n, counting from 0)
//! W <tab> word key <tab> n,n,n                        (sentences for a word)
//! ```

use std::collections::HashMap;

use crate::dict::Word;

pub const HEADER: &str = "# sabi-examples 1";

/// Where the sentences come from, for the credit line and links.
pub const SOURCE_URL: &str = "https://tatoeba.org";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Example {
    /// Tatoeba's id for the Japanese sentence.
    pub id: u32,
    pub japanese: String,
    pub english: String,
}

impl Example {
    /// The sentence's page on Tatoeba.
    pub fn url(&self) -> String {
        format!("{SOURCE_URL}/en/sentences/show/{}", self.id)
    }
}

/// How a word is identified in the list: its first spelling (or reading,
/// for kana-only words) and first reading, e.g. `食べる|たべる`.
pub fn word_key(word: &Word) -> String {
    let reading = word.reading();
    format!("{}|{reading}", word.written.first().map_or(reading, String::as_str))
}

#[derive(Debug, Default)]
pub struct ExampleList {
    sentences: Vec<Example>,
    by_word: HashMap<String, Vec<u32>>,
}

impl ExampleList {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        if lines.next().map(str::trim) != Some(HEADER) {
            return Err(format!("not an example list (first line should be `{HEADER}`)"));
        }
        let mut list = Self::default();
        for line in lines.filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let mut cols = line.split('\t');
            match cols.next() {
                Some("S") => {
                    let (Some(id), Some(japanese), Some(english)) = (cols.next(), cols.next(), cols.next()) else { continue };
                    let Ok(id) = id.parse() else { continue };
                    list.sentences.push(Example { id, japanese: japanese.to_owned(), english: english.to_owned() });
                }
                Some("W") => {
                    let (Some(key), Some(ids)) = (cols.next(), cols.next()) else { continue };
                    let ids: Vec<u32> = ids.split(',').filter_map(|n| n.parse().ok()).collect();
                    if !ids.is_empty() {
                        list.by_word.insert(key.to_owned(), ids);
                    }
                }
                _ => {}
            }
        }
        Ok(list)
    }

    pub fn len(&self) -> usize {
        self.sentences.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sentences.is_empty()
    }

    /// Words with at least one sentence.
    pub fn word_count(&self) -> usize {
        self.by_word.len()
    }

    /// Sentences for `word`, best first.
    pub fn for_word(&self, word: &Word) -> Vec<&Example> {
        self.by_word
            .get(&word_key(word))
            .map(|ids| ids.iter().filter_map(|&n| self.sentences.get(n as usize)).collect())
            .unwrap_or_default()
    }

    /// The list as text, after `header` (comment lines, each starting `#`).
    pub fn to_text(sentences: &[Example], words: &[(String, Vec<u32>)], header: &str) -> String {
        let mut text = format!("{HEADER}\n{header}");
        for s in sentences {
            text.push_str(&format!("S\t{}\t{}\t{}\n", s.id, clean(&s.japanese), clean(&s.english)));
        }
        for (key, ids) in words {
            let ids: Vec<String> = ids.iter().map(u32::to_string).collect();
            text.push_str(&format!("W\t{key}\t{}\n", ids.join(",")));
        }
        text
    }
}

fn clean(text: &str) -> String {
    text.replace(['\t', '\n', '\r'], " ").trim().to_owned()
}

/// One word in a Tatoeba index line, such as `為る(する)[01]{して}~`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexedWord<'a> {
    /// Dictionary form as JMdict writes it: `為る`.
    pub head: &'a str,
    /// Reading, given when the spelling alone is ambiguous: `する`.
    pub reading: Option<&'a str>,
    /// JMdict sense number, when the index says which meaning is used.
    pub sense: Option<u8>,
    /// Marked `~`: checked as a good example of this word.
    pub checked: bool,
}

/// Reads a Tatoeba "B line": words separated by spaces, each written
/// `head(reading)[sense]{form as in the sentence}~`, all but the head
/// optional. `(#1234)` notes (a JMdict entry number) are ignored.
pub fn index_words(line: &str) -> Vec<IndexedWord<'_>> {
    line.split(' ')
        .filter(|t| !t.is_empty())
        .filter_map(|token| {
            let end = token.find(['(', '[', '{', '~', '|']).unwrap_or(token.len());
            let head = &token[..end];
            if head.is_empty() {
                return None;
            }
            let rest = &token[end..];
            let reading = rest
                .strip_prefix('(')
                .and_then(|r| r.split_once(')'))
                .map(|(r, _)| r)
                .filter(|r| !r.starts_with('#') && !r.is_empty());
            let sense = rest.find('[').and_then(|i| rest[i + 1..].split_once(']')).and_then(|(n, _)| n.parse().ok());
            Some(IndexedWord { head, reading, sense, checked: token.ends_with('~') })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(written: &[&str], readings: &[&str]) -> Word {
        Word {
            written: written.iter().map(|s| (*s).to_owned()).collect(),
            readings: readings.iter().map(|s| (*s).to_owned()).collect(),
            pos: vec!["v1".into()],
            usually_kana: false,
            senses: vec![vec!["to eat".into()]],
        }
    }

    #[test]
    fn reads_index_lines() {
        let words = index_words("彼(かれ)[01] が(#2028930) 為る(する){して}~ 行く[02]{いった} ログアウト~");
        let heads: Vec<(&str, Option<&str>, Option<u8>, bool)> =
            words.iter().map(|w| (w.head, w.reading, w.sense, w.checked)).collect();
        assert_eq!(
            heads,
            [
                ("彼", Some("かれ"), Some(1), false),
                ("が", None, None, false),
                ("為る", Some("する"), None, true),
                ("行く", None, Some(2), false),
                ("ログアウト", None, None, true),
            ]
        );
        assert!(index_words("  ").is_empty());
    }

    #[test]
    fn keys_use_first_spelling_and_reading() {
        assert_eq!(word_key(&word(&["食べる", "喰べる"], &["たべる"])), "食べる|たべる");
        assert_eq!(word_key(&word(&[], &["ある"])), "ある|ある");
    }

    #[test]
    fn round_trips_and_finds_sentences() {
        let eat = word(&["食べる"], &["たべる"]);
        let sentences = vec![
            Example { id: 7, japanese: "もっと果物を食べるべきです。".into(), english: "You should eat more fruit.".into() },
            Example { id: 9, japanese: "猫\tが".into(), english: " A cat. ".into() },
        ];
        let text = ExampleList::to_text(&sentences, &[(word_key(&eat), vec![1, 0, 5])], "# test\n");
        let list = ExampleList::parse(&text).unwrap();
        assert_eq!((list.len(), list.word_count()), (2, 1));
        let found: Vec<u32> = list.for_word(&eat).iter().map(|e| e.id).collect();
        assert_eq!(found, [9, 7], "missing sentence numbers are skipped");
        assert_eq!(list.for_word(&eat)[0].japanese, "猫 が");
        assert_eq!(list.for_word(&eat)[0].english, "A cat.");
        assert_eq!(list.for_word(&eat)[1].url(), "https://tatoeba.org/en/sentences/show/7");
        assert!(list.for_word(&word(&["猫"], &["ねこ"])).is_empty());
        assert!(ExampleList::parse("# sabi-dict 1\n").is_err());
    }

    /// The list the web app ships, from `public/dict`.
    #[test]
    fn shipped_list_has_sentences_for_common_words() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../public/dict");
        let file = std::fs::read_dir(&dir)
            .expect("public/dict exists")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .find(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("examples-") && n.ends_with(".tsv")))
            .expect("an example list in public/dict");
        let list = ExampleList::parse(&std::fs::read_to_string(file).unwrap()).unwrap();
        assert!(list.word_count() > 10_000, "{} words", list.word_count());
        let eat = list.for_word(&word(&["食べる", "喰べる"], &["たべる"]));
        assert!((1..=3).contains(&eat.len()));
        assert!(eat.iter().all(|e| e.japanese.contains("食べ") && !e.english.is_empty()), "{eat:?}");
    }
}
