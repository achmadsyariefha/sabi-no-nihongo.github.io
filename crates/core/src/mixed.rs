//! Mixed practice (Phase 41): one round that draws from several quizzes,
//! so you needn't pick one. Each question comes from grammar, word forms,
//! numbers, verb pairs, particles or sentence building (Phase 47); a kind
//! with weak items comes up twice
//! as often, and the same kind never twice running. Inside a kind, its own
//! quiz picks the question as usual, weaker items more often.

use crate::{grammar_quiz, history, particles, verb_pairs};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Grammar,
    Forms,
    Numbers,
    Pairs,
    Particles,
    Sentences,
}

impl Kind {
    pub const ALL: [Kind; 6] = [Kind::Grammar, Kind::Forms, Kind::Numbers, Kind::Pairs, Kind::Particles, Kind::Sentences];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Grammar => "Grammar",
            Kind::Forms => "Word form",
            Kind::Numbers => "Numbers",
            Kind::Pairs => "Verb pair",
            Kind::Particles => "Particle",
            Kind::Sentences => "Build the sentence",
        }
    }
}

/// The kind of the next question. `kinds` are the ones that can be asked,
/// each with whether it has weak items; `last` is the kind just asked.
pub fn next_kind(kinds: &[(Kind, bool)], last: Option<Kind>, mut rand_below: impl FnMut(usize) -> usize) -> Option<Kind> {
    let mut pool: Vec<(Kind, bool)> = kinds.iter().copied().filter(|(k, _)| Some(*k) != last).collect();
    if pool.is_empty() {
        pool = kinds.to_vec();
    }
    let weights: Vec<usize> = pool.iter().map(|&(_, weak)| if weak { 2 } else { 1 }).collect();
    let i = crate::score::pick_weighted(&weights, rand_below(weights.iter().sum()))?;
    Some(pool[i].0)
}

/// A question with a gap and choices, from grammar, verb pairs or particles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub kind: Kind,
    pub before: &'static str,
    pub after: &'static str,
    pub english: &'static str,
    /// Each choice and its kana, empty when it is kana already.
    pub options: Vec<(String, String)>,
    pub answer: usize,
    /// The whole sentence and its reading, for furigana and to listen to.
    pub text: String,
    pub reading: &'static str,
    /// Why the answer fits, shown after answering.
    pub notes: Vec<String>,
    /// What the answer is kept as in the review history.
    pub event_id: String,
}

impl Choice {
    pub fn grammar(q: grammar_quiz::Question) -> Option<Choice> {
        let ex = q.point.examples.get(q.example)?;
        Some(Choice {
            kind: Kind::Grammar,
            before: q.before,
            after: q.after,
            english: ex.english,
            options: q.options.iter().map(|o| ((*o).to_owned(), String::new())).collect(),
            answer: q.answer,
            text: ex.japanese.to_owned(),
            reading: ex.reading,
            notes: vec![format!("{}: {}", q.point.title, q.point.meaning)],
            event_id: history::grammar_event_id(q.point.id),
        })
    }

    pub fn pair(q: verb_pairs::Question) -> Choice {
        let ex = q.example();
        let line = |v: &verb_pairs::Verb| format!("{} {}: {}", v.particle(q.pair), v.written, v.meaning);
        Choice {
            kind: Kind::Pairs,
            before: q.before,
            after: q.after,
            english: ex.english,
            options: q.options.iter().map(|(w, k)| (w.clone(), if k == w { String::new() } else { k.clone() })).collect(),
            answer: q.answer,
            text: ex.text(),
            reading: ex.reading,
            notes: vec![line(&q.pair.intransitive), line(&q.pair.transitive)],
            event_id: history::pair_event_id(q.pair),
        }
    }

    pub fn particle(q: particles::Question) -> Choice {
        let p = q.particle();
        Choice {
            kind: Kind::Particles,
            before: q.before,
            after: q.after,
            english: q.sentence.english,
            options: q.options.iter().map(|o| ((*o).to_owned(), String::new())).collect(),
            answer: q.answer,
            text: q.sentence.text(),
            reading: q.sentence.reading,
            notes: vec![q.sentence.why.to_owned(), format!("{}: {}", p.kana, p.uses)],
            event_id: history::particle_event_id(p),
        }
    }

    pub fn right(&self) -> &str {
        &self.options[self.answer].0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_take_turns() {
        let all: Vec<(Kind, bool)> = Kind::ALL.iter().map(|&k| (k, false)).collect();
        assert_eq!(next_kind(&all, None, |_| 0), Some(Kind::Grammar));
        assert_eq!(next_kind(&all, Some(Kind::Grammar), |_| 0), Some(Kind::Forms), "not the same kind twice");
        assert_eq!(next_kind(&[(Kind::Numbers, false)], Some(Kind::Numbers), |_| 0), Some(Kind::Numbers), "unless it's the only one");
        assert_eq!(next_kind(&[], None, |_| 0), None);

        // A weak kind weighs 2 against 1.
        let some = [(Kind::Pairs, true), (Kind::Particles, false)];
        let mut total = 0;
        assert_eq!(next_kind(&some, None, |n| { total = n; 1 }), Some(Kind::Pairs));
        assert_eq!(total, 3);
        assert_eq!(next_kind(&some, None, |_| 2), Some(Kind::Particles));
    }

    #[test]
    fn choices_from_each_quiz() {
        let scores = Default::default();
        let g = grammar_quiz::question(&scores, None, None, |_| 0).unwrap();
        let c = Choice::grammar(g.clone()).unwrap();
        assert_eq!((c.kind, c.right()), (Kind::Grammar, g.options[g.answer]));
        assert!(c.text.contains(c.right()));
        assert_eq!(c.event_id, history::grammar_event_id(g.point.id));

        let p = verb_pairs::question(&Default::default(), None, |_| 0).unwrap();
        let c = Choice::pair(p.clone());
        assert_eq!(c.right(), p.options[p.answer].0);
        assert_eq!(c.notes.len(), 2);
        assert!(c.text.contains(c.right()));

        let q = particles::question(&Default::default(), &[], |_| 0).unwrap();
        let c = Choice::particle(q.clone());
        assert_eq!(c.options.len(), 4);
        assert_eq!(c.right(), q.options[q.answer]);
        assert!(c.notes[0].contains(c.right()));
        assert_eq!(c.event_id, history::particle_event_id(q.particle()));
    }
}
