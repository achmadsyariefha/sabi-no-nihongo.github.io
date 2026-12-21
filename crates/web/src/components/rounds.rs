//! Rounds in the study quizzes: how many questions, how it's going, and
//! the results with what was missed.

use leptos::html::{Button, Input};
use leptos::prelude::*;
use sabi_core::rounds::Round;
use sabi_core::settings::RoundLength;

use crate::components::furigana::{RubySentence, sentence_reading_beside};
use crate::state::{AppState, use_app_state};

/// A quiz's round, shared by the quiz and its results.
pub struct Rounds<Q: 'static> {
    state: AppState,
    round: RwSignal<Round<Q>>,
    /// The results are showing.
    over: RwSignal<bool>,
}

impl<Q> Clone for Rounds<Q> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Q> Copy for Rounds<Q> {}

impl<Q: Clone + PartialEq + Send + Sync + 'static> Rounds<Q> {
    pub fn new() -> Self {
        Self { state: use_app_state(), round: RwSignal::new(Round::default()), over: RwSignal::new(false) }
    }

    pub fn answer(self, question: Q, right: bool) {
        self.round.update(|r| r.answer(question, right));
    }

    /// Shows the results if the last question was answered. Call before
    /// asking the next; `true` means don't.
    pub fn finish(self) -> bool {
        let over = self.is_last();
        self.over.set(over);
        over
    }

    /// What to ask next when going over missed questions.
    pub fn planned(self) -> Option<Q> {
        self.round.with_untracked(|r| r.planned().cloned())
    }

    /// A new round, of what was missed or of anything.
    pub fn restart(self, missed: bool) {
        self.round.update(|r| *r = if missed { r.of_missed() } else { Round::default() });
        self.over.set(false);
    }

    /// A new round of just these questions.
    pub fn play(self, questions: Vec<Q>) {
        self.round.set(Round::of(questions));
        self.over.set(false);
    }

    pub fn is_playing(self) -> bool {
        !self.over.get()
    }

    /// For the button after an answer.
    pub fn next_label(self) -> &'static str {
        if self.is_last() { "See results" } else { "Next" }
    }

    /// How the round is going, e.g. `3 of 10 done · 2 right`.
    pub fn progress(self) -> String {
        let chosen = self.state.round_length().count();
        self.round.with(|r| match r.size(chosen) {
            Some(n) => format!("{} of {n} done · {} right", r.answered, r.right),
            None => format!("{} of {} right", r.right, r.answered),
        })
    }

    fn is_last(self) -> bool {
        let chosen = self.state.round_length().count();
        self.round.with(|r| r.is_over(chosen))
    }
}

/// Focuses a quiz's answer box once it's on the page again.
pub fn focus_soon(input: NodeRef<Input>) {
    request_animation_frame(move || {
        if let Some(i) = input.try_get_untracked().flatten() {
            let _ = i.focus();
        }
    });
}

/// Chooses the length and says how the round is going.
#[component]
pub fn RoundStatus<Q: Clone + PartialEq + Send + Sync + 'static>(rounds: Rounds<Q>) -> impl IntoView {
    let state = use_app_state();
    let options = move || {
        let now = state.round_length();
        let mut all = RoundLength::ALL.to_vec();
        if !all.contains(&now) {
            all.push(now);
        }
        all.into_iter().map(|l| view! { <option value=l.0.to_string() selected=l == now>{l.label()}</option> }).collect_view()
    };
    view! {
        <div class="flex items-center justify-between gap-2 text-xs text-zinc-400">
            <select
                aria-label="Questions in a round"
                class="rounded-lg border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-950 px-2 py-1 text-zinc-600 dark:text-dim-300"
                on:change=move |ev| {
                    if let Ok(n) = event_target_value(&ev).parse() {
                        state.set_round_length(RoundLength(n));
                    }
                }
            >
                {options}
            </select>
            <span>{move || rounds.progress()}</span>
        </div>
    }
}

/// How a missed question is listed.
#[derive(Default)]
pub struct Missed {
    pub text: String,
    pub reading: String,
    /// What it means, or what was asked of it.
    pub about: String,
    /// The right answer and its reading, if `text` isn't it.
    pub answer: String,
    pub answer_reading: String,
}

/// The score, what was missed, and what to do next. `on_start` is told
/// whether to go over the missed ones.
#[component]
pub fn RoundResults<Q: Clone + PartialEq + Send + Sync + 'static>(
    rounds: Rounds<Q>,
    missed: fn(&Q) -> Missed,
    #[prop(into)] on_start: Callback<bool>,
) -> impl IntoView {
    let (right, answered, list) = rounds.round.with_untracked(|r| (r.right, r.answered, r.missed.iter().map(missed).collect::<Vec<_>>()));
    let count = list.len();
    let first = NodeRef::<Button>::new();
    // So Enter goes on, as it does between questions.
    Effect::new(move |_| {
        if let Some(b) = first.get() {
            let _ = b.focus();
        }
    });
    const MAIN: &str = "px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold";
    const SIDE: &str = "px-4 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800";
    let japanese = |text: String, reading: String| {
        let beside = {
            let (text, reading) = (text.clone(), reading.clone());
            move || sentence_reading_beside(&text, &reading).map(|r| view! { <span class="ml-2 text-xs font-normal">{r}</span> })
        };
        view! { <RubySentence text reading /> {beside} }
    };
    view! {
        <div class="space-y-4">
            <div class="text-center" role="status">
                <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500">"Round done"</p>
                <p class="mt-1 text-3xl font-bold text-zinc-900 dark:text-white">{format!("{right} of {answered} right")}</p>
            </div>
            <div class="flex flex-wrap justify-center gap-2">
                {if count > 0 {
                    view! {
                        <button type="button" node_ref=first class=MAIN on:click=move |_| on_start.run(true)>
                            {if count == 1 { "Practise the one you missed".to_owned() } else { format!("Practise the {count} you missed") }}
                        </button>
                        <button type="button" class=SIDE on:click=move |_| on_start.run(false)>
                            "New round"
                        </button>
                    }
                        .into_any()
                } else {
                    view! {
                        <button type="button" node_ref=first class=MAIN on:click=move |_| on_start.run(false)>
                            "New round"
                        </button>
                    }
                        .into_any()
                }}
            </div>
            {(count > 0)
                .then(|| {
                    view! {
                        <div class="max-w-md mx-auto">
                            <p class="text-xs font-semibold text-zinc-500 dark:text-dim-400">"What you missed"</p>
                            <ul class="mt-1 divide-y divide-zinc-100 dark:divide-dim-800">
                                {list
                                    .into_iter()
                                    .map(|m| {
                                        // A sentence and its meaning get a line each.
                                        let about = if m.text.chars().count() > 8 { "block" } else { "" };
                                        let answer = (!m.answer.is_empty())
                                            .then(|| {
                                                view! {
                                                    <p class="font-jp text-base font-bold text-matcha-800 dark:text-matcha-200" lang="ja">
                                                        {japanese(m.answer, m.answer_reading)}
                                                    </p>
                                                }
                                            });
                                        view! {
                                            <li class="py-2">
                                                <p class="text-sm text-zinc-600 dark:text-dim-300">
                                                    <span class="mr-2 font-jp text-base font-semibold text-zinc-900 dark:text-white" lang="ja">
                                                        {japanese(m.text, m.reading)}
                                                    </span>
                                                    <span class=about>{m.about}</span>
                                                </p>
                                                {answer}
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        </div>
                    }
                })}
        </div>
    }
}
