//! App-wide reactive state, provided once via context.

use std::collections::BTreeSet;
use std::time::Duration;

use leptos::prelude::*;
use sabi_core::activity::{self, DayCounts};
use sabi_core::backup::{self, Extras, Restored};
use sabi_core::conjugate::Form;
use sabi_core::history::{self, ReviewEvent};
use sabi_core::quiz::QuizMode;
use sabi_core::review::{Mark, ReviewSession};
use sabi_core::srs::{self, Rating, Schedule};
use sabi_core::model::{self, DraftError};
use sabi_core::settings::{RoundLength, Settings, SpeechRate, StudyGoal, StudyTab, Theme};
use sabi_core::{DailyEntry, DailyLimit, DateKey, EntryDraft, StreakStats, form_cards, grammar, lists, tags};

use crate::services::{clock, ids, speech, storage, theme};
use crate::sync::SyncSignals;

const SETTINGS_KEY: &str = "sabi.settings.v1";
const ENTRIES_KEY: &str = "sabi.entries.v1";
const CUSTOM_TAGS_KEY: &str = "sabi.customTags.v1";
const REVIEW_LOG_KEY: &str = "sabi.reviewLog.v1";
const REVIEW_SESSION_KEY: &str = "sabi.reviewSession.v1";
const SRS_KEY: &str = "sabi.srs.v1";
const HISTORY_KEY: &str = "sabi.reviewHistory.v1";
const KANJI_SRS_KEY: &str = "sabi.kanjiSrs.v1";
const FORM_SRS_KEY: &str = "sabi.formSrs.v1";

#[derive(Clone, Copy)]
pub struct AppState {
    pub settings: RwSignal<Settings>,
    /// Whether dark mode is currently showing (theme setting + OS preference).
    pub is_dark: Memo<bool>,
    pub entries: RwSignal<Vec<DailyEntry>>,
    /// User-created tags offered in the tag picker, besides the presets.
    pub custom_tags: RwSignal<Vec<String>>,
    /// Id of the entry open in the edit form on the Today page.
    pub editing: RwSignal<Option<String>>,
    /// Local date; rolls over at midnight while the app is open.
    pub today: RwSignal<DateKey>,
    pub stats: Memo<StreakStats>,
    /// Flashcards reviewed per day (filled by the Review page).
    pub review_log: RwSignal<DayCounts>,
    /// Every answer on the Review page (newest last), for the stats.
    /// Synced when signed in.
    pub history: RwSignal<Vec<ReviewEvent>>,
    /// Today's flashcard progress; starts over at local midnight.
    pub review: RwSignal<ReviewSession>,
    /// Whether the Backup window is open.
    pub backup_open: RwSignal<bool>,
    /// SM-2 schedule per word id.
    pub srs: RwSignal<Schedule>,
    /// SM-2 schedule per kanji (Phase 20); kept on this device and in backups.
    pub kanji_srs: RwSignal<Schedule>,
    /// Word form cards (Phase 42), by `sabi_core::form_cards::key`.
    pub form_srs: RwSignal<Schedule>,
    /// Words due by the end of today.
    pub due_count: Memo<usize>,
    /// Word form cards due by the end of today (Phase 44).
    pub form_due_count: Memo<usize>,
    /// Set to open the word form review when the Review page shows.
    pub open_form_review: RwSignal<bool>,
    /// Answers given today, in reviews and every quiz.
    pub answers_today: Memo<u32>,
    /// Bumped to fire confetti.
    pub celebrate: RwSignal<u32>,
    /// Optional sync with a server (see `crate::sync`).
    pub sync: SyncSignals,
    /// JLPT levels, once loaded (see [`AppState::load_jlpt`]).
    pub jlpt: RwSignal<Option<std::sync::Arc<sabi_core::jlpt::JlptList>>>,
}

impl AppState {
    pub fn load() -> Self {
        let mut saved = storage::load::<Settings>(SETTINGS_KEY);
        saved.date_earlier_changes();
        let settings = RwSignal::new(saved);
        let system_dark = theme::system_prefers_dark();
        let is_dark = Memo::new(move |_| settings.with(|s| s.theme.is_dark(system_dark)));

        let mut loaded: Vec<DailyEntry> = storage::load_list(ENTRIES_KEY);
        for e in &mut loaded {
            e.tags = tags::normalize_all(&e.tags);
        }
        let entries = RwSignal::new(loaded);
        let custom_tags = RwSignal::new(tags::normalize_all(&storage::load_list::<String>(CUSTOM_TAGS_KEY)));
        let today = RwSignal::new(clock::today());
        let stats = Memo::new(move |_| {
            let day = today.get();
            entries.with(|list| StreakStats::compute(list, day))
        });

        Effect::new(move |_| settings.with(|s| storage::save(SETTINGS_KEY, s)));
        Effect::new(move |_| entries.with(|list| storage::save(ENTRIES_KEY, list)));
        Effect::new(move |_| custom_tags.with(|t| storage::save(CUSTOM_TAGS_KEY, t)));
        let review_log = RwSignal::new(storage::load_day_counts(REVIEW_LOG_KEY));
        // Skip the first run so opening the app doesn't create an empty log.
        Effect::new(move |prev: Option<()>| {
            review_log.with(|log| {
                if prev.is_some() {
                    storage::save(REVIEW_LOG_KEY, log);
                }
            });
        });

        let history = RwSignal::new(storage::load_list::<ReviewEvent>(HISTORY_KEY));
        Effect::new(move |prev: Option<()>| {
            history.with(|h| {
                if prev.is_some() {
                    storage::save(HISTORY_KEY, h);
                }
            });
        });

        let saved_review = storage::load::<Option<ReviewSession>>(REVIEW_SESSION_KEY);
        let review = RwSignal::new(saved_review.unwrap_or_default().for_today(today.get_untracked()));
        Effect::new(move |_| review.with(|r| storage::save(REVIEW_SESSION_KEY, r)));

        let mut schedule: Schedule = storage::load_map(SRS_KEY);
        entries.with_untracked(|list| srs::prune(&mut schedule, list));
        let srs_signal = RwSignal::new(schedule);
        Effect::new(move |_| srs_signal.with(|s| storage::save(SRS_KEY, s)));
        let kanji_srs = RwSignal::new(storage::load_map::<sabi_core::srs::SrsCard>(KANJI_SRS_KEY));
        Effect::new(move |prev: Option<()>| {
            kanji_srs.with(|s| {
                if prev.is_some() {
                    storage::save(KANJI_SRS_KEY, s);
                }
            });
        });
        let mut forms: Schedule = storage::load_map(FORM_SRS_KEY);
        entries.with_untracked(|list| form_cards::prune(&mut forms, list));
        let form_srs = RwSignal::new(forms);
        Effect::new(move |_| form_srs.with(|s| storage::save(FORM_SRS_KEY, s)));
        let due_count = Memo::new(move |_| {
            let cutoff = clock::start_of_day_ms(today.get().next());
            entries.with(|list| srs_signal.with(|s| srs::due_count(list, s, cutoff)))
        });

        let form_due_count = Memo::new(move |_| {
            let cutoff = clock::start_of_day_ms(today.get().next());
            entries.with(|list| form_srs.with(|s| form_cards::progress(list, s, cutoff).due))
        });

        let answers_today = Memo::new(move |_| {
            let day = today.get();
            let (start, end) = (clock::start_of_day_ms(day), clock::start_of_day_ms(day.next()));
            review_log.with(|log| history.with(|h| history::answers_on(log, h, day, start, end)))
        });

        set_interval(
            move || {
                let now = clock::today();
                if today.get_untracked() != now {
                    today.set(now);
                    review.update(|r| *r = std::mem::take(r).for_today(now));
                }
            },
            Duration::from_secs(60),
        );

        Self { settings, is_dark, entries, custom_tags, editing: RwSignal::new(None), today, stats, review_log, history, review,
            backup_open: RwSignal::new(false),
            srs: srs_signal,
            kanji_srs,
            form_srs,
            due_count,
            form_due_count,
            open_form_review: RwSignal::new(false),
            answers_today,
            celebrate: RwSignal::new(0),
            sync: SyncSignals::load(),
            jlpt: RwSignal::new(None),
        }
    }

    /// Loads the JLPT levels in the background.
    pub fn load_jlpt(self) {
        leptos::task::spawn_local(async move {
            if let Some(list) = crate::services::dictionary::load_jlpt().await {
                self.jlpt.set(Some(list));
            }
        });
    }

    /// A saved word's JLPT level, if it's on the lists. Reactive: `None`
    /// until the levels have loaded.
    pub fn level_of(self, e: &DailyEntry) -> Option<u8> {
        self.jlpt.with(|j| j.as_ref().and_then(|j| j.level_of(&e.japanese, &e.reading)))
    }

    /// Keeps the `dark` class on <html> in sync with the theme.
    pub fn sync_theme(self) {
        Effect::new(move |_| theme::apply_dark_class(self.is_dark.get()));
    }

    /// Changes the settings, noting when if one that follows you to your
    /// other devices changed (Phase 39).
    fn change_settings(self, f: impl FnOnce(&mut Settings)) {
        self.settings.update(|s| s.change(clock::now_ms(), f));
    }

    /// Keeps the speech voice and speed in sync with the settings.
    pub fn sync_speech(self) {
        Effect::new(move |_| self.settings.with(|s| speech::configure(s.voice.clone(), s.speech_rate.rate())));
    }

    pub fn set_voice(self, voice: Option<String>) {
        self.change_settings(|s| s.voice = voice);
    }

    pub fn set_speech_rate(self, rate: SpeechRate) {
        self.change_settings(|s| s.speech_rate = rate);
    }

    pub fn set_auto_play(self, on: bool) {
        self.change_settings(|s| s.auto_play = on);
    }

    pub fn auto_play(self) -> bool {
        self.settings.with(|s| s.auto_play)
    }

    pub fn fill_blank_typed(self) -> bool {
        self.settings.with(|s| s.fill_blank_typed)
    }

    pub fn set_fill_blank_typed(self, on: bool) {
        self.change_settings(|s| s.fill_blank_typed = on);
    }

    pub fn set_vault_by_kanji(self, on: bool) {
        self.change_settings(|s| s.vault_by_kanji = on);
    }

    pub fn set_study_tab(self, tab: StudyTab) {
        self.change_settings(|s| s.study_tab = tab);
    }

    /// The grammar level chosen, if any.
    pub fn grammar_level(self) -> Option<u8> {
        self.settings.with(|s| s.grammar_level).filter(|l| grammar::LEVELS.contains(l))
    }

    pub fn set_grammar_level(self, level: Option<u8>) {
        self.change_settings(|s| s.grammar_level = level);
    }

    pub fn study_goal(self) -> StudyGoal {
        self.settings.with(|s| s.study_goal)
    }

    pub fn set_study_goal(self, goal: StudyGoal) {
        self.change_settings(|s| s.study_goal = goal);
    }

    /// Questions in a round of a study quiz (Phase 37).
    pub fn round_length(self) -> RoundLength {
        self.settings.with(|s| s.round_length)
    }

    pub fn set_round_length(self, length: RoundLength) {
        self.change_settings(|s| s.round_length = length);
    }

    /// Whether to show readings above kanji (Phase 36).
    pub fn furigana(self) -> bool {
        self.settings.with(|s| !s.hide_furigana)
    }

    pub fn set_furigana(self, on: bool) {
        self.change_settings(|s| s.hide_furigana = !on);
    }

    pub fn set_reminder(self, reminder: sabi_core::reminder::ReminderSettings) {
        self.change_settings(|s| s.reminder = reminder);
        crate::services::reminders::rearm(self);
    }

    pub fn toggle_theme(self) {
        let next = if self.is_dark.get_untracked() { Theme::Light } else { Theme::Dark };
        self.change_settings(|s| s.theme = next);
    }

    pub fn daily_limit(self) -> DailyLimit {
        self.settings.with(|s| s.daily_limit)
    }

    pub fn set_daily_limit(self, limit: DailyLimit) {
        self.change_settings(|s| s.daily_limit = limit);
    }

    pub fn find(self, id: &str) -> Option<DailyEntry> {
        self.entries.with_untracked(|list| list.iter().find(|e| e.id == id).cloned())
    }

    /// Saves a new entry (dated today) or an edit of `original_id`.
    pub fn save_draft(self, draft: &EntryDraft, original_id: Option<&str>) -> Result<DailyEntry, DraftError> {
        let original = original_id.and_then(|id| self.find(id));
        let entry = draft.build(original.as_ref(), ids::new_id, self.today.get_untracked(), clock::now_ms())?;

        let new_tags = self.custom_tags.with_untracked(|saved| tags::new_custom_tags(&entry.tags, saved));
        if !new_tags.is_empty() {
            self.custom_tags.update(|saved| saved.extend(new_tags));
        }
        self.entries.update(|list| model::upsert(list, entry.clone()));
        Ok(entry)
    }

    pub fn delete(self, id: &str) {
        self.entries.update(|list| list.retain(|e| e.id != id));
        self.srs.update(|s| {
            s.remove(id);
        });
        if self.editing.get_untracked().as_deref() == Some(id) {
            self.editing.set(None);
        }
    }

    pub fn toggle_favorite(self, id: &str) {
        self.entries.update(|list| {
            if let Some(e) = list.iter_mut().find(|e| e.id == id) {
                e.is_favorite = !e.is_favorite;
                e.updated_at = clock::now_ms();
            }
        });
    }

    /// Renames a word list, or merges it into `to` if that exists. A Review
    /// page set to the old name follows it.
    pub fn rename_list(self, from: &str, to: &str) {
        let Some(to) = lists::clean_name(to) else { return };
        self.entries.update(|list| {
            lists::rename(list, from, &to, clock::now_ms());
        });
        if self.review.with_untracked(|r| r.list.as_deref() == Some(from)) {
            self.review.update(|r| r.set_list(Some(to)));
        }
    }

    /// Deletes a word list; its words stay.
    pub fn delete_list(self, name: &str) {
        self.entries.update(|list| {
            lists::delete(list, name, clock::now_ms());
        });
        if self.review.with_untracked(|r| r.list.as_deref() == Some(name)) {
            self.review.update(|r| r.set_list(None));
        }
    }

    /// Puts words in a list, or takes them out. Returns how many changed.
    pub fn set_in_list(self, ids: &BTreeSet<String>, name: &str, on: bool) -> usize {
        self.entries.try_update(|list| lists::set_many(list, ids, name, on, clock::now_ms())).unwrap_or(0)
    }

    /// Links a word to a grammar point, or unlinks it.
    pub fn link_grammar(self, word_id: &str, point: &str, on: bool) {
        self.entries.update(|list| {
            grammar::set_word(list, word_id, point, on, clock::now_ms());
        });
    }

    /// Marks a flashcard and counts it in today's review log.
    pub fn mark_card(self, id: &str, mark: Mark, deck_len: usize) {
        self.review.update(|r| {
            r.mark(id, mark, deck_len);
            r.last_updated = clock::now_ms();
        });
        self.record_answer(id, mark == Mark::Known);
    }

    /// Answers a Due card: updates its SM-2 schedule and the review log.
    pub fn rate_card(self, id: &str, rating: Rating) {
        let now = clock::now_ms();
        self.srs.update(|s| {
            let next = s.get(id).cloned().unwrap_or_default().review(rating, now);
            s.insert(id.to_owned(), next);
        });
        self.record_answer(id, rating != Rating::Fail);
    }

    /// Reviews per day on this device or, through sync, on others.
    pub fn review_days(self) -> Signal<DayCounts> {
        Signal::derive(move || {
            self.review_log.with(|log| self.history.with(|h| history::review_days(log, h, clock::date_of)))
        })
    }

    /// Counts an answer in today's review log and the history.
    fn record_answer(self, id: &str, correct: bool) {
        let mode = self.review.with_untracked(|r| r.mode);
        self.record(id.to_owned(), correct, mode);
    }

    /// Celebrates when the answer meets the study goal.
    fn record(self, id: String, correct: bool, mode: QuizMode) {
        let goal = self.settings.with_untracked(|s| s.study_goal);
        let met = goal.is_met(self.answers_today.get_untracked());
        let day = self.today.get_untracked();
        self.review_log.update(|log| activity::record_review(log, day));
        let event = ReviewEvent { at: clock::now_ms(), id, correct, mode };
        self.history.update(|h| history::record(h, event));
        if !met && goal.is_met(self.answers_today.get_untracked()) {
            self.fire_confetti();
        }
    }

    /// Counts an answer about a saved word outside Review (Phase 50). Like
    /// Review's own practice, it leaves the word's schedule alone.
    pub fn record_word_practice(self, id: &str, correct: bool, mode: QuizMode) {
        self.record(id.to_owned(), correct, mode);
    }

    /// Counts a kanji quiz answer in today's review log and the history
    /// (Phase 24), where it syncs and is backed up like a word answer.
    pub fn record_kanji_answer(self, kanji: char, correct: bool) {
        self.record_quiz_answer(history::kanji_event_id(kanji), correct);
    }

    /// The same for a grammar quiz answer (Phase 29).
    pub fn record_grammar_answer(self, point: &str, correct: bool) {
        self.record_quiz_answer(history::grammar_event_id(point), correct);
    }

    /// The same for a word form quiz answer (Phase 32).
    pub fn record_form_answer(self, form: Form, correct: bool) {
        self.record_quiz_answer(history::form_event_id(form), correct);
    }

    /// A word form quiz answer about one of your words: a miss also makes
    /// (or starts over) its review card (Phase 42).
    pub fn record_word_form_answer(self, word_id: &str, form: Form, correct: bool) {
        self.record_form_answer(form, correct);
        if !correct {
            self.form_srs.update(|s| form_cards::missed(s, word_id, form, clock::now_ms()));
        }
    }

    /// Answers a word form card on the Review page. Counts toward the form's
    /// score, today's answers and the streak, like a quiz answer.
    pub fn review_form_card(self, key: &str, form: Form, correct: bool) {
        let rating = if correct { Rating::Pass } else { Rating::Fail };
        self.form_srs.update(|s| {
            let card = s.get(key).cloned().unwrap_or_default().review(rating, clock::now_ms());
            s.insert(key.to_owned(), card);
        });
        self.record_form_answer(form, correct);
    }

    /// The same for a listening answer (Phase 33) about a word's id or a
    /// grammar point's tag.
    pub fn record_listening_answer(self, key: &str, correct: bool) {
        self.record_quiz_answer(history::listening_event_id(key), correct);
    }

    /// The same for a number or counter read in the quiz (Phase 35).
    pub fn record_number_answer(self, item: sabi_core::numbers::Item, correct: bool) {
        self.record_quiz_answer(history::number_event_id(item), correct);
    }

    /// The same for a verb pair (Phase 38).
    pub fn record_pair_answer(self, pair: &sabi_core::verb_pairs::Pair, correct: bool) {
        self.record_quiz_answer(history::pair_event_id(pair), correct);
    }

    /// The same for a particle (Phase 40).
    pub fn record_particle_answer(self, particle: &sabi_core::particles::Particle, correct: bool) {
        self.record_quiz_answer(history::particle_event_id(particle), correct);
    }

    /// The same for a built sentence (Phase 45).
    pub fn record_build_answer(self, line: &sabi_core::building::Line, correct: bool) {
        self.record_quiz_answer(history::build_event_id(line), correct);
    }

    /// The same for any quiz answer, by its history id (Phase 41).
    pub fn record_quiz_event(self, id: String, correct: bool) {
        self.record_quiz_answer(id, correct);
    }

    fn record_quiz_answer(self, id: String, correct: bool) {
        self.record(id, correct, QuizMode::Choice);
    }

    /// Fires confetti (unless the user prefers reduced motion).
    pub fn fire_confetti(self) {
        self.celebrate.update(|n| *n += 1);
    }

    /// Adds imported words (a word with the same id is replaced), then what a
    /// full backup holds besides: newer schedule cards, answers not here yet,
    /// custom tags and per-day review counts. Nothing is deleted.
    pub fn import(self, incoming: Vec<DailyEntry>, extras: Extras) -> Restored {
        let mut all_tags: Vec<String> = incoming.iter().flat_map(|e| e.tags.iter().cloned()).collect();
        all_tags.extend(extras.custom_tags.iter().cloned());
        // normalize_all also removes duplicates across entries.
        let new_tags = self.custom_tags.with_untracked(|saved| tags::normalize_all(&tags::new_custom_tags(&all_tags, saved)));
        if !new_tags.is_empty() {
            self.custom_tags.update(|saved| saved.extend(new_tags));
        }
        self.entries.update(|list| sabi_core::import::merge(list, incoming));

        let mut restored = Restored::default();
        if !extras.srs.is_empty() {
            let mut srs = self.srs.get_untracked();
            restored.cards = self.entries.with_untracked(|list| backup::merge_srs(&mut srs, &extras.srs, list));
            if restored.cards > 0 {
                self.srs.set(srs);
            }
        }
        if !extras.history.is_empty() {
            let mut history = self.history.get_untracked();
            (restored.answers, restored.earliest_answer) = backup::merge_history(&mut history, &extras.history);
            if let Some(at) = restored.earliest_answer {
                // Restored answers may be older than the last one synced.
                self.resend_answers_from(at);
                self.history.set(history);
            }
        }
        if !extras.review_log.is_empty() {
            self.review_log.update(|log| backup::merge_review_log(log, &extras.review_log));
        }
        if !extras.kanji_srs.is_empty() {
            let mut kanji = self.kanji_srs.get_untracked();
            restored.kanji = backup::merge_kanji_srs(&mut kanji, &extras.kanji_srs);
            if restored.kanji > 0 {
                self.kanji_srs.set(kanji);
            }
        }
        if !extras.form_srs.is_empty() {
            let mut forms = self.form_srs.get_untracked();
            restored.forms = self.entries.with_untracked(|list| backup::merge_form_srs(&mut forms, &extras.form_srs, list));
            if restored.forms > 0 {
                self.form_srs.set(forms);
            }
        }
        restored
    }

    /// Everything a full backup holds besides the words.
    pub fn backup_extras(self) -> Extras {
        Extras {
            srs: self.srs.get_untracked(),
            history: self.history.get_untracked(),
            custom_tags: self.custom_tags.get_untracked(),
            review_log: self.review_log.get_untracked(),
            kanji_srs: self.kanji_srs.get_untracked(),
            form_srs: self.form_srs.get_untracked(),
        }
    }

    /// Deletes all words, custom tags and review history. Settings stay.
    /// Signed-in users are signed out first, so the server copy is kept.
    pub fn reset_all(self) {
        self.sign_out();
        self.editing.set(None);
        self.entries.set(Vec::new());
        self.custom_tags.set(Vec::new());
        self.review.set(ReviewSession::new(self.today.get_untracked()));
        self.review_log.set(DayCounts::new());
        self.history.set(Vec::new());
        self.srs.set(Schedule::new());
        self.kanji_srs.set(Schedule::new());
        self.form_srs.set(Schedule::new());
        for key in [ENTRIES_KEY, CUSTOM_TAGS_KEY, REVIEW_LOG_KEY, SRS_KEY, HISTORY_KEY, KANJI_SRS_KEY, FORM_SRS_KEY] {
            storage::remove(&format!("{key}.backup"));
        }
    }

    /// Removes a tag from the saved list. Entries keep it.
    pub fn forget_custom_tag(self, tag: &str) {
        self.custom_tags.update(|saved| saved.retain(|t| t != tag));
    }
}

pub fn use_app_state() -> AppState {
    expect_context::<AppState>()
}
