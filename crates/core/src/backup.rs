//! Full JSON backups (Phase 13): words plus the SM-2 schedule, review
//! answers, custom tags and the cards-reviewed log.
//!
//! The file is an object, `{"format": "sabi-no-nihongo-backup", "version": 2,
//! "entries": [...], "srs": {...}, "history": [...], "customTags": [...],
//! "reviewLog": {...}, "kanjiSrs": {...}}` (the kanji schedule came in
//! Phase 20; files without it still import). Older backups (a plain list of words) still import;
//! see [`crate::import::parse`]. Restoring only adds: nothing local is
//! deleted, and where both sides have something the newer one is kept.

use std::collections::BTreeSet;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::activity::DayCounts;
use crate::history::{self, ReviewEvent};
use crate::model::DailyEntry;
use crate::srs::Schedule;
use crate::tags;

pub const FORMAT: &str = "sabi-no-nihongo-backup";
pub const VERSION: u32 = 2;

/// Everything a full backup holds besides the words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extras {
    pub srs: Schedule,
    pub history: Vec<ReviewEvent>,
    pub custom_tags: Vec<String>,
    pub review_log: DayCounts,
    /// Kanji schedules, by kanji (Phase 20).
    pub kanji_srs: Schedule,
    /// Word form cards (Phase 42), by [`form_cards::key`](crate::form_cards::key).
    pub form_srs: Schedule,
}

impl Extras {
    pub fn is_empty(&self) -> bool {
        self.srs.is_empty()
            && self.history.is_empty()
            && self.custom_tags.is_empty()
            && self.review_log.is_empty()
            && self.kanji_srs.is_empty()
            && self.form_srs.is_empty()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct File<'a> {
    format: &'a str,
    version: u32,
    exported_at: i64,
    entries: &'a [DailyEntry],
    srs: &'a Schedule,
    history: &'a [ReviewEvent],
    custom_tags: &'a [String],
    review_log: &'a DayCounts,
    kanji_srs: &'a Schedule,
    form_srs: &'a Schedule,
}

/// Pretty JSON for a full backup. Only schedule cards of the given words are
/// written.
pub fn to_json(entries: &[DailyEntry], extras: &Extras, exported_at: i64) -> String {
    let ids: BTreeSet<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    let srs: Schedule = extras.srs.iter().filter(|(id, _)| ids.contains(id.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
    let mut form_srs = extras.form_srs.clone();
    crate::form_cards::prune(&mut form_srs, entries);
    let file = File {
        format: FORMAT,
        version: VERSION,
        exported_at,
        entries,
        srs: &srs,
        history: &extras.history,
        custom_tags: &extras.custom_tags,
        review_log: &extras.review_log,
        kanji_srs: &extras.kanji_srs,
        form_srs: &form_srs,
    };
    serde_json::to_string_pretty(&file).expect("backups always serialize")
}

/// Reads the extras of a backup object. Lenient: a part that doesn't parse
/// is left out, and so is a single bad card or answer.
pub fn extras_from(map: &Map<String, Value>) -> Extras {
    fn each<T: DeserializeOwned>(v: Option<&Value>) -> Vec<T> {
        v.and_then(Value::as_array).map(|items| items.iter().filter_map(|i| T::deserialize(i).ok()).collect()).unwrap_or_default()
    }
    let schedule = |key: &str| -> Schedule {
        map.get(key)
            .and_then(Value::as_object)
            .map(|cards| {
                cards.iter().filter_map(|(id, card)| Some((id.clone(), serde_json::from_value(card.clone()).ok()?))).collect()
            })
            .unwrap_or_default()
    };
    let srs = schedule("srs");
    let mut kanji_srs = schedule("kanjiSrs");
    kanji_srs.retain(|k, _| k.chars().count() == 1 && k.chars().all(crate::kanji::is_kanji));
    let mut form_srs = schedule("formSrs");
    form_srs.retain(|k, _| crate::form_cards::parse_key(k).is_some());
    let mut history: Vec<ReviewEvent> = each(map.get("history"));
    history.retain(|e| !e.id.is_empty());
    history.sort_by_key(|e| e.at);
    let raw_tags: Vec<String> = each(map.get("customTags"));
    let review_log = map
        .get("reviewLog")
        .and_then(Value::as_object)
        .map(|days| {
            days.iter()
                .filter_map(|(day, n)| Some((day.parse().ok()?, u32::try_from(n.as_u64()?).ok()?)))
                .filter(|(_, n)| *n > 0)
                .collect()
        })
        .unwrap_or_default();
    Extras { srs, history, custom_tags: tags::normalize_all(&raw_tags), review_log, kanji_srs, form_srs }
}

/// What restoring the extras changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Restored {
    /// Schedule cards taken from the backup (newer than the local one, or new).
    pub cards: usize,
    /// Answers that weren't here yet.
    pub answers: usize,
    /// The earliest of those answers, so sync can send them.
    pub earliest_answer: Option<i64>,
    /// Kanji schedules taken from the backup.
    pub kanji: usize,
    /// Word form cards taken from the backup.
    pub forms: usize,
}

/// Takes the backup's card for each word form unless the local one was
/// reviewed later. Only cards of words in `entries` are taken.
pub fn merge_form_srs(local: &mut Schedule, incoming: &Schedule, entries: &[DailyEntry]) -> usize {
    let mut cards = incoming.clone();
    crate::form_cards::prune(&mut cards, entries);
    merge_kanji_srs(local, &cards)
}

/// Takes the backup's kanji schedule for each kanji unless the local one was
/// reviewed later. Kanji no longer in your words are kept too, so they come
/// back with their history if the word is added again.
pub fn merge_kanji_srs(local: &mut Schedule, incoming: &Schedule) -> usize {
    let reviewed = |c: &crate::srs::SrsCard| c.last_reviewed_at.unwrap_or(0);
    let mut taken = 0;
    for (k, card) in incoming {
        if local.get(k).is_some_and(|c| reviewed(c) >= reviewed(card)) {
            continue;
        }
        local.insert(k.clone(), card.clone());
        taken += 1;
    }
    taken
}

/// Takes the backup's card for each word in `entries` unless the local card
/// was reviewed later.
pub fn merge_srs(local: &mut Schedule, incoming: &Schedule, entries: &[DailyEntry]) -> usize {
    let ids: BTreeSet<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    let reviewed = |c: &crate::srs::SrsCard| c.last_reviewed_at.unwrap_or(0);
    let mut taken = 0;
    for (id, card) in incoming {
        if !ids.contains(id.as_str()) || local.get(id).is_some_and(|c| reviewed(c) >= reviewed(card)) {
            continue;
        }
        local.insert(id.clone(), card.clone());
        taken += 1;
    }
    taken
}

/// Adds answers not already here (same time and word), oldest first, keeping
/// the newest [`history::MAX_EVENTS`]. Returns how many of the added answers
/// were kept and the earliest of them.
pub fn merge_history(local: &mut Vec<ReviewEvent>, incoming: &[ReviewEvent]) -> (usize, Option<i64>) {
    let mut known: BTreeSet<(i64, String)> = local.iter().map(|e| (e.at, e.id.clone())).collect();
    let new: BTreeSet<(i64, String)> =
        incoming.iter().filter(|e| known.insert((e.at, e.id.clone()))).map(|e| (e.at, e.id.clone())).collect();
    if new.is_empty() {
        return (0, None);
    }
    local.extend(incoming.iter().filter(|e| new.contains(&(e.at, e.id.clone()))).cloned());
    local.sort_by_key(|e| e.at);
    if local.len() > history::MAX_EVENTS {
        let extra = local.len() - history::MAX_EVENTS;
        local.drain(..extra);
    }
    let kept: Vec<i64> = local.iter().filter(|e| new.contains(&(e.at, e.id.clone()))).map(|e| e.at).collect();
    (kept.len(), kept.first().copied())
}

/// Keeps the higher count for each day.
pub fn merge_review_log(local: &mut DayCounts, incoming: &DayCounts) {
    for (day, &n) in incoming {
        let here = local.entry(*day).or_insert(0);
        *here = (*here).max(n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EntryDraft;
    use crate::quiz::QuizMode;
    use crate::srs::{Rating, SrsCard};

    fn entry(id: &str) -> DailyEntry {
        let draft = EntryDraft { japanese: id.into(), translation: "t".into(), ..Default::default() };
        draft.build(None, || id.into(), "2026-12-01".parse().unwrap(), 1).unwrap()
    }

    fn answer(at: i64, id: &str) -> ReviewEvent {
        ReviewEvent { at, id: id.into(), correct: at % 2 == 0, mode: QuizMode::Choice }
    }

    fn card(reviewed: i64) -> SrsCard {
        SrsCard::default().review(Rating::Pass, reviewed)
    }

    fn extras() -> Extras {
        Extras {
            srs: [("猫".to_owned(), card(100)), ("gone".to_owned(), card(100))].into(),
            history: vec![answer(10, "猫"), answer(20, "犬")],
            custom_tags: vec!["JLPT".into()],
            review_log: [("2026-12-01".parse().unwrap(), 3)].into(),
            kanji_srs: [("猫".to_owned(), card(100))].into(),
            form_srs: [("犬/te".to_owned(), card(100)), ("gone/te".to_owned(), card(100))].into(),
        }
    }

    #[test]
    fn round_trips_through_import() {
        let entries = vec![entry("猫"), entry("犬")];
        let text = to_json(&entries, &extras(), 5);
        let got = crate::import::parse(&text, 0).unwrap();
        assert_eq!(got.entries.len(), 2);
        let mut want = extras();
        want.srs.remove("gone"); // cards of words not in the backup aren't written
        want.form_srs.remove("gone/te");
        assert_eq!(got.extras, want);
        assert!(text.contains("\"format\": \"sabi-no-nihongo-backup\""));
    }

    #[test]
    fn bad_parts_are_skipped() {
        let text = r##"{"format":"sabi-no-nihongo-backup","version":2,
            "entries":[{"id":"a","date":"2026-12-01","japanese":"猫"}],
            "srs":{"a":{"interval":1,"dueAt":5},"b":"nonsense"},
            "history":[{"at":1,"id":"a","correct":true},{"oops":1},{"at":2,"id":"","correct":true}],
            "customTags":["#Food", 3],
            "reviewLog":{"2026-12-01":2,"not a day":5,"2026-12-02":-1},
            "kanjiSrs":{"猫":{"interval":1,"dueAt":5},"ab":{"interval":1},"x":{"interval":1}},
            "formSrs":{"a/te":{"interval":1},"a/nope":{"interval":1},"te":{"interval":1}}}"##;
        let got = crate::import::parse(text, 0).unwrap();
        assert_eq!(got.entries.len(), 1);
        assert_eq!(got.extras.srs.len(), 1);
        assert_eq!(got.extras.history.len(), 1);
        assert_eq!(got.extras.custom_tags, vec!["Food"]);
        assert_eq!(got.extras.review_log.len(), 1);
        assert_eq!(got.extras.kanji_srs.keys().collect::<Vec<_>>(), ["猫"], "only single kanji");
        assert_eq!(got.extras.form_srs.keys().collect::<Vec<_>>(), ["a/te"], "only keys that read");
    }

    #[test]
    fn newer_kanji_card_wins() {
        let mut local: Schedule = [("猫".to_owned(), card(500)), ("犬".to_owned(), card(50))].into();
        let incoming: Schedule = [("猫".to_owned(), card(100)), ("犬".to_owned(), card(100)), ("食".to_owned(), card(1))].into();
        assert_eq!(merge_kanji_srs(&mut local, &incoming), 2, "犬 (newer) and 食 (new); not 猫 (older)");
        assert_eq!(local["猫"].last_reviewed_at, Some(500));
        assert_eq!(local["犬"].last_reviewed_at, Some(100));
    }

    #[test]
    fn newer_card_wins() {
        let entries = vec![entry("a"), entry("b"), entry("c")];
        let mut local: Schedule = [("a".to_owned(), card(50)), ("b".to_owned(), card(500))].into();
        let incoming: Schedule =
            [("a".to_owned(), card(100)), ("b".to_owned(), card(100)), ("c".to_owned(), card(1)), ("x".to_owned(), card(1))].into();
        assert_eq!(merge_srs(&mut local, &incoming, &entries), 2, "a (newer) and c (new); not b (older) or x (no word)");
        assert_eq!(local["a"].last_reviewed_at, Some(100));
        assert_eq!(local["b"].last_reviewed_at, Some(500));
        assert!(local.contains_key("c") && !local.contains_key("x"));
    }

    #[test]
    fn answers_are_added_once() {
        let mut local = vec![answer(10, "猫"), answer(30, "猫")];
        assert_eq!(merge_history(&mut local, &[answer(10, "猫"), answer(20, "犬"), answer(5, "猫")]), (2, Some(5)));
        assert_eq!(local.iter().map(|e| e.at).collect::<Vec<_>>(), vec![5, 10, 20, 30]);
        assert_eq!(merge_history(&mut local, &[answer(20, "犬")]), (0, None));
    }

    #[test]
    fn answers_past_the_cap_are_not_counted() {
        let mut local: Vec<ReviewEvent> = (1..=history::MAX_EVENTS as i64).map(|i| answer(1_000 + i, "a")).collect();
        // Older than everything here: added, then dropped by the cap.
        assert_eq!(merge_history(&mut local, &[answer(1, "b")]), (0, None));
        assert_eq!(local.len(), history::MAX_EVENTS);
    }

    #[test]
    fn review_log_keeps_the_higher_count() {
        let d = |s: &str| s.parse().unwrap();
        let mut local: DayCounts = [(d("2026-12-01"), 5), (d("2026-12-02"), 1)].into();
        merge_review_log(&mut local, &[(d("2026-12-01"), 2), (d("2026-12-02"), 4), (d("2026-12-03"), 1)].into());
        assert_eq!(local, [(d("2026-12-01"), 5), (d("2026-12-02"), 4), (d("2026-12-03"), 1)].into());
    }
}
