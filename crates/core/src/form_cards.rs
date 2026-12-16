//! Word form review cards (Phase 42). A form you miss in a quiz (食べる,
//! polite past) becomes an SM-2 card that comes back on the Review page,
//! further apart each time you get it right, until it is known: right
//! again after [`KNOWN_DAYS`] days or more. Missing it in a quiz later
//! starts it over.
//!
//! Cards are kept by `"<word id>/<form id>"` in their own [`Schedule`],
//! synced and backed up like the kanji schedule.

use std::collections::BTreeSet;

use crate::conjugate::{Form, YourWord};
use crate::model::DailyEntry;
use crate::srs::{Rating, Schedule, SrsCard};

/// A card whose interval reaches this many days is known and not asked again.
pub const KNOWN_DAYS: u32 = 21;

/// Longest key the server keeps.
pub const MAX_KEY: usize = 160;

pub fn key(word_id: &str, form: Form) -> String {
    format!("{word_id}/{}", form.id())
}

/// The word id and form of a key.
pub fn parse_key(key: &str) -> Option<(&str, Form)> {
    let (id, form) = key.rsplit_once('/')?;
    if id.is_empty() || key.len() > MAX_KEY {
        return None;
    }
    Some((id, Form::from_id(form)?))
}

pub fn is_known(card: &SrsCard) -> bool {
    card.interval >= KNOWN_DAYS
}

/// After a form was missed in a quiz: a new card, or a card started over,
/// due in a few minutes. A card already starting over is left as it is, so
/// missing it twice in one quiz doesn't count twice.
pub fn missed(schedule: &mut Schedule, word_id: &str, form: Form, now_ms: i64) {
    let k = key(word_id, form);
    if schedule.get(&k).is_some_and(|c| c.repetitions == 0 && c.last_reviewed_at.is_some()) {
        return;
    }
    let card = schedule.get(&k).cloned().unwrap_or_default().review(Rating::Fail, now_ms);
    schedule.insert(k, card);
}

/// A card to review now: which of `words`, and the form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Due {
    pub key: String,
    pub place: usize,
    pub form: Form,
}

/// Cards due by `now_ms` that are still learning, of words in `words`,
/// the longest due first.
pub fn due(words: &[YourWord], schedule: &Schedule, now_ms: i64) -> Vec<Due> {
    let mut due: Vec<(i64, Due)> = schedule
        .iter()
        .filter(|(_, c)| !is_known(c) && c.due_at <= now_ms)
        .filter_map(|(k, c)| {
            let (id, form) = parse_key(k)?;
            let place = words.iter().position(|w| w.id == id)?;
            words[place].word.form(form)?;
            Some((c.due_at, Due { key: k.clone(), place, form }))
        })
        .collect();
    due.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.key.cmp(&b.1.key)));
    due.into_iter().map(|(_, d)| d).collect()
}

/// How the form cards stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Due before the cutoff (usually the end of today).
    pub due: usize,
    /// Still learning, due later.
    pub learning: usize,
    pub known: usize,
}

/// Counts the cards of words in `entries` (ids alone: no dictionary needed).
pub fn progress(entries: &[DailyEntry], schedule: &Schedule, cutoff_ms: i64) -> Progress {
    let ids: BTreeSet<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    let mut p = Progress::default();
    for (k, c) in schedule {
        if !parse_key(k).is_some_and(|(id, _)| ids.contains(id)) {
            continue;
        }
        if is_known(c) {
            p.known += 1;
        } else if c.due_at < cutoff_ms {
            p.due += 1;
        } else {
            p.learning += 1;
        }
    }
    p
}

/// Drops cards of words that no longer exist, and keys that don't read.
pub fn prune(schedule: &mut Schedule, entries: &[DailyEntry]) {
    let ids: BTreeSet<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    schedule.retain(|k, _| parse_key(k).is_some_and(|(id, _)| ids.contains(id)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjugate::{Class, Inflector};

    fn word(id: &str) -> YourWord {
        YourWord { id: id.into(), meaning: "to eat".into(), word: Inflector::new("食べる", "たべる", Class::Ichidan).unwrap() }
    }

    #[test]
    fn keys_read_back() {
        let k = key("abc-1", Form::PolitePast);
        assert_eq!(k, "abc-1/polite-past");
        assert_eq!(parse_key(&k), Some(("abc-1", Form::PolitePast)));
        assert_eq!(parse_key("a/b/te"), Some(("a/b", Form::Te)), "the form is after the last slash");
        for bad in ["/te", "abc", "abc/nope", ""] {
            assert_eq!(parse_key(bad), None, "{bad}");
        }
    }

    #[test]
    fn missed_forms_come_back_until_known() {
        let mut s = Schedule::new();
        missed(&mut s, "w", Form::Past, 1_000);
        let k = key("w", Form::Past);
        assert_eq!(s[&k].due_at, 1_000 + crate::srs::RELEARN_MS);
        assert_eq!(s[&k].lapses, 1);

        missed(&mut s, "w", Form::Past, 2_000);
        assert_eq!(s[&k].lapses, 1, "already starting over: not counted twice");

        let words = [word("w"), word("other")];
        assert!(due(&words, &s, 1_000).is_empty(), "not due yet");
        let now = 1_000 + crate::srs::RELEARN_MS;
        assert_eq!(due(&words, &s, now), [Due { key: k.clone(), place: 0, form: Form::Past }]);
        assert!(due(&words[1..], &s, now).is_empty(), "only cards of your words");

        // Right three times: 1 day, 6, then 14 (6 × 2.3, the ease after the
        // miss): still learning.
        let mut t = now;
        for want in [1, 6, 14] {
            let c = s[&k].review(Rating::Pass, t);
            assert_eq!(c.interval, want);
            t = c.due_at;
            s.insert(k.clone(), c);
            assert!(!is_known(&s[&k]));
        }
        // Then 32 days: known, and not asked any more.
        let c = s[&k].review(Rating::Pass, t);
        s.insert(k.clone(), c);
        assert!(is_known(&s[&k]));
        assert!(due(&words, &s, i64::MAX).is_empty());

        // Missing it again starts it over.
        missed(&mut s, "w", Form::Past, t + 1);
        assert_eq!((s[&k].interval, s[&k].lapses), (0, 2));
        assert!(!is_known(&s[&k]));
    }

    #[test]
    fn progress_and_prune() {
        let e = |id: &str| {
            let draft = crate::model::EntryDraft { japanese: id.into(), translation: "t".into(), ..Default::default() };
            draft.build(None, || id.into(), "2026-01-01".parse().unwrap(), 0).unwrap()
        };
        let entries = [e("a"), e("b")];
        let mut s = Schedule::new();
        missed(&mut s, "a", Form::Te, 0);
        missed(&mut s, "b", Form::Te, 100 * crate::srs::DAY_MS);
        s.insert(key("a", Form::Past), SrsCard { interval: KNOWN_DAYS, ..Default::default() });
        s.insert(key("gone", Form::Te), SrsCard::default());
        s.insert("junk".into(), SrsCard::default());
        assert_eq!(progress(&entries, &s, crate::srs::DAY_MS), Progress { due: 1, learning: 1, known: 1 });
        prune(&mut s, &entries);
        assert_eq!(s.len(), 3);
    }
}
