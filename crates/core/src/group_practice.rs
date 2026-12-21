//! Practising the words of one kanji group (Phase 50): their readings, then
//! their meanings. The same kanji is read differently from word to word
//! (食べる, 朝食), which is what this is for.

use crate::history::ReviewEvent;
use crate::kanji::is_kanji;
use crate::model::DailyEntry;
use crate::quiz::{self, Choice, QuizMode};
use crate::score::{Score, scores};

/// Words in a round, so a big group stays short.
pub const MAX_WORDS: usize = 8;

/// One question about a word.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub word: DailyEntry,
    /// [`QuizMode::TypeReading`] or [`QuizMode::Choice`].
    pub mode: QuizMode,
}

fn asks_reading(word: &DailyEntry) -> bool {
    word.japanese.chars().any(is_kanji) && !quiz::reading_answers(word).is_empty()
}

fn asks_meaning(word: &DailyEntry, pool: &[DailyEntry]) -> bool {
    quiz::meaning_choices(word, pool, |_| 0).is_some()
}

/// Whether there is anything to ask about these words. `pool` is all the
/// saved words.
pub fn can_practise(words: &[DailyEntry], pool: &[DailyEntry]) -> bool {
    words.iter().any(|w| asks_reading(w) || asks_meaning(w, pool))
}

/// A round: up to [`MAX_WORDS`] of the group's words, the ones going worst
/// or not answered yet first. All readings are asked before any meaning,
/// since a meaning question shows the reading.
pub fn round(words: &[DailyEntry], pool: &[DailyEntry], history: &[ReviewEvent], mut rand_below: impl FnMut(usize) -> usize) -> Vec<Question> {
    let scores = scores(history, |e| words.iter().find(|w| w.id == e.id).map(|w| w.id.as_str()));
    let mut chosen: Vec<&DailyEntry> = words.iter().collect();
    shuffle(&mut chosen, &mut rand_below);
    chosen.sort_by_key(|w| std::cmp::Reverse(scores.get(w.id.as_str()).copied().unwrap_or(Score::default()).weight()));
    chosen.truncate(MAX_WORDS);

    let mut out = Vec::new();
    for mode in [QuizMode::TypeReading, QuizMode::Choice] {
        shuffle(&mut chosen, &mut rand_below);
        let asked = chosen.iter().filter(|w| if mode == QuizMode::Choice { asks_meaning(w, pool) } else { asks_reading(w) });
        out.extend(asked.map(|w| Question { word: (*w).clone(), mode }));
    }
    out
}

/// The meanings to pick from, those of the group's other words first.
pub fn choices(q: &Question, group: &[DailyEntry], pool: &[DailyEntry], rand_below: impl FnMut(usize) -> usize) -> Option<Choice> {
    if q.mode != QuizMode::Choice {
        return None;
    }
    quiz::meaning_choices_near(&q.word, group, pool, rand_below)
}

fn shuffle<T>(list: &mut [T], rand_below: &mut impl FnMut(usize) -> usize) {
    for i in (1..list.len()).rev() {
        list.swap(i, rand_below(i + 1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EntryDraft;

    fn word(japanese: &str, reading: &str, translation: &str) -> DailyEntry {
        let draft = EntryDraft { japanese: japanese.into(), reading: reading.into(), translation: translation.into(), ..Default::default() };
        draft.build(None, || japanese.into(), "2026-12-01".parse().unwrap(), 0).unwrap()
    }

    fn event(id: &str, correct: bool) -> ReviewEvent {
        ReviewEvent { at: 0, id: id.into(), correct, mode: QuizMode::Choice }
    }

    #[test]
    fn asks_each_reading_then_each_meaning() {
        let words = [word("食べる", "たべる", "to eat"), word("朝食", "ちょうしょく", "breakfast"), word("食器", "", "tableware")];
        let q = round(&words, &words, &[], |_| 0);
        let modes: Vec<_> = q.iter().map(|q| q.mode).collect();
        // 食器 has no reading saved, so only its meaning is asked.
        assert_eq!(modes, [QuizMode::TypeReading, QuizMode::TypeReading, QuizMode::Choice, QuizMode::Choice, QuizMode::Choice]);
        assert!(q[..2].iter().all(|q| q.word.japanese != "食器"));
        assert!(can_practise(&words, &words));
        let same = [word("食器", "", "x"), word("食品", "", "X")];
        assert!(!can_practise(&same, &same) && round(&same, &same, &[], |_| 0).is_empty());
    }

    #[test]
    fn a_big_group_asks_what_goes_worst() {
        let words: Vec<_> = (0..12).map(|i| word(&format!("食{i}"), "しょく", &format!("m{i}"))).collect();
        // The first four are known.
        let history: Vec<_> = (0..20).map(|i| event(&format!("食{}", i % 4), true)).collect();
        for r in [0, 1] {
            let q = round(&words, &words, &history, |n| r.min(n - 1));
            assert_eq!(q.len(), 2 * MAX_WORDS);
            assert!(q.iter().all(|q| words[4..].contains(&q.word)));
        }
    }

    #[test]
    fn wrong_meanings_come_from_the_group_first() {
        let group = [word("食べる", "たべる", "to eat"), word("朝食", "ちょうしょく", "breakfast"), word("食べ物", "たべもの", "food")];
        let mut pool: Vec<_> = (0..20).map(|i| word(&format!("w{i}"), "", &format!("m{i}"))).collect();
        pool.extend(group.iter().cloned());
        let q = Question { word: group[0].clone(), mode: QuizMode::Choice };
        for r in 0..20 {
            let c = choices(&q, &group, &pool, |n| r % n).unwrap();
            assert_eq!(c.options.len(), quiz::CHOICES);
            assert_eq!(c.options[c.answer], "to eat");
            assert!(["breakfast", "food"].iter().all(|m| c.options.iter().any(|o| o == m)), "{:?}", c.options);
        }
        assert_eq!(choices(&Question { mode: QuizMode::TypeReading, ..q }, &group, &pool, |_| 0), None);
    }
}
