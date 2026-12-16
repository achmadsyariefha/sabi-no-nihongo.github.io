//! Listening practice (Phase 33): type the word you heard, or pick what a
//! sentence you heard means. Hearing a word and picking its meaning is a
//! mode of the Review page ([`crate::quiz::QuizMode::Listen`]).
//!
//! Sentences are the grammar points' examples. Answers are kept in the
//! review history under `listen:<word id>` and `listen:grammar:<point>`.
//!
//! Phase 48 adds building what you hear: a sentence of
//! [`crate::building`] is read aloud, without its English, and you tap its
//! pieces into order. Kept under `listen:build:<line id>`.

use std::collections::BTreeMap;

use crate::building::{self, Line};
use crate::grammar::{self, Example, Point};
use crate::history::ReviewEvent;
use crate::model::DailyEntry;
use crate::quiz::{self, CHOICES, Choice};
use crate::score::{self, Score};

/// Scores by what was heard: a word's id or a point's tag
/// (`grammar:<point>`).
pub type Scores = BTreeMap<String, Score>;

/// The name a point's sentences are scored under.
pub fn point_key(point: &Point) -> String {
    format!("{}{}", grammar::PREFIX, point.id)
}

/// What a sentence built from hearing is scored under.
pub const LINE_PREFIX: &str = "build:";

/// The name a sentence built from hearing is scored under.
pub fn line_key(line: &Line) -> String {
    format!("{LINE_PREFIX}{}", line.id)
}

/// The sentence a key is about, if it is one built from hearing.
pub fn line(key: &str) -> Option<&'static Line> {
    building::line_by_id(key.strip_prefix(LINE_PREFIX)?)
}

/// The next sentence to build from hearing: those missed lately or not
/// heard yet more often, none of `recent` while others are left.
pub fn next_line(scores: &Scores, recent: &[&str], rand_below: impl FnMut(usize) -> usize) -> Option<building::Question> {
    let heard: building::Scores = scores.iter().filter_map(|(k, s)| Some((line(k)?.id.as_str(), *s))).collect();
    building::question(&heard, recent, rand_below)
}

/// The score of everything heard so far. `history` is oldest first.
pub fn scores(history: &[ReviewEvent]) -> Scores {
    score::scores(history, |e| e.listening().map(str::to_owned))
}

/// Whether `key` is still something to practise: a saved word, or a point
/// this version has.
pub fn is_known(key: &str, entries: &[DailyEntry]) -> bool {
    if key.starts_with(LINE_PREFIX) {
        return line(key).is_some();
    }
    match key.strip_prefix(grammar::PREFIX) {
        Some(id) => grammar::point(id).is_some(),
        None => entries.iter().any(|e| e.id == key),
    }
}

/// How many words and points are weak, and how many are going well.
pub fn tally(scores: &Scores, entries: &[DailyEntry]) -> (usize, usize) {
    let known = scores.iter().filter(|(k, _)| is_known(k, entries));
    known.fold((0, 0), |(weak, good), (_, s)| if s.is_weak() { (weak + 1, good) } else { (weak, good + 1) })
}

/// What to read aloud for a word: its first reading rather than its kanji,
/// which a voice may read another way. `None` if it has no reading.
pub fn spoken(entry: &DailyEntry) -> Option<String> {
    let reading = quiz::hint_answer(entry, false)?;
    // 母 is はは, but voices tend to say a final は as the particle "wa".
    // Katakana is never read as a particle.
    let particle = ['は', 'へ'].into_iter().any(|p| reading.ends_with(p) && !entry.japanese.trim().ends_with(p));
    Some(if particle { to_katakana(&reading) } else { reading })
}

pub(crate) fn to_katakana(text: &str) -> String {
    text.chars().map(|c| if matches!(c, 'ぁ'..='ゖ') { char::from_u32(c as u32 + 0x60).unwrap_or(c) } else { c }).collect()
}

/// Whether `typed` (kana, romaji or as written) is what [`spoken`] says. `None` if
/// nothing readable was typed.
pub fn check_word(entry: &DailyEntry, typed: &str) -> Option<bool> {
    if typed.trim().is_empty() {
        return None;
    }
    let right = quiz::kana_key(&quiz::hint_answer(entry, false)?);
    // A Japanese keyboard may have turned it into kanji.
    if typed.trim() == entry.japanese.trim() {
        return Some(true);
    }
    let typed = quiz::typed_key(typed)?;
    // こんにちは ends in the particle, heard as "wa".
    let as_heard = right.strip_suffix('は').filter(|_| entry.japanese.trim().ends_with('は')).map(|r| format!("{r}わ"));
    Some(typed == right || as_heard.is_some_and(|h| typed == h))
}

fn weight(scores: &Scores, key: &str) -> usize {
    scores.get(key).copied().unwrap_or_default().weight()
}

/// The next word to hear, as its place in `entries`: those missed lately or
/// not heard yet more often, and not the word `last` again unless it is the
/// only one. `rand_below(n)` must return a number in `0..n`.
pub fn next_word(entries: &[DailyEntry], scores: &Scores, last: Option<&str>, mut rand_below: impl FnMut(usize) -> usize) -> Option<usize> {
    let mut pool: Vec<usize> = (0..entries.len()).filter(|&i| spoken(&entries[i]).is_some()).collect();
    if pool.len() > 1 {
        pool.retain(|&i| Some(entries[i].id.as_str()) != last);
    }
    if pool.is_empty() {
        return None;
    }
    let weights: Vec<usize> = pool.iter().map(|&i| weight(scores, &entries[i].id)).collect();
    Some(pool[score::pick_weighted(&weights, rand_below(weights.iter().sum()))?])
}

/// A sentence to hear, and translations to pick from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence {
    pub point: &'static Point,
    pub example: &'static Example,
    pub choice: Choice,
}

/// The next sentence, from points of `level` if given: those missed lately
/// or not heard yet more often, never the point `last` again. Wrong choices
/// are other points' sentences.
pub fn next_sentence(scores: &Scores, last: Option<&str>, level: Option<u8>, mut rand_below: impl FnMut(usize) -> usize) -> Option<Sentence> {
    let at_level = |p: &&Point| level.is_none_or(|l| p.level == l);
    let pool: Vec<&'static Point> = grammar::POINTS.iter().filter(at_level).filter(|p| Some(p.id) != last).collect();
    if pool.is_empty() {
        return None;
    }
    let weights: Vec<usize> = pool.iter().map(|p| weight(scores, &point_key(p))).collect();
    let point = pool[score::pick_weighted(&weights, rand_below(weights.iter().sum()))?];
    let example = &point.examples[rand_below(point.examples.len())];
    Some(sentence(point, example, level, rand_below))
}

/// `example` of `point` to hear, with wrong choices from points of `level`
/// if given.
pub fn sentence(point: &'static Point, example: &'static Example, level: Option<u8>, mut rand_below: impl FnMut(usize) -> usize) -> Sentence {
    let at_level = |p: &&Point| level.is_none_or(|l| p.level == l);
    let mut others: Vec<&str> =
        grammar::POINTS.iter().filter(at_level).filter(|p| p.id != point.id).flat_map(|p| p.examples).map(|e| e.english).collect();
    let take = (CHOICES - 1).min(others.len());
    for i in 0..take {
        let j = i + rand_below(others.len() - i);
        others.swap(i, j);
    }
    let mut options: Vec<String> = others[..take].iter().map(|s| (*s).to_owned()).collect();
    let answer = rand_below(take + 1);
    options.insert(answer, example.english.to_owned());
    Sentence { point, example, choice: Choice { options, answer } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::listening_event_id;
    use crate::model::EntryDraft;

    fn entry(id: &str, jp: &str, rd: &str) -> DailyEntry {
        let d = EntryDraft { japanese: jp.into(), reading: rd.into(), translation: "t".into(), ..Default::default() };
        d.build(None, || id.into(), "2026-12-01".parse().unwrap(), 1).unwrap()
    }

    #[test]
    fn says_the_reading() {
        assert_eq!(spoken(&entry("a", "今日", "きょう、こんにち")).as_deref(), Some("きょう"));
        assert_eq!(spoken(&entry("a", "コーヒー", "")).as_deref(), Some("コーヒー"));
        assert_eq!(spoken(&entry("a", "猫", "")), None, "nothing to check against");
        assert_eq!(spoken(&entry("a", "母", "はは")).as_deref(), Some("ハハ"));
        assert_eq!(spoken(&entry("a", "こんにちは", "")).as_deref(), Some("こんにちは"));
    }

    #[test]
    fn checks_what_was_heard() {
        let check = |jp, rd, typed| check_word(&entry("a", jp, rd), typed);
        assert_eq!(check("食べる", "たべる", "taberu"), Some(true));
        assert_eq!(check("食べる", "たべる", "タベル"), Some(true));
        assert_eq!(check("食べる", "たべる", "食べる"), Some(true), "as a Japanese keyboard writes it");
        assert_eq!(check("食べる", "たべる", "tabemasu"), Some(false));
        assert_eq!(check("続く", "つづく", "つずく"), Some(true), "they sound the same");
        assert_eq!(check("東京", "とうきょう", "tōkyō"), Some(true));
        assert_eq!(check("今日", "きょう、こんにち", "こんにち"), Some(false), "only the reading that was read");
        assert_eq!(check("こんにちは", "", "konnichiwa"), Some(true));
        assert_eq!(check("こんにちは", "", "こんにちは"), Some(true));
        assert_eq!(check("母", "はは", "はわ"), Some(false));
        assert_eq!(check("母", "はは", "haha"), Some(true));
        assert_eq!(check("母", "はは", " "), None);
        assert_eq!(check("母", "はは", "xq"), None);
    }

    #[test]
    fn picks_words_to_hear() {
        let words = [entry("a", "猫", "ねこ"), entry("b", "犬", ""), entry("c", "水", "みず")];
        let mut s = Scores::new();
        assert_eq!(next_word(&words, &s, None, |n| n - 1), Some(2));
        assert_eq!(next_word(&words, &s, Some("c"), |n| n - 1), Some(0));
        assert_eq!(next_word(&words[..1], &s, Some("a"), |_| 0), Some(0), "the only one");
        assert_eq!(next_word(&words[1..2], &s, None, |_| 0), None);
        s.insert("a".into(), Score { right: 5, total: 5 });
        assert_eq!(next_word(&words, &s, None, |n| { assert_eq!(n, 7); 1 }), Some(2), "a is known well");
    }

    #[test]
    fn picks_sentences_with_four_translations() {
        for level in [None, Some(5), Some(4)] {
            for seed in 0..200 {
                let mut n: usize = seed;
                let q = next_sentence(&Scores::new(), Some("wa"), level, |k| {
                    n = (n * 31 + 7) % 10_007;
                    n % k
                })
                .unwrap();
                assert_ne!(q.point.id, "wa");
                assert!(level.is_none_or(|l| q.point.level == l));
                assert_eq!(q.choice.options[q.choice.answer], q.example.english);
                let mut unique = q.choice.options.clone();
                unique.sort();
                unique.dedup();
                assert_eq!(unique.len(), 4);
            }
        }
        assert_eq!(next_sentence(&Scores::new(), None, Some(1), |_| 0), None);
    }

    #[test]
    fn every_translation_is_different() {
        let mut all: Vec<&str> = grammar::POINTS.iter().flat_map(|p| p.examples).map(|e| e.english).collect();
        let n = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), n, "two right choices otherwise");
    }

    #[test]
    fn scores_words_and_sentences() {
        let ev = |key: &str, correct| ReviewEvent { at: 1, id: listening_event_id(key), correct, mode: Default::default() };
        let mut h = vec![ev("a", false), ev("a", true), ev("grammar:wa", true), ev("gone", false), ev("grammar:later", false)];
        h.push(ReviewEvent { id: "a".into(), ..h[0].clone() });
        let s = scores(&h);
        assert_eq!(s.len(), 4);
        assert_eq!(s["a"], Score { right: 1, total: 2 });
        assert_eq!(tally(&s, &[entry("a", "猫", "ねこ")]), (1, 1));
    }

    #[test]
    fn builds_sentences_heard() {
        let line = crate::building::line_by_id("p-wa-1").unwrap();
        let key = line_key(line);
        assert_eq!(super::line(&key), Some(line));
        assert!(is_known(&key, &[]));
        assert!(!is_known("build:nope", &[]));
        // A grammar point named like the prefix is still a point.
        assert_eq!(super::line("grammar:te-form"), None);

        let history = vec![ReviewEvent { at: 1, id: listening_event_id(&key), correct: false, mode: crate::quiz::QuizMode::Choice }];
        let scores = scores(&history);
        assert!(scores[&key].is_weak());
        assert_eq!(tally(&scores, &[]), (1, 0));
        // Built-from-hearing answers aren't sentence building answers.
        assert!(crate::building::scores(&history).is_empty());
        assert_eq!(history[0].built(), None);

        let q = next_line(&scores, &[], |_| 0).unwrap();
        assert_eq!(q.line.pieces.len(), q.shuffled.len());
        let others: Vec<&str> = crate::building::lines().iter().map(|l| l.id.as_str()).filter(|id| *id != line.id).collect();
        assert_eq!(next_line(&scores, &others, |_| 0).map(|q| q.line.id.as_str()), Some(line.id.as_str()), "only one left");
    }
}
