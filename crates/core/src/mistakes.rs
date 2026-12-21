//! The mistakes notebook (Phase 43): what you got wrong lately in the
//! grammar, word form, number, verb pair, particle and sentence building
//! (Phase 47) quizzes (and in
//! mixed practice, which uses the same answers). Something is in it while
//! your last answer about it was wrong, within [`WINDOW_DAYS`]; get it
//! right once and it leaves.
//!
//! Answers are kept by what they were about (a grammar point, a form, a
//! number item, a pair, a particle), not by the exact question, so the
//! notebook lists those, and practising one asks a fresh question about it.
//! Sentence building is kept by sentence, so practising one builds it again.

use std::collections::BTreeMap;

use crate::conjugate::Form;
use crate::building::Line;
use crate::grammar::Point;
use crate::history::ReviewEvent;
use crate::mixed::Kind;
use crate::particles::Particle;
use crate::srs::DAY_MS;
use crate::verb_pairs::Pair;

/// How far back mistakes are listed.
pub const WINDOW_DAYS: i64 = 30;

/// What a mistake was about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Topic {
    Grammar(&'static Point),
    Form(Form),
    /// A number answer's key (see [`crate::numbers::Item::key`]).
    Number(String),
    Pair(&'static Pair),
    Particle(&'static Particle),
    Sentence(&'static Line),
}

impl Topic {
    /// What an answer was about, if it was one of these quizzes and this
    /// version knows it.
    pub fn of(e: &ReviewEvent) -> Option<Topic> {
        if let Some(p) = e.grammar() {
            return Some(Topic::Grammar(p));
        }
        if let Some(f) = e.form() {
            return Some(Topic::Form(f));
        }
        // Picking a counter (Phase 51) isn't in mixed practice or here.
        if let Some(k) = e.number().filter(|k| crate::counting::picked(k).is_none()) {
            return crate::numbers::key_label(k).map(|_| Topic::Number(k.to_owned()));
        }
        if let Some(p) = e.verb_pair() {
            return Some(Topic::Pair(p));
        }
        if let Some(p) = e.particle() {
            return Some(Topic::Particle(p));
        }
        e.built().map(Topic::Sentence)
    }

    pub fn kind(&self) -> Kind {
        match self {
            Topic::Grammar(_) => Kind::Grammar,
            Topic::Form(_) => Kind::Forms,
            Topic::Number(_) => Kind::Numbers,
            Topic::Pair(_) => Kind::Pairs,
            Topic::Particle(_) => Kind::Particles,
            Topic::Sentence(_) => Kind::Sentences,
        }
    }

    /// The name shown in the notebook: `〜てしまう`, `Polite past`,
    /// `三本 (さんぼん)`, `開く・開ける`, `に`.
    pub fn title(&self) -> String {
        match self {
            Topic::Grammar(p) => p.title.to_owned(),
            Topic::Form(f) => f.label().to_owned(),
            Topic::Number(k) => crate::numbers::key_label(k).unwrap_or_else(|| k.clone()),
            Topic::Pair(p) => format!("{}・{}", p.intransitive.written, p.transitive.written),
            Topic::Particle(p) => p.kana.to_owned(),
            Topic::Sentence(l) => l.japanese.clone(),
        }
    }

    /// A few words on it: what the point means, what the particle does.
    pub fn note(&self) -> String {
        match self {
            Topic::Grammar(p) => p.meaning.to_owned(),
            Topic::Form(_) => "Typed for one of your words".to_owned(),
            Topic::Number(_) => "How it's read".to_owned(),
            Topic::Pair(p) => format!("{} / {}", p.intransitive.meaning, p.transitive.meaning),
            Topic::Particle(p) => p.uses.to_owned(),
            Topic::Sentence(l) => l.english.clone(),
        }
    }
}

/// Something you got wrong lately.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mistake {
    pub topic: Topic,
    /// When it was last missed (ms).
    pub at: i64,
    /// How many times it was missed in the window.
    pub misses: usize,
}

/// Mistakes as of `now_ms`, the latest first. `history` is oldest first.
pub fn mistakes(history: &[ReviewEvent], now_ms: i64) -> Vec<Mistake> {
    let since = now_ms - WINDOW_DAYS * DAY_MS;
    // By answer id: the last answer, and the misses in the window.
    let mut by_id: BTreeMap<&str, (&ReviewEvent, usize)> = BTreeMap::new();
    for e in history.iter().filter(|e| e.at >= since) {
        let slot = by_id.entry(e.id.as_str()).or_insert((e, 0));
        slot.0 = e;
        slot.1 += usize::from(!e.correct);
    }
    let mut list: Vec<Mistake> = by_id
        .into_values()
        .filter(|(last, _)| !last.correct)
        .filter_map(|(last, misses)| Some(Mistake { topic: Topic::of(last)?, at: last.at, misses }))
        .collect();
    list.sort_by_key(|m| std::cmp::Reverse(m.at));
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history;
    use crate::quiz::QuizMode;

    fn answer(at: i64, id: String, correct: bool) -> ReviewEvent {
        ReviewEvent { at, id, correct, mode: QuizMode::Choice }
    }

    #[test]
    fn lists_what_was_missed_last() {
        let now = 100 * DAY_MS;
        let point = crate::grammar::point("te-form").unwrap();
        let pair = &crate::verb_pairs::PAIRS[0];
        let ni = crate::particles::particle_by_key("ni").unwrap();
        let line = crate::building::line_by_id("p-wa-1").unwrap();
        let g = history::grammar_event_id(point.id);
        let history = vec![
            answer(now - 40 * DAY_MS, history::form_event_id(Form::Te), false), // too long ago
            answer(now - 5, g.clone(), false),
            answer(now - 4, g.clone(), false),
            answer(now - 3, history::pair_event_id(pair), false),
            answer(now - 2, history::pair_event_id(pair), true), // right since
            answer(now - 1, history::particle_event_id(ni), false),
            answer(now - 6, "word-id".into(), false),             // a word: not here
            answer(now - 7, history::form_event_id(Form::Past), false),
            answer(now - 8, "number:nope".into(), false),         // unknown: left out
            answer(now - 9, history::build_event_id(line), false),
            answer(now - 10, "build:nope".into(), false),        // unknown: left out
        ];
        let got = mistakes(&history, now);
        let titles: Vec<_> = got.iter().map(|m| (m.topic.title(), m.misses)).collect();
        assert_eq!(
            titles,
            [("に".to_owned(), 1), (point.title.to_owned(), 2), ("Past".to_owned(), 1), (line.japanese.clone(), 1)]
        );
        assert_eq!(got[3].topic.kind(), Kind::Sentences);
        assert_eq!(got[3].topic.note(), line.english);
        assert_eq!(got[0].topic.kind(), Kind::Particles);
        assert_eq!(got[2].topic, Topic::Form(Form::Past));
    }

    #[test]
    fn asks_about_each_topic_again() {
        let scores = Default::default();
        for p in crate::grammar::POINTS {
            for pick in [0, 1, 5] {
                let q = crate::grammar_quiz::about(p, |n| pick % n).unwrap();
                assert_eq!(q.point.id, p.id);
            }
        }
        assert_eq!(crate::numbers::about("hon:3", &scores, |_| 0).map(|i| i.key()), Some("hon:3".to_owned()));
        let plain = crate::numbers::set_ids().find(|s| crate::numbers::about(s, &scores, |_| 0).is_some_and(|i| i.is_plain()));
        assert!(plain.is_some(), "a plain set gives a number from it");
        assert_eq!(crate::numbers::about("nope", &scores, |_| 0), None);

        let mut r = crate::rounds::Round::of(vec!["a", "b"]);
        assert_eq!(r.planned(), Some(&"a"));
        r.answer("a", false);
        r.answer("b", true);
        assert!(r.is_over(None), "two questions, however long rounds are");
        assert_eq!(r.missed, ["a"]);
    }
}
