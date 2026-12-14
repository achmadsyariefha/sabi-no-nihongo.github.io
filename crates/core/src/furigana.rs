//! Furigana (Phase 36): which kana of a reading belong above which kanji,
//! so 食べる with たべる shows た above 食.
//!
//! The kana in the text are matched against the reading and whatever is
//! left between them belongs to the kanji. When that can't be settled for
//! certain there is no answer: better none than a wrong reading.

use crate::kanji;
use crate::model::DailyEntry;

/// A stretch of text, with its reading if it needs one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub text: String,
    pub ruby: Option<String>,
}

impl Part {
    fn plain(text: impl Into<String>) -> Self {
        Self { text: text.into(), ruby: None }
    }
}

const SEPARATORS: [char; 7] = ['、', ',', '，', ';', '；', '/', '／'];

/// Whether a word's reading lists several (`にほん、にっぽん`).
pub fn is_several(reading: &str) -> bool {
    reading.trim().contains(SEPARATORS)
}

/// Whether `c` isn't kana, so its sound has to come from the reading.
fn needs_reading(c: char) -> bool {
    kanji::is_kanji(c) || matches!(c, '々' | '〆' | 'ヶ' | 'ヵ') || c.is_numeric() || (c.is_alphabetic() && !is_kana(c))
}

fn is_kana(c: char) -> bool {
    matches!(c, 'ぁ'..='ゖ' | 'ゝ' | 'ゞ' | 'ァ'..='ヺ' | 'ー' | 'ヽ' | 'ヾ')
}

fn hiragana(c: char) -> char {
    if matches!(c, 'ァ'..='ヶ') { char::from_u32(c as u32 - 0x60).unwrap_or(c) } else { c }
}

/// Kana no reading starts with: they belong to the kana before.
fn never_first(c: char) -> bool {
    matches!(hiragana(c), 'ゃ' | 'ゅ' | 'ょ' | 'っ' | 'ん' | 'ー' | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ')
}

enum Token {
    /// A kana that has to be in the reading as it is.
    Kana(char),
    /// Kanji, digits or letters, one after another.
    Run(String),
    /// Punctuation and spaces, which the reading may leave out.
    Other(char),
}

fn tokens(text: &str) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::new();
    for c in text.chars() {
        if needs_reading(c) {
            match out.last_mut() {
                Some(Token::Run(run)) => run.push(c),
                _ => out.push(Token::Run(c.into())),
            }
        } else {
            out.push(if is_kana(c) { Token::Kana(c) } else { Token::Other(c) });
        }
    }
    out
}

/// The best way to read the rest of the text with the rest of the reading.
#[derive(Clone, Copy)]
struct Best {
    /// Signs that it is wrong.
    cost: usize,
    /// How many ways are as good.
    ways: usize,
    /// Kana this token takes.
    take: usize,
}

/// `text` with its reading placed above the kanji. `None` if there is
/// nothing to place, the reading doesn't fit the text, or it fits in more
/// than one way. Spaces between words in the reading help to tell.
pub fn align(text: &str, reading: &str) -> Option<Vec<Part>> {
    let tokens = tokens(text.trim());
    if !tokens.iter().any(|t| matches!(t, Token::Run(_))) {
        return None;
    }
    // The reading's letters, and how many gaps come before each.
    let mut kana = Vec::new();
    let mut gaps = Vec::new();
    let mut seen = 0;
    for c in reading.chars() {
        if c.is_alphanumeric() || is_kana(c) {
            kana.push(c);
            gaps.push(seen);
        } else {
            seen += 1;
        }
    }
    let end = kana.len();
    // best[t][at]: tokens from `t` on, read with the kana from `at` on.
    let mut best: Vec<Vec<Option<Best>>> = vec![vec![None; end + 1]; tokens.len() + 1];
    best[tokens.len()][end] = Some(Best { cost: 0, ways: 1, take: 0 });
    for (t, token) in tokens.iter().enumerate().rev() {
        let next = &best[t + 1];
        let mut row: Vec<Option<Best>> = vec![None; end + 1];
        for at in 0..=end {
            row[at] = match token {
                Token::Other(_) => next[at].map(|b| Best { take: 0, ..b }),
                Token::Kana(c) => (at < end && hiragana(kana[at]) == hiragana(*c)).then(|| next[at + 1]).flatten().map(|b| Best { take: 1, ..b }),
                Token::Run(_) if at == end || never_first(kana[at]) => None,
                Token::Run(run) => {
                    let least = run.chars().filter(|c| kanji::is_kanji(*c)).count();
                    let mut found: Option<Best> = None;
                    for to in at + 1..=end {
                        let Some(rest) = next[to] else { continue };
                        // A run seldom spans words, or has less than a kana
                        // for each kanji.
                        let cost = rest.cost + (gaps[to - 1] - gaps[at]) + if to - at < least { 4 } else { 0 };
                        let ways = match found {
                            Some(b) if b.cost < cost => continue,
                            Some(b) if b.cost == cost => b.ways.saturating_add(rest.ways),
                            _ => rest.ways,
                        };
                        found = Some(Best { cost, ways, take: to - at });
                    }
                    found
                }
            };
        }
        best[t] = row;
    }
    if best[0][0]?.ways != 1 {
        return None;
    }
    let mut parts: Vec<Part> = Vec::new();
    let mut at = 0;
    for (t, token) in tokens.iter().enumerate() {
        let take = best[t][at]?.take;
        match token {
            Token::Run(run) => {
                let ruby: String = kana[at..at + take].iter().collect();
                let same = ruby.eq_ignore_ascii_case(run);
                parts.push(Part { text: run.clone(), ruby: (!same).then_some(ruby) });
            }
            Token::Kana(c) | Token::Other(c) => match parts.last_mut() {
                Some(p) if p.ruby.is_none() => p.text.push(*c),
                _ => parts.push(Part::plain(*c)),
            },
        }
        at += take;
    }
    parts.iter().any(|p| p.ruby.is_some()).then_some(parts)
}

/// [`align`] for a saved word, whose reading may list several: the first one.
pub fn word(text: &str, reading: &str) -> Option<Vec<Part>> {
    align(text, reading.trim().split(SEPARATORS).next()?)
}

/// A sentence that has no reading of its own, with the saved word `entry`
/// read wherever it appears. `None` if it doesn't, or if its reading there
/// isn't certain.
pub fn word_in(sentence: &str, entry: &DailyEntry) -> Option<Vec<Part>> {
    if is_several(&entry.reading) {
        return None;
    }
    let mut stem = word(&entry.japanese, &entry.reading)?;
    let mut out: Vec<Part> = Vec::new();
    loop {
        let form: String = stem.iter().map(|p| p.text.as_str()).collect();
        let starts = form.chars().next().is_some_and(needs_reading);
        let ends = form.chars().next_back().is_some_and(needs_reading);
        let mut done = 0;
        for (at, _) in sentence.match_indices(&form) {
            let (before, after) = (&sentence[..at], &sentence[at + form.len()..]);
            // Part of a longer word, as 日 is in 日本.
            if (starts && before.chars().next_back().is_some_and(needs_reading)) || (ends && after.chars().next().is_some_and(needs_reading)) {
                continue;
            }
            if at > done {
                out.push(Part::plain(&sentence[done..at]));
            }
            out.extend(stem.iter().cloned());
            done = at + form.len();
        }
        if done > 0 {
            if done < sentence.len() {
                out.push(Part::plain(&sentence[done..]));
            }
            return Some(out);
        }
        // Other forms: 食べます has 食べ. Not down to the kanji alone, which
        // may be read another way: 来る is くる, but 来ます is きます.
        let last = stem.last_mut().filter(|p| p.ruby.is_none())?;
        last.text.pop();
        if last.text.is_empty() {
            return None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EntryDraft;
    use crate::{grammar, proverbs};

    /// `食[た]べる`
    fn show(parts: Option<Vec<Part>>) -> String {
        let Some(parts) = parts else { return "none".into() };
        parts.into_iter().map(|p| p.ruby.map_or(p.text.clone(), |r| format!("{}[{r}]", p.text))).collect()
    }

    #[test]
    fn places_readings() {
        for (text, reading, want) in [
            ("食べる", "たべる", "食[た]べる"),
            ("日本語", "にほんご", "日本語[にほんご]"),
            ("お父さん", "おとうさん", "お父[とう]さん"),
            ("取り引き", "とりひき", "取[と]り引[ひ]き"),
            ("消しゴム", "けしごむ", "消[け]しゴム"),
            ("消しゴム", "ケシゴム", "消[ケ]しゴム"),
            ("人々", "ひとびと", "人々[ひとびと]"),
            ("一ヶ月", "いっかげつ", "一ヶ月[いっかげつ]"),
            ("3時に", "さんじ に", "3時[さんじ]に"),
            ("Tシャツを着る", "Tシャツ を きる", "Tシャツを着[き]る"),
            ("母の日", "ははのひ", "母[はは]の日[ひ]"),
            ("母は、元気です。", "はは は げんき です。", "母[はは]は、元気[げんき]です。"),
        ] {
            assert_eq!(show(align(text, reading)), want);
        }
    }

    #[test]
    fn gives_none_when_unsure() {
        for (text, reading) in [
            ("ありがとう", "ありがとう"),
            ("食べる", "のむ"),
            ("食べる", ""),
            ("食べる", "taberu"),
            ("", ""),
            // す|き|きら|い or すき|き|ら|い?
            ("好き嫌い", "すききらい"),
        ] {
            assert_eq!(align(text, reading), None, "{text}");
        }
        assert_eq!(show(word("日本", "にほん、にっぽん")), "日本[にほん]");
        assert!(is_several("にほん、にっぽん") && !is_several("にほん"));
    }

    #[test]
    fn every_built_in_sentence_gets_its_reading() {
        let grammar = grammar::POINTS.iter().flat_map(|p| p.examples).map(|e| (e.japanese, e.reading));
        let all = grammar.chain(proverbs::DAILY_PROVERBS.iter().map(|p| (p.japanese, p.reading)));
        let mut failed = Vec::new();
        for (text, reading) in all.filter(|(t, _)| t.chars().any(needs_reading)) {
            match align(text, reading) {
                None => failed.push(format!("{text} / {reading}")),
                Some(parts) => assert_eq!(parts.iter().map(|p| p.text.as_str()).collect::<String>(), text),
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }

    #[test]
    fn marks_the_word_in_a_sentence() {
        let entry = |japanese: &str, reading: &str| {
            let draft = EntryDraft { japanese: japanese.into(), reading: reading.into(), translation: "t".into(), ..Default::default() };
            draft.build(None, || "a".into(), "2026-12-01".parse().unwrap(), 0).unwrap()
        };
        for (word, reading, sentence, want) in [
            ("食べる", "たべる", "肉を食べる。", "肉を食[た]べる。"),
            ("食べる", "たべる", "肉を食べました。", "肉を食[た]べました。"),
            ("来る", "くる", "彼は来ます。", "none"),
            ("飲む", "のむ", "水を飲みます。", "none"),
            ("日", "ひ", "日本は日が長い。", "日本は日[ひ]が長い。"),
            ("人", "ひと", "三人です。", "none"),
            ("日本", "にほん、にっぽん", "日本です。", "none"),
            ("猫", "ねこ", "猫と猫", "猫[ねこ]と猫[ねこ]"),
        ] {
            assert_eq!(show(word_in(sentence, &entry(word, reading))), want);
        }
    }
}
