//! The daily reminder loop (Phase 18): checks once a minute while the app
//! is open, and shows at most one reminder a day. The rules are in
//! `sabi_core::reminder`.

use std::time::Duration;

use leptos::prelude::*;
use sabi_core::DateKey;
use sabi_core::model::entries_on;
use sabi_core::reminder::{self, Message, Todo};

use crate::services::{clock, notify, storage};
use crate::state::AppState;

/// The last day a reminder was shown (or skipped because there was nothing to do).
const HANDLED_KEY: &str = "sabi.reminderShown.v1";

/// What's left today: words and answers to reach the goals, and due cards.
fn todo(state: AppState) -> Todo {
    let today = state.today.get_untracked();
    let logged = state.entries.with_untracked(|list| entries_on(list, today).len());
    let goal = state.daily_limit().count().unwrap_or(0);
    let study = state.settings.with_untracked(|s| s.study_goal.count()).unwrap_or(0);
    Todo {
        words_left: goal.saturating_sub(logged),
        // Word form cards are cards to review too (Phase 44).
        due: state.due_count.get_untracked() + state.form_due_count.get_untracked(),
        answers_left: study.saturating_sub(state.answers_today.get_untracked()) as usize,
    }
}

/// Today's reminder text, or `None` when there's nothing to do.
pub fn current_message(state: AppState) -> Option<Message> {
    reminder::message(todo(state))
}

fn check(state: AppState) {
    let settings = state.settings.with_untracked(|s| s.reminder);
    let today = clock::today();
    let last = storage::load::<Option<DateKey>>(HANDLED_KEY);
    if !reminder::is_time(settings, clock::minutes_now(), today, last) || notify::permission() != notify::Permission::Granted {
        return;
    }
    storage::save(HANDLED_KEY, &Some(today));
    if let Some(m) = current_message(state) {
        leptos::task::spawn_local(async move {
            let _ = notify::show(&m.title, &m.body).await;
        });
    }
}

/// Starts checking: now, and then every minute.
pub fn start(state: AppState) {
    check(state);
    set_interval(move || check(state), Duration::from_secs(60));
}

/// Call after turning reminders on or changing the time: a time that has
/// already passed today starts tomorrow instead of firing right away.
pub fn rearm(state: AppState) {
    let at = state.settings.with_untracked(|s| s.reminder.at);
    let handled = (clock::minutes_now() >= at).then(clock::today);
    storage::save(HANDLED_KEY, &handled);
}
