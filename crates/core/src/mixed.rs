//! Mixed practice (Phase 41): one round that draws from several quizzes,
//! so you needn't pick one. Each question comes from grammar, word forms,
//! numbers, verb pairs, particles, sentence building (Phase 47), counters,
//! similar kanji (Phase 53), keigo (Phase 55) or giving (Phase 56); a kind with weak items comes up twice as often, and the same kind never twice running. Inside a kind, its own
//! quiz picks the question as usual, weaker items more often.

use crate::{counting, giving, grammar_quiz, history, keigo, numbers, particles, similar_kanji, verb_pairs};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Grammar,
    Forms,
    Numbers,
    Pairs,
    Particles,
    Sentences,
    Counters,
    SimilarKanji,
    Keigo,
    Giving,
}

impl Kind {
    pub const ALL: [Kind; 10] = [
        Kind::Grammar,
        Kind::Forms,
        Kind::Numbers,
        Kind::Pairs,
        Kind::Particles,
        Kind::Sentences,
        Kind::Counters,
        Kind::SimilarKanji,
        Kind::Keigo,
        Kind::Giving,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Grammar => "Grammar",
            Kind::Forms => "Word form",
            Kind::Numbers => "Numbers",
            Kind::Pairs => "Verb pair",
            Kind::Particles => "Particle",
            Kind::Sentences => "Build the sentence",
            Kind::Counters => "Counter",
            Kind::SimilarKanji => "Similar kanji",
            Kind::Keigo => "Keigo",
            Kind::Giving => "Giving and receiving",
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

/// A question with a gap and choices, from grammar, verb pairs, particles,
/// counters, similar kanji, keigo or giving.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub kind: Kind,
    pub before: String,
    pub after: String,
    /// How the gapped text is read, shown with the question. Empty except for
    /// similar kanji, where it is needed to tell the word.
    pub hint: String,
    pub english: String,
    /// Each choice and its kana, empty when it is kana already.
    pub options: Vec<(String, String)>,
    pub answer: usize,
    /// The whole sentence and its reading, for furigana and to listen to.
    pub text: String,
    pub reading: String,
    /// What to say aloud.
    pub said: String,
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
            before: q.before.to_owned(),
            after: q.after.to_owned(),
            hint: String::new(),
            english: ex.english.to_owned(),
            options: q.options.iter().map(|o| ((*o).to_owned(), String::new())).collect(),
            answer: q.answer,
            text: ex.japanese.to_owned(),
            reading: ex.reading.to_owned(),
            said: ex.japanese.to_owned(),
            notes: vec![format!("{}: {}", q.point.title, q.point.meaning)],
            event_id: history::grammar_event_id(q.point.id),
        })
    }

    pub fn pair(q: verb_pairs::Question) -> Choice {
        let ex = q.example();
        let line = |v: &verb_pairs::Verb| format!("{} {}: {}", v.particle(q.pair), v.written, v.meaning);
        Choice {
            kind: Kind::Pairs,
            before: q.before.to_owned(),
            after: q.after.to_owned(),
            hint: String::new(),
            english: ex.english.to_owned(),
            options: q.options.iter().map(|(w, k)| (w.clone(), if k == w { String::new() } else { k.clone() })).collect(),
            answer: q.answer,
            text: ex.text(),
            reading: ex.reading.to_owned(),
            said: ex.text(),
            notes: vec![line(&q.pair.intransitive), line(&q.pair.transitive)],
            event_id: history::pair_event_id(q.pair),
        }
    }

    pub fn particle(q: particles::Question) -> Choice {
        let p = q.particle();
        Choice {
            kind: Kind::Particles,
            before: q.before.to_owned(),
            after: q.after.to_owned(),
            hint: String::new(),
            english: q.sentence.english.to_owned(),
            options: q.options.iter().map(|o| ((*o).to_owned(), String::new())).collect(),
            answer: q.answer,
            text: q.sentence.text(),
            reading: q.sentence.reading.to_owned(),
            said: q.sentence.text(),
            notes: vec![q.sentence.why.to_owned(), format!("{}: {}", p.kana, p.uses)],
            event_id: history::particle_event_id(p),
        }
    }

    pub fn counter(q: counting::Question) -> Choice {
        let about = numbers::counter(q.thing.counter).map(|c| format!("〜{} is for {}.", c.written, c.about));
        Choice {
            kind: Kind::Counters,
            before: format!("{}が", q.thing.written),
            after: String::new(),
            hint: String::new(),
            english: q.english(),
            options: q.options.iter().map(|o| (o.written(), o.readings().swap_remove(0))).collect(),
            answer: q.answer,
            text: q.text(),
            reading: q.reading(),
            said: format!("{}が{}", q.thing.written, q.right().spoken()),
            notes: about.into_iter().collect(),
            event_id: q.event_id(),
        }
    }

    pub fn similar(q: similar_kanji::Question) -> Choice {
        // A word can have it twice (日曜日), so nothing after may show it.
        let (before, after) = q.word.split_once(q.kanji).unwrap_or((&q.word, ""));
        let set = similar_kanji::set_of(q.kanji).unwrap_or_default();
        let line = |k: &char| {
            let f = set.iter().find(|f| f.kanji == *k)?;
            let word = if f.word == f.reading { f.word.to_owned() } else { format!("{} ({})", f.word, f.reading) };
            Some(format!("{k}: {word}, {}", f.english))
        };
        Choice {
            kind: Kind::SimilarKanji,
            before: before.to_owned(),
            after: after.replace(q.kanji, "＿"),
            hint: q.reading.clone(),
            english: q.english.clone(),
            options: q.options.iter().map(|k| (k.to_string(), String::new())).collect(),
            answer: q.answer,
            said: if q.reading.is_empty() { q.word.clone() } else { q.reading.clone() },
            notes: q.options.iter().filter_map(line).collect(),
            event_id: q.event_id(),
            text: q.word,
            reading: q.reading,
        }
    }

    pub fn keigo(q: keigo::Question) -> Choice {
        let (before, after) = q.line.parts();
        let (text, reading) = q.line.full();
        let verb = |side: keigo::Side| {
            let v = q.word.verb(side);
            format!("{} is the {} verb for {}: {}.", v.written, side.label().to_lowercase(), q.word.plain.0, q.word.meaning)
        };
        Choice {
            kind: Kind::Keigo,
            before: before.to_owned(),
            after: after.to_owned(),
            hint: String::new(),
            english: q.line.english.to_owned(),
            options: q.options.into_iter().map(|(w, k)| if w == k { (w, String::new()) } else { (w, k) }).collect(),
            answer: q.answer,
            said: text.clone(),
            text,
            reading,
            notes: vec![q.line.side.why().to_owned(), verb(keigo::Side::Respectful), verb(keigo::Side::Humble)],
            event_id: keigo::event_id(q.word),
        }
    }

    pub fn giving(q: giving::Question) -> Choice {
        let (before, after) = q.line.parts();
        let (text, reading) = q.line.full();
        Choice {
            kind: Kind::Giving,
            before: before.to_owned(),
            after: after.to_owned(),
            hint: String::new(),
            english: q.line.english.to_owned(),
            options: q.options.into_iter().map(|o| (o, String::new())).collect(),
            answer: q.answer,
            said: text.clone(),
            text,
            reading,
            notes: vec![q.line.who(), q.verb.rule.to_owned()],
            event_id: giving::event_id(q.verb),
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

        let q = counting::about("hon", |_| 0).unwrap();
        let c = Choice::counter(q);
        assert_eq!((c.before.as_str(), c.right(), c.english.as_str()), ("鉛筆が", "二本", "2 pencils"));
        assert_eq!((c.text.as_str(), c.reading.as_str()), ("鉛筆が二本", "えんぴつがにほん"));
        assert_eq!((c.options[c.answer].1.as_str(), c.notes.len()), ("にほん", 1));
        assert_eq!(c.event_id, "number:pick:hon");

        let c = Choice::giving(giving::about(&giving::VERBS[1], |_| 0).unwrap());
        assert_eq!((c.right(), c.text.as_str()), ("くれました", "友達が私に本をくれました。"));
        assert_eq!((c.notes[0].as_str(), c.event_id.as_str()), ("From your friend to you.", "giving:kureru"));

        let c = Choice::keigo(keigo::about(&keigo::WORDS[0], |_| 0).unwrap());
        assert_eq!((c.right(), c.text.as_str()), ("召し上がります", "社長は毎朝、和食を召し上がります。"));
        assert_eq!((c.before.as_str(), c.after.as_str(), c.event_id.as_str()), ("社長は毎朝、和食を", "。", "keigo:taberu"));

        let c = Choice::similar(similar_kanji::about('待', &[], |_| 0).unwrap());
        assert_eq!((c.before.as_str(), c.after.as_str(), c.hint.as_str(), c.right()), ("", "つ", "まつ", "待"));
        assert_eq!((c.notes.len(), c.event_id.as_str()), (4, "kanji:similar:待"));
        assert!(c.notes.contains(&"待: 待つ (まつ), to wait".to_owned()));
        let twice = similar_kanji::Question { word: "日曜日".into(), ..similar_kanji::about('日', &[], |_| 0).unwrap() };
        assert_eq!(Choice::similar(twice).after, "曜＿", "the second one is hidden too");
    }
}
