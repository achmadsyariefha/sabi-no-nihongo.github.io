//! User settings persisted under `sabi.settings.v1`.

use serde::{Deserialize, Serialize};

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
    /// Grammar points to list and quiz (Phase 31); `None` for every level.
    pub grammar_level: Option<u8>,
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
    }

    #[test]
    fn theme_serializes_lowercase() {
        let s = Settings { theme: Theme::Dark, daily_limit: DailyLimit::Three, ..Default::default() };
        assert_eq!(
            serde_json::to_string(&s).unwrap(),
            r#"{"theme":"dark","dailyLimit":3,"voice":null,"speechRate":"learning","autoPlay":false,"reminder":{"enabled":false,"at":1140},"fillBlankTyped":false,"studyTab":"overview","grammarLevel":null}"#
        );
    }

    #[test]
    fn system_theme_follows_os() {
        assert!(Theme::System.is_dark(true));
        assert!(!Theme::System.is_dark(false));
        assert!(Theme::Dark.is_dark(false));
    }
}
