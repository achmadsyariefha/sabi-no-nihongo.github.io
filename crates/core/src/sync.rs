//! Sync between the browser and the optional server.
//!
//! The browser remembers what the server last confirmed (`SyncState`). Each
//! sync sends everything that differs from that (new, edited and deleted
//! words, and SM-2 cards) and gets back everything that changed on the server
//! since the last sync, plus the server's copy of everything it was sent.
//! Both sides keep whichever version has the newer timestamp
//! (`updatedAt` for words, `lastReviewedAt` for cards).
//!
//! Review answers (`history`) are only ever added: each device sends the
//! answers the server hasn't confirmed yet and gets back the ones other
//! devices sent. An answer is known by its time and word, so one sent twice
//! is stored once.
//!
//! Kanji schedules (`kanjiSrs`, Phase 21) sync like word cards, keyed by the
//! kanji: whichever was reviewed later wins. They don't depend on a word, so
//! a kanji keeps its schedule when the words using it are deleted.
//!
//! Settings that follow you (`SharedSettings`, Phase 39) are one copy per
//! account: whichever was changed later wins, and on a tie the server's.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::history::{self, ReviewEvent};
use crate::model::{self, DailyEntry};
use crate::settings::{Settings, SharedSettings};
use crate::srs::{Schedule, SrsCard};

/// The shared settings as of `updated_at` (ms). Sent as JSON the server
/// keeps as it is, so settings a newer version adds pass through.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsCopy {
    pub updated_at: i64,
    pub settings: serde_json::Value,
}

/// A word deleted at `deleted_at` (ms).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Deletion {
    pub id: String,
    pub deleted_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncRequest {
    /// From the previous response; 0 on the first sync.
    pub cursor: i64,
    pub entries: Vec<DailyEntry>,
    pub deleted: Vec<Deletion>,
    pub srs: BTreeMap<String, SrsCard>,
    /// Review answers the server hasn't confirmed (see [`outgoing_history`]).
    pub history: Vec<ReviewEvent>,
    /// Kanji cards that differ from what the server has (see [`outgoing_kanji`]).
    pub kanji_srs: BTreeMap<String, SrsCard>,
    /// Word form cards (Phase 42) that differ from what the server has.
    pub form_srs: BTreeMap<String, SrsCard>,
    /// The shared settings, if changed since the server last had them.
    pub settings: Option<SettingsCopy>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncResponse {
    pub cursor: i64,
    pub entries: Vec<DailyEntry>,
    pub deleted: Vec<Deletion>,
    pub srs: BTreeMap<String, SrsCard>,
    /// Answers other devices sent since the cursor.
    pub history: Vec<ReviewEvent>,
    /// Kanji cards changed since the cursor, and the server's copy of each one sent.
    pub kanji_srs: BTreeMap<String, SrsCard>,
    /// Word form cards changed since the cursor, and the server's copy of each one sent.
    pub form_srs: BTreeMap<String, SrsCard>,
    /// The server's settings, if they changed since the cursor or some were sent.
    pub settings: Option<SettingsCopy>,
}

/// What the server is known to have, as of the last sync.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncState {
    pub cursor: i64,
    /// Word id → `updatedAt` the server has.
    pub entries: BTreeMap<String, i64>,
    /// Word id → `lastReviewedAt` (0 if never) the server has.
    pub srs: BTreeMap<String, i64>,
    /// Every answer up to this time (ms) is on the server.
    pub history_sent: i64,
    /// Kanji → `lastReviewedAt` (0 if never) the server has.
    pub kanji_srs: BTreeMap<String, i64>,
    /// Word form card → `lastReviewedAt` (0 if never) the server has.
    pub form_srs: BTreeMap<String, i64>,
    /// `updated_at` of the settings the server has; 0 for none.
    pub settings: i64,
}

fn reviewed_at(card: &SrsCard) -> i64 {
    card.last_reviewed_at.unwrap_or(0)
}

/// Everything that differs from what the server last confirmed.
pub fn outgoing(entries: &[DailyEntry], srs: &Schedule, state: &SyncState, now_ms: i64) -> SyncRequest {
    let local_ids: BTreeSet<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    SyncRequest {
        cursor: state.cursor,
        entries: entries.iter().filter(|e| state.entries.get(&e.id) != Some(&e.updated_at)).cloned().collect(),
        deleted: state
            .entries
            .keys()
            .filter(|id| !local_ids.contains(id.as_str()))
            .map(|id| Deletion { id: id.clone(), deleted_at: now_ms })
            .collect(),
        srs: srs
            .iter()
            .filter(|(id, card)| local_ids.contains(id.as_str()) && state.srs.get(*id) != Some(&reviewed_at(card)))
            .map(|(id, card)| (id.clone(), card.clone()))
            .collect(),
        // Filled in separately (outgoing_history, outgoing_kanji,
        // outgoing_forms, outgoing_settings).
        history: Vec::new(),
        kanji_srs: BTreeMap::new(),
        form_srs: BTreeMap::new(),
        settings: None,
    }
}

/// Merges a response into the local data and returns the new sync state.
///
/// Local changes made while the request was in flight are kept: a server
/// version only replaces a local one that is not newer, and anything left
/// different from the returned state is sent again next time.
pub fn apply(entries: &mut Vec<DailyEntry>, srs: &mut Schedule, state: &SyncState, res: SyncResponse) -> SyncState {
    let mut next = SyncState { cursor: res.cursor, ..state.clone() };

    for server in res.entries {
        next.entries.insert(server.id.clone(), server.updated_at);
        match entries.iter().position(|e| e.id == server.id) {
            Some(i) if entries[i].updated_at > server.updated_at => {} // edited meanwhile
            Some(i) => entries[i] = server,
            // Deleted here meanwhile (we had the server's version or newer): the
            // deletion goes out next time. Otherwise it's new to this device.
            None if state.entries.get(&server.id).is_some_and(|&t| t >= server.updated_at) => {}
            None => model::upsert(entries, server),
        }
    }
    for gone in res.deleted {
        next.entries.remove(&gone.id);
        next.srs.remove(&gone.id);
        let newer_here = entries.iter().any(|e| e.id == gone.id && e.updated_at > gone.deleted_at);
        if !newer_here {
            entries.retain(|e| e.id != gone.id);
            srs.remove(&gone.id);
        }
    }
    for (id, card) in res.srs {
        next.srs.insert(id.clone(), reviewed_at(&card));
        let local_newer = srs.get(&id).is_some_and(|c| reviewed_at(c) > reviewed_at(&card));
        if !local_newer && entries.iter().any(|e| e.id == id) {
            srs.insert(id, card);
        }
    }
    next
}

/// Cards that differ from what the server last confirmed (`sent`).
fn outgoing_cards(cards: &Schedule, sent: &BTreeMap<String, i64>) -> BTreeMap<String, SrsCard> {
    cards.iter().filter(|(k, card)| sent.get(*k) != Some(&reviewed_at(card))).map(|(k, card)| (k.clone(), card.clone())).collect()
}

/// Merges cards from the server into `cards` and records them in `sent`.
/// A local card reviewed later is kept, and goes out next time.
fn apply_cards(cards: &mut Schedule, sent: &mut BTreeMap<String, i64>, received: BTreeMap<String, SrsCard>) {
    for (k, card) in received {
        sent.insert(k.clone(), reviewed_at(&card));
        if !cards.get(&k).is_some_and(|c| reviewed_at(c) > reviewed_at(&card)) {
            cards.insert(k, card);
        }
    }
}

/// Kanji cards that differ from what the server last confirmed.
pub fn outgoing_kanji(kanji: &Schedule, state: &SyncState) -> BTreeMap<String, SrsCard> {
    outgoing_cards(kanji, &state.kanji_srs)
}

/// Merges kanji cards from the server into `kanji` and records them in
/// `next` (the state [`apply`] returned). A local card reviewed later is
/// kept, and goes out next time.
pub fn apply_kanji(kanji: &mut Schedule, next: &mut SyncState, received: BTreeMap<String, SrsCard>) {
    apply_cards(kanji, &mut next.kanji_srs, received);
}

/// Word form cards that differ from what the server last confirmed.
pub fn outgoing_forms(forms: &Schedule, state: &SyncState) -> BTreeMap<String, SrsCard> {
    outgoing_cards(forms, &state.form_srs)
}

/// Merges word form cards from the server, as [`apply_kanji`] does.
pub fn apply_forms(forms: &mut Schedule, next: &mut SyncState, received: BTreeMap<String, SrsCard>) {
    apply_cards(forms, &mut next.form_srs, received);
}

/// The shared settings, if they changed since the server last had them.
pub fn outgoing_settings(settings: &Settings, state: &SyncState) -> Option<SettingsCopy> {
    (settings.shared_updated_at > state.settings).then(|| SettingsCopy {
        updated_at: settings.shared_updated_at,
        settings: serde_json::to_value(settings.shared()).unwrap_or_default(),
    })
}

/// Takes on the server's settings unless they changed here later, and
/// records them in `next`. Settings this version can't read are left alone.
pub fn apply_settings(settings: &mut Settings, next: &mut SyncState, received: Option<SettingsCopy>) {
    let Some(copy) = received else { return };
    next.settings = copy.updated_at;
    if copy.updated_at < settings.shared_updated_at {
        return; // changed here meanwhile: it goes out next time
    }
    if let Ok(shared) = serde_json::from_value::<SharedSettings>(copy.settings)
        && (shared != settings.shared() || copy.updated_at != settings.shared_updated_at)
    {
        settings.take_shared(shared, copy.updated_at);
    }
}

/// The answers given since the server last confirmed them.
pub fn outgoing_history(history: &[ReviewEvent], state: &SyncState) -> Vec<ReviewEvent> {
    history.iter().filter(|e| e.at > state.history_sent).cloned().collect()
}

fn key(e: &ReviewEvent) -> (i64, &str) {
    (e.at, e.id.as_str())
}

/// Adds answers from other devices and returns the new `history_sent`.
///
/// `sent` is what the request carried. Answers given while it was in flight
/// stay above the returned time, so they go out next time.
pub fn apply_history(history: &mut Vec<ReviewEvent>, state: &SyncState, sent: &[ReviewEvent], received: Vec<ReviewEvent>) -> i64 {
    let mut known: BTreeSet<(i64, String)> = history.iter().map(|e| (e.at, e.id.clone())).collect();
    let confirmed: BTreeSet<(i64, &str)> = sent.iter().chain(&received).map(key).collect();
    let mut sent_up_to = confirmed.iter().map(|k| k.0).max().unwrap_or(0).max(state.history_sent);
    if let Some(waiting) =
        history.iter().filter(|e| e.at > state.history_sent && !confirmed.contains(&key(e))).map(|e| e.at).min()
    {
        sent_up_to = sent_up_to.min(waiting - 1);
    }

    let mut added = false;
    for e in received {
        if known.insert((e.at, e.id.clone())) {
            history.push(e);
            added = true;
        }
    }
    if added {
        history.sort_by_key(|e| e.at);
        if history.len() > history::MAX_EVENTS {
            let extra = history.len() - history::MAX_EVENTS;
            history.drain(..extra);
        }
    }
    sent_up_to
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EntryDraft;
    use crate::quiz::QuizMode;
    use crate::srs::Rating;

    fn entry(id: &str, updated: i64) -> DailyEntry {
        let draft = EntryDraft { japanese: id.into(), translation: "t".into(), ..Default::default() };
        let mut e = draft.build(None, || id.into(), "2026-11-12".parse().unwrap(), updated).unwrap();
        e.updated_at = updated;
        e
    }

    fn state(entries: &[(&str, i64)]) -> SyncState {
        SyncState {
            cursor: 7,
            entries: entries.iter().map(|(id, t)| (id.to_string(), *t)).collect(),
            srs: BTreeMap::new(),
            history_sent: 0,
            kanji_srs: BTreeMap::new(),
            form_srs: BTreeMap::new(),
            settings: 0,
        }
    }

    fn answer(at: i64, id: &str) -> ReviewEvent {
        ReviewEvent { at, id: id.into(), correct: true, mode: QuizMode::Flashcards }
    }

    #[test]
    fn history_sends_new_answers_and_merges_others() {
        let mut mine = vec![answer(10, "a"), answer(20, "b")];
        let st = SyncState::default();
        let sent = outgoing_history(&mine, &st);
        assert_eq!(sent.len(), 2, "first sync sends everything");

        // Meanwhile: one more answer here; the server has one from a phone.
        mine.push(answer(30, "a"));
        let sent_up_to = apply_history(&mut mine, &st, &sent, vec![answer(25, "c"), answer(10, "a")]);
        let times: Vec<i64> = mine.iter().map(|e| e.at).collect();
        assert_eq!(times, [10, 20, 25, 30], "merged in order, the duplicate kept once");
        assert_eq!(sent_up_to, 25, "the answer given meanwhile (30) still goes out");

        let next = SyncState { history_sent: sent_up_to, ..st };
        assert_eq!(outgoing_history(&mine, &next), [answer(30, "a")]);
        let done = apply_history(&mut mine, &next, &[answer(30, "a")], Vec::new());
        assert!(outgoing_history(&mine, &SyncState { history_sent: done, ..next }).is_empty());
    }

    #[test]
    fn old_clients_and_servers_still_parse() {
        let req: SyncRequest = serde_json::from_str(r#"{"cursor":3,"entries":[],"deleted":[],"srs":{}}"#).unwrap();
        assert!(req.history.is_empty());
        let st: SyncState = serde_json::from_str(r#"{"cursor":3,"entries":{},"srs":{}}"#).unwrap();
        assert_eq!(st.history_sent, 0, "so the first sync after the update sends every answer");
    }

    #[test]
    fn first_sync_sends_everything() {
        let list = [entry("a", 1), entry("b", 2)];
        let mut srs = Schedule::new();
        srs.insert("a".into(), SrsCard::default().review(Rating::Pass, 5));
        srs.insert("gone".into(), SrsCard::default());
        let req = outgoing(&list, &srs, &SyncState::default(), 100);
        assert_eq!(req.cursor, 0);
        assert_eq!(req.entries.len(), 2);
        assert!(req.deleted.is_empty());
        assert_eq!(req.srs.keys().collect::<Vec<_>>(), ["a"], "cards for missing words are not sent");
    }

    #[test]
    fn later_syncs_send_only_changes_and_deletions() {
        let list = [entry("same", 1), entry("edited", 9), entry("new", 3)];
        let st = state(&[("same", 1), ("edited", 2), ("removed", 4)]);
        let req = outgoing(&list, &Schedule::new(), &st, 100);
        let ids: Vec<&str> = req.entries.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["edited", "new"]);
        assert_eq!(req.deleted, [Deletion { id: "removed".into(), deleted_at: 100 }]);
        assert_eq!(req.cursor, 7);
    }

    #[test]
    fn apply_takes_server_changes() {
        let mut list = vec![entry("a", 1), entry("b", 1)];
        let mut srs = Schedule::new();
        srs.insert("b".into(), SrsCard::default());
        let st = state(&[("a", 1), ("b", 1)]);
        let res = SyncResponse {
            cursor: 20,
            entries: vec![entry("a", 5), entry("from-phone", 6)],
            deleted: vec![Deletion { id: "b".into(), deleted_at: 8 }],
            srs: BTreeMap::from([("a".to_string(), SrsCard::default().review(Rating::Pass, 9))]),
            ..Default::default()
        };
        let next = apply(&mut list, &mut srs, &st, res);
        let ids: Vec<(&str, i64)> = list.iter().map(|e| (e.id.as_str(), e.updated_at)).collect();
        assert_eq!(ids, [("a", 5), ("from-phone", 6)]);
        assert_eq!(srs.keys().collect::<Vec<_>>(), ["a"]);
        assert_eq!(next.cursor, 20);
        assert_eq!(next.entries, BTreeMap::from([("a".to_string(), 5), ("from-phone".to_string(), 6)]));
        assert_eq!(next.srs, BTreeMap::from([("a".to_string(), 9)]));
        // Nothing left to send.
        let again = outgoing(&list, &srs, &next, 100);
        assert!(again.entries.is_empty() && again.deleted.is_empty() && again.srs.is_empty());
    }

    #[test]
    fn edits_and_deletions_made_during_a_sync_are_kept() {
        // Sent "a"@2 and "b"@2; meanwhile "a" was edited (@3) and "b" deleted.
        let mut list = vec![entry("a", 3)];
        let mut srs = Schedule::new();
        let st = state(&[("a", 1), ("b", 2)]);
        let res = SyncResponse { cursor: 9, entries: vec![entry("a", 2), entry("b", 2)], ..Default::default() };
        let next = apply(&mut list, &mut srs, &st, res);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].updated_at, 3, "local edit wins");
        let again = outgoing(&list, &srs, &next, 50);
        assert_eq!(again.entries.len(), 1, "the edit goes out next time");
        assert_eq!(again.deleted, [Deletion { id: "b".into(), deleted_at: 50 }], "so does the deletion");
    }

    #[test]
    fn newer_local_word_survives_a_remote_deletion() {
        let mut list = vec![entry("a", 10)];
        let mut srs = Schedule::new();
        let st = state(&[("a", 1)]);
        let res = SyncResponse { cursor: 3, deleted: vec![Deletion { id: "a".into(), deleted_at: 5 }], ..Default::default() };
        let next = apply(&mut list, &mut srs, &st, res);
        assert_eq!(list.len(), 1);
        assert_eq!(outgoing(&list, &srs, &next, 0).entries.len(), 1, "re-sent, so the server brings it back");
    }

    #[test]
    fn wire_format_is_camel_case() {
        let req = SyncRequest { deleted: vec![Deletion { id: "x".into(), deleted_at: 1 }], ..Default::default() };
        let json = serde_json::to_value(&req).unwrap();
        assert_eq!(json["deleted"][0]["deletedAt"], 1);
        let back: SyncResponse = serde_json::from_str(r#"{"cursor":4}"#).unwrap();
        assert_eq!(back.cursor, 4);
    }

    #[test]
    fn kanji_cards_sync_newest_wins() {
        let card = |t: i64| SrsCard::default().review(Rating::Pass, t);
        let mut mine: Schedule = [("食".to_owned(), card(10)), ("学".to_owned(), card(50))].into();
        let mut st = SyncState::default();
        assert_eq!(outgoing_kanji(&mine, &st).len(), 2, "nothing confirmed yet");

        // The server has 食 newer from another device, 学 older, and 猫 new.
        let received: BTreeMap<String, SrsCard> =
            [("食".to_owned(), card(20)), ("学".to_owned(), card(40)), ("猫".to_owned(), card(30))].into();
        let mut next = st.clone();
        apply_kanji(&mut mine, &mut next, received);
        assert_eq!(mine["食"].last_reviewed_at, Some(20), "server newer");
        assert_eq!(mine["学"].last_reviewed_at, Some(50), "local newer is kept");
        assert!(mine.contains_key("猫"));
        st = next;
        let out = outgoing_kanji(&mine, &st);
        assert_eq!(out.keys().collect::<Vec<_>>(), ["学"], "only the card the server doesn't have");

        let json = serde_json::to_value(SyncRequest { kanji_srs: out, ..Default::default() }).unwrap();
        assert!(json["kanjiSrs"]["学"].is_object());
        let old: SyncRequest = serde_json::from_str(r#"{"cursor":1}"#).unwrap();
        assert!(old.kanji_srs.is_empty(), "older apps send no kanji cards");
    }

    #[test]
    fn settings_follow_the_newer_change() {
        use crate::settings::{RoundLength, Theme};
        let mut laptop = Settings::default();
        let mut state = SyncState::default();
        assert_eq!(outgoing_settings(&laptop, &state), None, "nothing changed");
        laptop.change(100, |s| s.round_length = RoundLength(20));
        let sent = outgoing_settings(&laptop, &state).unwrap();
        assert_eq!((sent.updated_at, &sent.settings["roundLength"]), (100, &serde_json::json!(20)));
        assert!(sent.settings.get("theme").is_none(), "the theme stays here");

        // The server's copy comes back: nothing left to send.
        apply_settings(&mut laptop, &mut state, Some(sent.clone()));
        assert_eq!(outgoing_settings(&laptop, &state), None);

        // A phone with older changes takes them on, but keeps its theme.
        let mut phone = Settings { theme: Theme::Dark, hide_furigana: true, shared_updated_at: 1, ..Default::default() };
        let mut phone_state = SyncState::default();
        apply_settings(&mut phone, &mut phone_state, Some(sent.clone()));
        assert_eq!((phone.round_length, phone.hide_furigana, phone.theme), (RoundLength(20), false, Theme::Dark));
        assert_eq!(outgoing_settings(&phone, &phone_state), None);

        // A change made while the sync was under way is kept, and sent next.
        phone.change(300, |s| s.hide_furigana = true);
        apply_settings(&mut phone, &mut phone_state, Some(sent));
        assert!(phone.hide_furigana);
        assert_eq!(outgoing_settings(&phone, &phone_state).map(|c| c.updated_at), Some(300));

        // Settings it can't read leave it as it was.
        let odd = SettingsCopy { updated_at: 900, settings: serde_json::json!({ "speechRate": "warp" }) };
        apply_settings(&mut phone, &mut phone_state, Some(odd));
        assert!(phone.hide_furigana);
    }
}
