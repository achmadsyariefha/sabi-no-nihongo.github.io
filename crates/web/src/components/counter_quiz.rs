//! **Pick the counter** on Study → Numbers (Phase 51): three pencils, and
//! 三本, 三枚, 三匹 or 三冊 to choose from.

use leptos::prelude::*;
use sabi_core::counting::{self, Question};
use sabi_core::numbers;

use crate::components::furigana::{Ruby, RubySentence, sentence_reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds};
use crate::services::random::random_below;
use crate::services::speech;
use crate::state::use_app_state;

const OPTION: &str = "w-full rounded-xl border px-3 py-3 font-jp text-xl font-bold transition-colors";

/// Things that wait before they are asked again.
const RECENT: usize = 30;

#[component]
pub fn CounterQuiz() -> impl IntoView {
    let state = use_app_state();
    let scores = Memo::new(move |_| state.history.with(|h| counting::scores(h)));
    let rounds = Rounds::<Question>::new();
    let question = RwSignal::new(None::<Question>);
    let picked = RwSignal::new(None::<usize>);
    let recent = StoredValue::new(Vec::<&'static str>::new());

    let next = move || {
        picked.set(None);
        let q = rounds
            .planned()
            .or_else(|| recent.with_value(|r| scores.with_untracked(|s| counting::question(s, r, random_below))));
        if let Some(q) = &q {
            recent.update_value(|r| {
                r.push(q.thing.written);
                if r.len() > RECENT {
                    r.remove(0);
                }
            });
        }
        question.set(q);
    };
    next();
    let start = move |missed: bool| {
        rounds.restart(missed);
        next();
    };
    let pick = move |i: usize| {
        if picked.get_untracked().is_some() {
            return;
        }
        let Some(q) = question.get_untracked() else { return };
        let right = i == q.answer;
        picked.set(Some(i));
        state.record_quiz_event(q.event_id(), right);
        rounds.answer(q, right);
    };
    let show = move |q: Question| {
        let answer = q.answer;
        let right = q.right();
        let (text, reading) = (q.text(), q.reading());
        let said = format!("{}が{}", q.thing.written, right.spoken());
        let counter = numbers::counter(q.thing.counter).map(|c| (c.written, c.about));
        let beside = {
            let (text, reading) = (text.clone(), reading.clone());
            move || sentence_reading_beside(&text, &reading).map(|r| view! { <p class="font-jp text-xs text-zinc-500 dark:text-dim-400" lang="ja">{r}</p> })
        };
        let options = q
            .options
            .iter()
            .enumerate()
            .map(|(i, option)| {
                let class = move || {
                    let look = match picked.get() {
                        None => "border-zinc-200 dark:border-dim-700 text-zinc-800 dark:text-dim-100 hover:bg-zinc-50 dark:hover:bg-dim-800",
                        Some(_) if i == answer => "border-matcha-400 bg-matcha-50 dark:bg-matcha-900/40 text-matcha-800 dark:text-matcha-200",
                        Some(p) if p == i => "border-rose-300 bg-rose-50 dark:bg-rose-950/40 text-rose-800 dark:text-rose-200",
                        _ => "border-zinc-200 dark:border-dim-800 text-zinc-400 dark:text-dim-500",
                    };
                    format!("{OPTION} {look}")
                };
                view! {
                    <li>
                        <button type="button" lang="ja" class=class disabled=move || picked.get().is_some() on:click=move |_| pick(i)>
                            <Ruby text=option.written() reading=option.readings().swap_remove(0) />
                        </button>
                    </li>
                }
            })
            .collect_view();
        view! {
            <div class="text-center space-y-1">
                <p class="text-lg font-semibold text-zinc-900 dark:text-white">{q.english()}</p>
                <p class="font-jp text-2xl text-zinc-900 dark:text-white" lang="ja">
                    <Ruby text=q.thing.written reading=q.thing.reading />
                    "が"
                    <span class="px-1 font-bold text-sakura-600 dark:text-sakura-400">"＿"</span>
                </p>
            </div>
            <ol class="max-w-md mx-auto grid grid-cols-2 gap-2" aria-label="Which count is right?">
                {options}
            </ol>
            <div aria-live="polite">
                <Show when=move || picked.get().is_some()>
                    <div class="space-y-3">
                        <div class="max-w-md mx-auto rounded-xl bg-paper dark:bg-dim-800/60 px-4 py-3 space-y-1">
                            <p class="text-sm font-semibold text-zinc-900 dark:text-white">
                                {move || if picked.get() == Some(answer) { "Right." } else { "Not quite." }}
                            </p>
                            <p class="font-jp text-lg text-zinc-900 dark:text-white" lang="ja">
                                <RubySentence text=text.clone() reading=reading.clone() />
                            </p>
                            {beside.clone()}
                            {counter
                                .map(|(written, about)| {
                                    view! {
                                        <p class="text-xs text-zinc-500 dark:text-dim-400">
                                            <span class="font-jp font-bold" lang="ja">{format!("〜{written}")}</span>
                                            {format!(" is for {about}.")}
                                        </p>
                                    }
                                })}
                        </div>
                        <div class="flex justify-center gap-2">
                            <button
                                type="button"
                                class="px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold"
                                on:click=move |_| if !rounds.finish() { next() }
                            >
                                {move || rounds.next_label()}
                            </button>
                            <button
                                type="button"
                                class="px-3 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40"
                                aria-label="Listen"
                                disabled=!speech::is_supported()
                                on:click={
                                    let said = said.clone();
                                    move |_| speech::say(&said)
                                }
                            >
                                <Icon name=IconName::Volume />
                            </button>
                        </div>
                    </div>
                </Show>
            </div>
        }
            .into_any()
    };

    view! {
        <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4" aria-label="Pick the counter">
            <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400">"Pick the counter"</p>
            <RoundStatus rounds />
            {move || {
                if rounds.is_playing() {
                    question.get().map(show)
                } else {
                    Some(view! { <RoundResults rounds missed on_start=start /> }.into_any())
                }
            }}
        </section>
    }
        .into_any()
}

fn missed(q: &Question) -> Missed {
    Missed { text: q.text(), reading: q.reading(), about: q.english(), ..Missed::default() }
}
