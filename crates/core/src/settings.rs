//! User settings persisted under `sabi.settings.v1`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::model::DailyLimit;
use crate::reminder::ReminderSettings;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// Follow the operating system's light/dark preference.
    #[default]
    System,
    Light,
    Dark,
}

/// How fast words and sentences are read aloud.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpeechRate {
    Slow,
    /// A little slower than normal, for learning.
    #[default]
    Learning,
    Normal,
}

impl SpeechRate {
    pub const ALL: [SpeechRate; 3] = [SpeechRate::Slow, SpeechRate::Learning, SpeechRate::Normal];

    /// The Web Speech API rate (1.0 is normal speed).
    pub fn rate(self) -> f32 {
        match self {
            SpeechRate::Slow => 0.7,
            SpeechRate::Learning => 0.9,
            SpeechRate::Normal => 1.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SpeechRate::Slow => "Slow",
            SpeechRate::Learning => "A bit slow",
            SpeechRate::Normal => "Normal",
        }
    }
}

/// The parts of the Study page (Phase 30).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StudyTab {
    #[default]
    Overview,
    /// JLPT words.
    Words,
    Kanji,
    Grammar,
    Forms,
    Listening,
    Numbers,
    Pairs,
    Particles,
    /// Sentence building (Phase 45).
    Sentences,
    /// Polite speech (Phase 55).
    Keigo,
    /// Giving and receiving (Phase 56).
    Giving,
}

/// Answers to give each day, over reviews and every quiz (Phase 34); 0 for
/// no goal, the default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StudyGoal(pub u32);

impl StudyGoal {
    /// The goals to choose from.
    pub const ALL: [StudyGoal; 6] = [StudyGoal(0), StudyGoal(10), StudyGoal(20), StudyGoal(30), StudyGoal(50), StudyGoal(100)];

    pub fn count(self) -> Option<u32> {
        (self.0 > 0).then_some(self.0)
    }

    pub fn is_met(self, answers: u32) -> bool {
        self.count().is_some_and(|n| answers >= n)
    }

    pub fn label(self) -> String {
        self.count().map_or_else(|| "No goal".to_owned(), |n| format!("{n} / day"))
    }
}

/// Questions in a round of a study quiz (Phase 37); 0 for no end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RoundLength(pub u32);

impl Default for RoundLength {
    fn default() -> Self {
        RoundLength(10)
    }
}

impl RoundLength {
    /// The lengths to choose from.
    pub const ALL: [RoundLength; 3] = [RoundLength(10), RoundLength(20), RoundLength(0)];

    pub fn count(self) -> Option<usize> {
        (self.0 > 0).then_some(self.0 as usize)
    }

    pub fn label(self) -> String {
        self.count().map_or_else(|| "Endless".to_owned(), |n| format!("{n} questions"))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub theme: Theme,
    /// Words-per-day goal (not a hard limit).
    pub daily_limit: DailyLimit,
    /// The Japanese voice to read with, by name; `None` (or a voice this
    /// device doesn't have) uses the first Japanese voice (Phase 16).
    pub voice: Option<String>,
    pub speech_rate: SpeechRate,
    /// Read each review card's word aloud when it appears, and the word or
    /// sentence after answering.
    pub auto_play: bool,
    /// The daily reminder (Phase 18).
    pub reminder: ReminderSettings,
    /// Answer "Fill blank" by typing the word instead of picking it (Phase 19).
    pub fill_blank_typed: bool,
    /// The Study page opens where you left it.
    pub study_tab: StudyTab,
    /// The Vault groups words by kanji (Phase 49); stays with the device.
    pub vault_by_kanji: bool,
    /// Grammar points to list and quiz (Phase 31); `None` for every level.
    pub grammar_level: Option<u8>,
    pub study_goal: StudyGoal,
    /// Furigana is shown unless turned off (Phase 36).
    pub hide_furigana: bool,
    pub round_length: RoundLength,
    /// When a shared setting last changed here or came from another device
    /// (ms); 0 if never (Phase 39).
    pub shared_updated_at: i64,
    /// Shared settings from a newer version, kept to pass on.
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub shared_newer: Map<String, Value>,
}

/// The settings that follow you to your other devices when signed in to
/// sync (Phase 39). The theme, the voice, the reminder, the Study tab you
/// were on and how the Vault is grouped stay with each device: voices differ between devices, and the
/// others are about the device more than the learner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SharedSettings {
    pub daily_limit: DailyLimit,
    pub speech_rate: SpeechRate,
    pub auto_play: bool,
    pub fill_blank_typed: bool,
    pub grammar_level: Option<u8>,
    pub study_goal: StudyGoal,
    pub hide_furigana: bool,
    pub round_length: RoundLength,
    /// Ones a newer version added, passed on unchanged.
    #[serde(flatten)]
    pub newer: Map<String, Value>,
}

impl Default for SharedSettings {
    fn default() -> Self {
        Settings::default().shared()
    }
}

impl Settings {
    pub fn shared(&self) -> SharedSettings {
        SharedSettings {
            daily_limit: self.daily_limit,
            speech_rate: self.speech_rate,
            auto_play: self.auto_play,
            fill_blank_typed: self.fill_blank_typed,
            grammar_level: self.grammar_level,
            study_goal: self.study_goal,
            hide_furigana: self.hide_furigana,
            round_length: self.round_length,
            newer: self.shared_newer.clone(),
        }
    }

    /// Takes on shared settings from another device, changed at `updated_at`.
    pub fn take_shared(&mut self, s: SharedSettings, updated_at: i64) {
        self.daily_limit = s.daily_limit;
        self.speech_rate = s.speech_rate;
        self.auto_play = s.auto_play;
        self.fill_blank_typed = s.fill_blank_typed;
        self.grammar_level = s.grammar_level;
        self.study_goal = s.study_goal;
        self.hide_furigana = s.hide_furigana;
        self.round_length = s.round_length;
        self.shared_newer = s.newer;
        self.shared_updated_at = updated_at;
    }

    /// Makes a change here, noting the time `now_ms` if a shared setting
    /// changed.
    pub fn change(&mut self, now_ms: i64, f: impl FnOnce(&mut Settings)) {
        let before = self.shared();
        f(self);
        if self.shared() != before {
            self.shared_updated_at = now_ms.max(self.shared_updated_at + 1);
        }
    }

    /// Settings chosen before they were synced count as changed long ago:
    /// they reach the server, but any change made since wins over them.
    pub fn date_earlier_changes(&mut self) {
        if self.shared_updated_at == 0 && self.shared() != SharedSettings::default() {
            self.shared_updated_at = 1;
        }
    }
}

impl Theme {
    /// Whether dark mode is on, given what the OS prefers.
    pub fn is_dark(self, system_prefers_dark: bool) -> bool {
        match self {
            Theme::System => system_prefers_dark,
            Theme::Light => false,
            Theme::Dark => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_use_defaults() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(s.theme, Theme::System);
        assert_eq!(s.daily_limit, DailyLimit::One);
        // Phase 0 settings (theme only) still load.
        let old: Settings = serde_json::from_str(r#"{"theme":"light"}"#).unwrap();
        assert_eq!(old.theme, Theme::Light);
        // Settings from before Phase 16 read at the learning speed, no auto-play.
        assert_eq!((old.voice, old.speech_rate, old.auto_play), (None, SpeechRate::Learning, false));
        assert_eq!(old.study_tab, StudyTab::Overview);
        assert_eq!(old.study_goal.count(), None);
        assert!(!old.hide_furigana);
        assert_eq!(old.round_length.count(), Some(10));
        assert_eq!(old.shared_updated_at, 0);
    }

    #[test]
    fn study_goals() {
        let s: Settings = serde_json::from_str(r#"{"studyGoal":20}"#).unwrap();
        assert!(!s.study_goal.is_met(19));
        assert!(s.study_goal.is_met(20));
        assert_eq!(s.study_goal.label(), "20 / day");
        assert!(!StudyGoal(0).is_met(50), "no goal to meet");
    }

    #[test]
    fn theme_serializes_lowercase() {
        let s = Settings { theme: Theme::Dark, daily_limit: DailyLimit::Three, ..Default::default() };
        assert_eq!(
            serde_json::to_string(&s).unwrap(),
            r#"{"theme":"dark","dailyLimit":3,"voice":null,"speechRate":"learning","autoPlay":false,"reminder":{"enabled":false,"at":1140},"fillBlankTyped":false,"studyTab":"overview","vaultByKanji":false,"grammarLevel":null,"studyGoal":0,"hideFurigana":false,"roundLength":10,"sharedUpdatedAt":0}"#
        );
    }

    #[test]
    fn shared_settings() {
        let mut s = Settings::default();
        s.change(100, |s| s.theme = Theme::Dark);
        assert_eq!(s.shared_updated_at, 0, "the theme stays on this device");
        s.change(100, |s| s.hide_furigana = true);
        assert_eq!(s.shared_updated_at, 100);
        s.change(50, |s| s.round_length = RoundLength(20));
        assert_eq!(s.shared_updated_at, 101, "always later than the last change");
        s.change(200, |s| s.round_length = RoundLength(20));
        assert_eq!(s.shared_updated_at, 101, "nothing changed");

        // A newer version's settings come and go unchanged.
        let json = r#"{"dailyLimit":3,"hideFurigana":true,"pitchAccent":"on"}"#;
        let shared: SharedSettings = serde_json::from_str(json).unwrap();
        let mut other = Settings { theme: Theme::Light, ..Default::default() };
        other.take_shared(shared, 500);
        assert_eq!((other.daily_limit, other.hide_furigana, other.theme, other.shared_updated_at), (DailyLimit::Three, true, Theme::Light, 500));
        let out = serde_json::to_value(other.shared()).unwrap();
        assert_eq!(out["pitchAccent"], "on");
        let saved: Settings = serde_json::from_str(&serde_json::to_string(&other).unwrap()).unwrap();
        assert_eq!(saved, other);

        let mut old = Settings::default();
        old.date_earlier_changes();
        assert_eq!(old.shared_updated_at, 0, "nothing chosen");
        old.study_goal = StudyGoal(20);
        old.date_earlier_changes();
        assert_eq!(old.shared_updated_at, 1);
    }

    #[test]
    fn system_theme_follows_os() {
        assert!(Theme::System.is_dark(true));
        assert!(!Theme::System.is_dark(false));
        assert!(Theme::Dark.is_dark(false));
    }
}
