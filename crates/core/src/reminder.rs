//! Daily reminders (Phase 18): when to remind, and what to say.
//!
//! The app checks about once a minute while it's open. A reminder shows at
//! most once a day, at or after the chosen time; if the app wasn't open
//! then, it shows when the app is next opened that day. Nothing shows when
//! there's nothing to do (today's goals met, no cards due).

use serde::{Deserialize, Serialize};

use crate::DateKey;

/// Minutes after local midnight, 0–1439.
pub const MINUTES_PER_DAY: u16 = 24 * 60;

/// Reminder settings, kept per device.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReminderSettings {
    pub enabled: bool,
    /// When to remind, in minutes after local midnight (default 19:00).
    pub at: u16,
}

impl Default for ReminderSettings {
    fn default() -> Self {
        ReminderSettings { enabled: false, at: 19 * 60 }
    }
}

/// `"19:05"` for 1145.
pub fn format_time(minutes: u16) -> String {
    let m = minutes % MINUTES_PER_DAY;
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// Reads `"7:05"` or `"19:05"` (what a time input gives; seconds are ignored).
pub fn parse_time(text: &str) -> Option<u16> {
    let (h, m) = text.trim().split_once(':')?;
    let (h, m): (u16, u16) = (h.parse().ok()?, m.get(..2).unwrap_or(m).parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// Whether it's time to check for a reminder: on, the time has come today,
/// and none was handled today yet.
pub fn is_time(settings: ReminderSettings, now_minutes: u16, today: DateKey, last_handled: Option<DateKey>) -> bool {
    settings.enabled && now_minutes >= settings.at && last_handled != Some(today)
}

/// What's left to do today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Todo {
    /// Words still to log to meet today's goal (0 when met or no goal).
    pub words_left: usize,
    /// Cards due for review today.
    pub due: usize,
    /// Answers still to give to meet the study goal (Phase 34; 0 when met or
    /// no goal).
    pub answers_left: usize,
}

/// A notification's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub title: String,
    pub body: String,
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The reminder for what's left, or `None` when there's nothing to do.
pub fn message(todo: Todo) -> Option<Message> {
    let words = (todo.words_left > 0).then(|| {
        if todo.words_left == 1 { "log today's word".to_owned() } else { format!("log {} words", todo.words_left) }
    });
    let cards = (todo.due > 0).then(|| format!("review {}", plural(todo.due, "due card", "due cards")));
    // Reviewing the due cards counts toward the goal too.
    let more = todo.answers_left.saturating_sub(todo.due);
    let answers = (more > 0).then(|| format!("answer {}", plural(more, "more question", "more questions")));
    let title = match (&words, &cards, &answers) {
        (None, None, None) => return None,
        (Some(_), None, None) => "Time for today's word",
        (None, Some(_), None) => "Time to review",
        (None, _, Some(_)) => "Time to study",
        _ => "Time for Japanese",
    };
    let parts: Vec<String> = [words, cards, answers].into_iter().flatten().collect();
    let list = match parts.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => return None,
    };
    Some(Message { title: title.to_owned(), body: format!("Open Sabi no Nihongo to {list}.") })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> DateKey {
        s.parse().unwrap()
    }

    #[test]
    fn times_format_and_parse() {
        assert_eq!(format_time(19 * 60 + 5), "19:05");
        assert_eq!(format_time(0), "00:00");
        assert_eq!(parse_time("07:30"), Some(450));
        assert_eq!(parse_time("7:30"), Some(450));
        assert_eq!(parse_time("19:05:00"), Some(1145), "seconds are ignored");
        assert_eq!(parse_time("24:00"), None);
        assert_eq!(parse_time("noon"), None);
    }

    #[test]
    fn reminds_once_a_day_after_the_time() {
        let on = ReminderSettings { enabled: true, at: 19 * 60 };
        let today = day("2026-12-11");
        assert!(!is_time(on, 18 * 60 + 59, today, None), "too early");
        assert!(is_time(on, 19 * 60, today, None));
        assert!(is_time(on, 22 * 60, today, Some(day("2026-12-10"))), "late is fine if not shown today");
        assert!(!is_time(on, 22 * 60, today, Some(today)), "once a day");
        assert!(!is_time(ReminderSettings { enabled: false, ..on }, 22 * 60, today, None));
    }

    #[test]
    fn says_what_is_left() {
        assert_eq!(message(Todo { words_left: 0, due: 0, answers_left: 0 }), None);
        let m = message(Todo { words_left: 1, due: 0, answers_left: 0 }).unwrap();
        assert_eq!((m.title.as_str(), m.body.as_str()), ("Time for today's word", "Open Sabi no Nihongo to log today's word."));
        assert_eq!(message(Todo { words_left: 0, due: 1, answers_left: 0 }).unwrap().body, "Open Sabi no Nihongo to review 1 due card.");
        assert_eq!(
            message(Todo { words_left: 3, due: 5, answers_left: 0 }).unwrap().body,
            "Open Sabi no Nihongo to log 3 words and review 5 due cards."
        );
        let say = |words_left, due, answers_left| message(Todo { words_left, due, answers_left }).map(|m| (m.title, m.body));
        let told = |title: &str, rest: &str| Some((title.to_owned(), format!("Open Sabi no Nihongo to {rest}.")));
        assert_eq!(say(0, 0, 8), told("Time to study", "answer 8 more questions"));
        assert_eq!(say(0, 5, 6), told("Time to study", "review 5 due cards and answer 1 more question"));
        assert_eq!(say(0, 5, 5), told("Time to review", "review 5 due cards"), "the cards are enough");
        assert_eq!(say(1, 2, 10), told("Time for Japanese", "log today's word, review 2 due cards and answer 8 more questions"));
    }

    #[test]
    fn settings_default_and_load() {
        let s: ReminderSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(s, ReminderSettings { enabled: false, at: 1140 });
    }
}
