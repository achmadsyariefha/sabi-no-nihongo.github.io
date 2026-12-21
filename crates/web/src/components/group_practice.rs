//! Practising one kanji group of the Vault (Phase 50): a round of its words'
//! readings, then their meanings, on the Review page's quiz card.

use leptos::ev;
use leptos::prelude::*;
use sabi_core::DailyEntry;
use sabi_core::group_practice::{self, Question};
use sabi_core::quiz::{self, CHOICES, Choice, QuizMode};
use wasm_bindgen::JsCast;

use crate::components::quiz_card::QuizCard;
use crate::components::rounds::{Missed, RoundResults, Rounds};
use crate::services::random::random_below;
use crate::state::use_app_state;

fn missed(q: &Question) -> Missed {
    let asked = if q.mode == QuizMode::Choice { "meaning" } else { "reading" };
    Missed {
        text: q.word.japanese.clone(),
        reading: q.word.reading.clone(),
        about: format!("{} ({asked})", q.word.translation),
        ..Default::default()
    }
}

/// What is asked now, with the meanings to pick from.
type Asked = (Question, Option<Choice>);

#[component]
pub fn GroupPractice(
    kanji: char,
    /// The group's words.
    words: Vec<DailyEntry>,
    on_close: Callback<()>,
) -> impl IntoView {
    let state = use_app_state();
    let words = StoredValue::new(words);
    let rounds = Rounds::<Question>::new();
    let asked = RwSignal::new(None::<Asked>);
    let typed = RwSignal::new(String::new());
    let hints = RwSignal::new(0u8);
    let result = RwSignal::new(None::<bool>);
    let picked = RwSignal::new(None::<usize>);
    let order = RwSignal::new(Vec::<usize>::new());

    let ask = move || {
        typed.set(String::new());
        hints.set(0);
        result.set(None);
        picked.set(None);
        asked.set(rounds.planned().map(|q| {
            let choice = words.with_value(|w| state.entries.with_untracked(|all| group_practice::choices(&q, w, all, random_below)));
            (q, choice)
        }));
    };
    let start = move |again: bool| {
        if again {
            rounds.restart(true);
        } else {
            let plan = words.with_value(|w| {
                state.entries.with_untracked(|all| state.history.with_untracked(|h| group_practice::round(w, all, h, random_below)))
            });
            rounds.play(plan);
        }
        ask();
    };
    start(false);

    let answer = move |right: bool| {
        if result.get_untracked().is_some() {
            return;
        }
        if let Some((q, _)) = asked.get_untracked() {
            state.record_word_practice(&q.word.id, right, q.mode);
            rounds.answer(q, right);
            result.set(Some(right));
        }
    };
    let check = move || {
        let right = asked.with_untracked(|a| a.as_ref().and_then(|(q, _)| typed.with_untracked(|t| quiz::check_reading(&q.word, t))));
        if let Some(right) = right {
            answer(right);
        }
    };
    let pick = move |i: usize| {
        let right = asked.with_untracked(|a| a.as_ref().and_then(|(_, c)| c.as_ref()).filter(|c| i < c.options.len()).map(|c| c.answer == i));
        if let Some(right) = right.filter(|_| result.get_untracked().is_none()) {
            picked.set(Some(i));
            answer(right);
        }
    };
    let next = move || {
        if !rounds.finish() {
            ask();
        }
    };

    // 1–4 pick a meaning, as in Review. Enter moves on: Next has the focus.
    let keys = window_event_listener(ev::keydown, move |e| {
        if state.backup_open.get_untracked() || e.ctrl_key() || e.meta_key() || e.alt_key() || e.repeat() {
            return;
        }
        let typing = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|el| matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT"));
        if let Some(n) = e.key().parse::<usize>().ok().filter(|n| !typing && (1..=CHOICES).contains(n)) {
            pick(n - 1);
        }
    });
    on_cleanup(move || keys.remove());

    let card = move || {
        asked.get().map(|(q, choice)| {
            view! {
                <QuizCard
                    card=q.word
                    mode=q.mode
                    choice
                    fill=None
                    sentence=None
                    order
                    on_check_order=Callback::new(|_| ())
                    typed
                    hints
                    result
                    picked
                    on_check=Callback::new(move |_| check())
                    on_reveal=Callback::new(move |_| answer(false))
                    on_pick=Callback::new(pick)
                    on_next=Callback::new(move |_| next())
                />
            }
        })
    };
    view! {
        <section class="space-y-3" aria-label=format!("Practising {kanji}")>
            <div class="flex items-center justify-between gap-3">
                <h2 class="text-sm font-semibold text-zinc-900 dark:text-white">
                    "Practising " <span class="font-jp text-2xl align-middle" lang="ja">{kanji.to_string()}</span>
                </h2>
                <span class="text-xs text-zinc-500 dark:text-dim-400">{move || rounds.progress()}</span>
                <button
                    type="button"
                    class="shrink-0 px-3 py-1.5 rounded-xl bg-white dark:bg-dim-900 border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-700 dark:text-dim-200 hover:bg-zinc-50 dark:hover:bg-dim-800"
                    on:click=move |_| on_close.run(())
                >
                    "Back to groups"
                </button>
            </div>
            {move || {
                if rounds.is_playing() {
                    card.into_any()
                } else {
                    view! {
                        <div class="rounded-3xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-8">
                            <RoundResults rounds missed on_start=start />
                        </div>
                    }
                        .into_any()
                }
            }}
        </section>
    }
        .into_any()
}
