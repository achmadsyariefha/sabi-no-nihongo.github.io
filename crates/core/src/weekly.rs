//! The weekly summary (Phase 46): the last 7 days next to the 7 before,
//! across reviews and every quiz, and what was missed most this week.

use std::collections::BTreeMap;

use crate::date::DateKey;
use crate::history::ReviewEvent;
use crate::model::DailyEntry;

/// Where an answer was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Quiz {
    /// Reviews and quizzes of your saved words.
    Words,
    Kanji,
    Grammar,
    Forms,
    Listening,
    Numbers,
    Pairs,
    Particles,
    Sentences,
    Keigo,
    Giving,
}

impl Quiz {
    pub fn label(self) -> &'static str {
        match self {
            Quiz::Words => "Your words",
            Quiz::Kanji => "Kanji",
            Quiz::Grammar => "Grammar",
            Quiz::Forms => "Word forms",
            Quiz::Listening => "Listening",
            Quiz::Numbers => "Numbers",
            Quiz::Pairs => "Verb pairs",
            Quiz::Particles => "Particles",
            Quiz::Sentences => "Sentence building",
            Quiz::Keigo => "Keigo",
            Quiz::Giving => "Giving and receiving",
        }
    }

    /// Where `e` was given, and what it was about: the id the Review
    /// page's figures use (a word's id, the kanji, a point's or pair's id,
    /// a form's id, a listening key, a number key, a particle's key, a
    /// sentence's id, or a keigo word's or giving verb's). `None` for an answer this version doesn't know.
    pub fn of(e: &ReviewEvent) -> Option<(Quiz, String)> {
        // The same order as the Review page's figures.
        if let Some(k) = e.kanji() {
            Some((Quiz::Kanji, k.to_string()))
        } else if e.is_kanji() {
            None
        } else if let Some(p) = e.grammar() {
            Some((Quiz::Grammar, p.id.to_owned()))
        } else if let Some(key) = e.listening() {
            Some((Quiz::Listening, key.to_owned()))
        } else if let Some(key) = e.number() {
            Some((Quiz::Numbers, key.to_owned()))
        } else if let Some(p) = e.verb_pair() {
            Some((Quiz::Pairs, p.id.to_owned()))
        } else if let Some(p) = e.particle() {
            Some((Quiz::Particles, p.key.to_owned()))
        } else if let Some(l) = e.built() {
            Some((Quiz::Sentences, l.id.clone()))
        } else if let Some(w) = e.keigo() {
            Some((Quiz::Keigo, w.id.to_owned()))
        } else if let Some(v) = e.giving() {
            Some((Quiz::Giving, v.id.to_owned()))
        } else if let Some(f) = e.form() {
            Some((Quiz::Forms, f.id().to_owned()))
        } else {
            e.is_word().then(|| (Quiz::Words, e.id.clone()))
        }
    }
}

/// Answers given and how many were right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub answers: u32,
    pub right: u32,
}

impl Tally {
    fn add(&mut self, correct: bool) {
        self.answers += 1;
        self.right += u32::from(correct);
    }

    /// Percent right; `None` with no answers.
    pub fn accuracy(self) -> Option<u32> {
        (self.answers > 0).then(|| (self.right * 100 + self.answers / 2) / self.answers)
    }
}

/// Seven days.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Week {
    pub all: Tally,
    pub quizzes: BTreeMap<Quiz, Tally>,
    /// Days with at least one answer.
    pub days: u32,
    /// Words saved for these days.
    pub new_words: u32,
}

/// Something missed this week.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Weak {
    pub quiz: Quiz,
    /// What it was about, as in [`Quiz::of`].
    pub key: String,
    pub wrong: u32,
    pub answers: u32,
}

/// The week to today, the week before, and what to work on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Weekly {
    pub this: Week,
    pub last: Week,
    /// Missed most this week, most misses first (at most 3).
    pub weakest: Vec<Weak>,
}

impl Weekly {
    pub fn is_empty(&self) -> bool {
        self.this.all.answers == 0 && self.last.all.answers == 0 && self.this.new_words == 0 && self.last.new_words == 0
    }
}

/// The weekly summary. `history` may be in any order; `day_of` gives an
/// answer's day from its time.
pub fn weekly(history: &[ReviewEvent], entries: &[DailyEntry], today: DateKey, day_of: impl Fn(i64) -> DateKey) -> Weekly {
    // The first day of this week (today and the 6 before), and of the last.
    let mut this_start = today;
    for _ in 0..6 {
        this_start = this_start.prev();
    }
    let mut last_start = this_start;
    for _ in 0..7 {
        last_start = last_start.prev();
    }
    let week_of = |day: DateKey| {
        if day > today || day < last_start {
            None
        } else {
            Some(day >= this_start)
        }
    };
    let mut out = Weekly::default();
    let mut days: [std::collections::BTreeSet<DateKey>; 2] = Default::default();
    let mut missed: BTreeMap<(Quiz, String), Tally> = BTreeMap::new();
    for e in history {
        let day = day_of(e.at);
        let Some(this) = week_of(day) else { continue };
        let Some((quiz, key)) = Quiz::of(e) else { continue };
        let week = if this { &mut out.this } else { &mut out.last };
        week.all.add(e.correct);
        week.quizzes.entry(quiz).or_default().add(e.correct);
        days[usize::from(this)].insert(day);
        if this {
            missed.entry((quiz, key)).or_default().add(e.correct);
        }
    }
    out.last.days = days[0].len() as u32;
    out.this.days = days[1].len() as u32;
    for entry in entries {
        match week_of(entry.date) {
            Some(true) => out.this.new_words += 1,
            Some(false) => out.last.new_words += 1,
            None => {}
        }
    }
    let mut weakest: Vec<Weak> = missed
        .into_iter()
        .filter(|(_, t)| t.right < t.answers)
        .map(|((quiz, key), t)| Weak { quiz, key, wrong: t.answers - t.right, answers: t.answers })
        .collect();
    // Most misses, then the worst share of them.
    weakest.sort_by(|a, b| b.wrong.cmp(&a.wrong).then((b.wrong * a.answers).cmp(&(a.wrong * b.answers))));
    weakest.truncate(3);
    out.weakest = weakest;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::{build_event_id, particle_event_id};
    use crate::model::EntryDraft;
    use crate::quiz::QuizMode;

    const DAY: i64 = 86_400_000;

    fn d(s: &str) -> DateKey {
        s.parse().unwrap()
    }

    /// Day 0 is 2026-12-01.
    fn day_of(at: i64) -> DateKey {
        let mut day = d("2026-12-01");
        for _ in 0..at.div_euclid(DAY) {
            day = day.next();
        }
        if at < 0 {
            day = day.prev();
        }
        day
    }

    fn answer(day: i64, id: String, correct: bool) -> ReviewEvent {
        ReviewEvent { at: day * DAY + 1, id, correct, mode: QuizMode::Choice }
    }

    fn word(id: &str, date: &str) -> DailyEntry {
        let draft = EntryDraft { japanese: "猫".into(), reading: "ねこ".into(), translation: "cat".into(), ..Default::default() };
        draft.build(None, || id.into(), d(date), 0).unwrap()
    }

    #[test]
    fn compares_the_last_7_days_with_the_7_before() {
        let ni = crate::particles::particle_by_key("ni").unwrap();
        let line = crate::building::line_by_id("p-wa-1").unwrap();
        // Today is day 13 (2026-12-14): this week is days 7 to 13.
        let history = vec![
            answer(-1, "w1".into(), true), // too old
            answer(0, "w1".into(), true),
            answer(6, "w1".into(), false),
            answer(6, "w1".into(), true),
            answer(7, "w1".into(), true),
            answer(9, particle_event_id(ni), false),
            answer(9, particle_event_id(ni), false),
            answer(9, particle_event_id(ni), true),
            answer(13, build_event_id(line), false),
            answer(13, "kanji:猫".into(), true),
            answer(14, "w1".into(), true), // tomorrow
            answer(13, "listen:".into(), true),
        ];
        let entries = [word("w1", "2026-12-07"), word("w2", "2026-12-08"), word("w3", "2026-12-14")];
        let w = weekly(&history, &entries, d("2026-12-14"), day_of);
        assert_eq!(w.last.all, Tally { answers: 3, right: 2 });
        assert_eq!((w.last.days, w.last.new_words), (2, 1));
        assert_eq!(w.this.all, Tally { answers: 7, right: 4 });
        assert_eq!((w.this.days, w.this.new_words), (3, 2));
        assert_eq!(w.this.all.accuracy(), Some(57));
        assert_eq!(w.this.quizzes[&Quiz::Particles], Tally { answers: 3, right: 1 });
        assert_eq!(w.this.quizzes[&Quiz::Kanji], Tally { answers: 1, right: 1 });
        assert_eq!(w.this.quizzes[&Quiz::Listening], Tally { answers: 1, right: 1 });
        let weakest: Vec<(Quiz, &str, u32)> = w.weakest.iter().map(|m| (m.quiz, m.key.as_str(), m.wrong)).collect();
        assert_eq!(weakest, [(Quiz::Particles, "ni", 2), (Quiz::Sentences, "p-wa-1", 1)]);
        assert!(!w.is_empty());
        assert!(weekly(&[], &[], d("2026-12-14"), day_of).is_empty());
    }
}
