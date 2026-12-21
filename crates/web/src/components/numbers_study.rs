//! Numbers and counters on the Study page (Phase 35): a table of readings for
//! each, and a quiz that shows 三本 or 3,600 and asks how it's read. Picking
//! the right counter (Phase 51) is in `counter_quiz`.

use leptos::prelude::*;
use sabi_core::numbers::{self, Item, Scores};

use crate::components::counter_quiz::CounterQuiz;
use crate::components::icon::{Icon, IconName};
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds, focus_soon};
use crate::services::random::random_below;
use crate::services::speech;
use crate::state::use_app_state;

const INPUT: &str = "border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 text-sm focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800";

/// The quizzes on this page.
#[derive(Clone, Copy, PartialEq)]
enum Quiz {
    Read,
    Counter,
}

#[component]
pub fn NumbersStudy() -> impl IntoView {
    let state = use_app_state();
    let scores = Memo::new(move |_| state.history.with(|h| numbers::scores(h)));
    let quizzing = RwSignal::new(None::<Quiz>);
    let quiz_button = move |quiz: Quiz, label: &'static str| {
        let on = move || quizzing.get() == Some(quiz);
        view! {
            <button
                type="button"
                class=move || {
                    format!(
                        "shrink-0 px-4 py-2 rounded-full text-xs font-bold {}",
                        if on() {
                            "bg-zinc-200 dark:bg-dim-800 text-zinc-700 dark:text-dim-200"
                        } else {
                            "bg-sakura-500 hover:bg-sakura-600 text-white"
                        },
                    )
                }
                on:click=move |_| quizzing.update(|q| *q = if *q == Some(quiz) { None } else { Some(quiz) })
            >
                {move || if on() { "Stop quiz" } else { label }}
            </button>
        }
    };
    let open = RwSignal::new(None::<&'static str>);

    view! {
        <div class="space-y-5">
            <div class="space-y-3">
                <p class="text-sm text-zinc-600 dark:text-dim-300">
                    "How to say numbers, dates, times and counts of things. Tap one to see its readings."
                </p>
                <div class="flex flex-wrap gap-2">
                    {quiz_button(Quiz::Read, "Quiz me")} {quiz_button(Quiz::Counter, "Pick the counter")}
                </div>
            </div>
            {move || match quizzing.get() {
                Some(Quiz::Read) => view! { <NumbersQuiz scores /> }.into_any(),
                Some(Quiz::Counter) => view! { <CounterQuiz /> }.into_any(),
                None => ().into_any(),
            }}
            <ul class="space-y-3">
                {numbers::set_ids().map(|id| view! { <SetRow id scores open /> }).collect_view()}
            </ul>
            <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                "The figure beside each is how many of your last 5 answers were right in Quiz me. Both quizzes ask more often for what you miss or haven't tried."
            </p>
        </div>
    }
}

/// One counter or set of numbers, opening to its readings.
#[component]
fn SetRow(id: &'static str, scores: Memo<Scores>, open: RwSignal<Option<&'static str>>) -> impl IntoView {
    let counter = numbers::counter(id);
    let (sign, about) = match counter {
        Some(c) => (format!("〜{}", c.written), format!("For {}.", c.about)),
        None if id == numbers::TO_100 => ("一二三".to_owned(), "The numbers everything else is built from.".to_owned()),
        None => ("百千万".to_owned(), "Hundreds, thousands and ten thousands, as in prices.".to_owned()),
    };
    let is_open = move || open.get() == Some(id);
    let score = move || {
        scores.with(|s| s.sets.get(id).copied()).map(|s| {
            let look = if s.is_weak() { "text-rose-600 dark:text-rose-400" } else { "text-matcha-700 dark:text-matcha-300" };
            view! { <span class=format!("shrink-0 text-xs font-semibold {look}")>{format!("{}/{}", s.right, s.total)}</span> }
        })
    };
    view! {
        <li class="rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900">
            <button
                type="button"
                class="w-full flex items-center gap-3 px-4 py-3 text-left"
                aria-expanded=move || is_open().to_string()
                on:click=move |_| open.update(|o| *o = if *o == Some(id) { None } else { Some(id) })
            >
                <span class="w-16 shrink-0 font-jp text-lg font-bold text-zinc-900 dark:text-white" lang="ja">{sign}</span>
                <span class="min-w-0 flex-1">
                    <span class="block text-sm font-semibold text-zinc-800 dark:text-dim-100">{numbers::set_title(id)}</span>
                    <span class="block text-xs text-zinc-500 dark:text-dim-400">{about}</span>
                </span>
                {score}
                <span class=move || format!("shrink-0 text-zinc-400 transition-transform {}", if is_open() { "rotate-90" } else { "" })>
                    <Icon name=IconName::ChevronRight />
                </span>
            </button>
            <Show when=is_open>
                <Readings items=counter.map_or_else(|| numbers::samples(id), |c| c.items()) />
            </Show>
        </li>
    }
}

#[component]
fn Readings(items: Vec<Item>) -> impl IntoView {
    let no_speech = !speech::is_supported();
    let marked = items.iter().any(|i| i.is_irregular());
    let rows = items
        .into_iter()
        .map(|i| {
            let readings = i.readings();
            let others = if i.is_plain() { String::new() } else { readings[1..].join("、") };
            let look = if i.is_irregular() { "text-sakura-600 dark:text-sakura-400 font-semibold" } else { "text-zinc-800 dark:text-dim-100" };
            view! {
                <div class="flex items-center gap-2 py-1.5">
                    <dt class="w-20 shrink-0 font-jp text-zinc-900 dark:text-white" lang="ja">
                        {i.written()} {i.is_plain().then(|| view! { <span class="block text-[11px] text-zinc-500 dark:text-dim-400">{i.meaning()}</span> })}
                    </dt>
                    <dd class="min-w-0 flex-1 font-jp text-sm" lang="ja">
                        <span class=look>{readings[0].clone()}</span>
                        {(!others.is_empty()).then(|| view! { <span class="ml-2 text-[11px] text-zinc-500 dark:text-dim-400">{others}</span> })}
                    </dd>
                    <button
                        type="button"
                        class="shrink-0 p-1.5 rounded-full text-zinc-400 hover:bg-zinc-100 dark:hover:bg-dim-800 disabled:opacity-40"
                        aria-label=format!("Listen to {}", i.written())
                        disabled=no_speech
                        on:click=move |_| speech::say(&i.spoken())
                    >
                        <Icon name=IconName::Volume class="w-3.5 h-3.5" />
                    </button>
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="px-4 py-3 border-t border-zinc-100 dark:border-dim-800">
            <dl class="grid sm:grid-cols-2 gap-x-6">{rows}</dl>
            {marked
                .then(|| {
                    view! {
                        <p class="mt-2 text-[11px] text-zinc-400 dark:text-dim-500">
                            <span class="font-semibold text-sakura-600 dark:text-sakura-400">"Pink"</span>
                            " readings change their sound or are words of their own, so learn them by heart."
                        </p>
                    }
                })}
        </div>
    }
}

/// Shows a number or a count to read, typed in kana or romaji, weaker ones
/// more often. Answers count toward today's reviews and the streak.
#[component]
fn NumbersQuiz(scores: Memo<Scores>) -> impl IntoView {
    let state = use_app_state();
    // One set to ask from, or any of them.
    let only = RwSignal::new(None::<&'static str>);
    let asked = RwSignal::new(None::<Item>);
    let typed = RwSignal::new(String::new());
    // Right or wrong, once answered.
    let result = RwSignal::new(None::<bool>);
    let unreadable = RwSignal::new(false);
    let rounds = Rounds::<Item>::new();
    let input = NodeRef::<leptos::html::Input>::new();

    let next = move || {
        let q = rounds
            .planned()
            .or_else(|| scores.with_untracked(|s| numbers::question(only.get_untracked(), s, asked.get_untracked(), random_below)));
        typed.set(String::new());
        result.set(None);
        unreadable.set(false);
        asked.set(q);
    };
    let focus = move || {
        if let Some(i) = input.get_untracked() {
            let _ = i.focus();
        }
    };
    next();
    let start = move |missed: bool| {
        rounds.restart(missed);
        next();
    };
    let finish = move |right: bool| {
        let Some(item) = asked.get_untracked() else { return };
        result.set(Some(right));
        unreadable.set(false);
        rounds.answer(item, right);
        state.record_number_answer(item, right);
    };
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if result.get_untracked().is_some() {
            if !rounds.finish() {
                next();
                focus();
            }
            return;
        }
        match asked.get_untracked().and_then(|i| i.check(&typed.get_untracked())) {
            Some(right) => finish(right),
            None => unreadable.set(typed.with_untracked(|t| !t.trim().is_empty())),
        }
    };
    let choose = move |ev| {
        let value = event_target_value(&ev);
        only.set(numbers::set_ids().find(|id| *id == value));
        start(false);
    };
    let answered = move || result.with(Option::is_some);
    let prompt = move || {
        asked.get().map(|i| {
            view! {
                <div class="text-center space-y-1">
                    <p class="font-jp text-4xl text-zinc-900 dark:text-white" lang="ja">{i.written()}</p>
                    {(!i.is_plain()).then(|| view! { <p class="text-sm text-zinc-600 dark:text-dim-300">{i.meaning()}</p> })}
                </div>
            }
        })
    };
    let verdict = move || {
        if unreadable.get() {
            return Some(view! { <p class="text-zinc-500 dark:text-dim-400">"Type how it's read, in kana or romaji."</p> }.into_any());
        }
        let right = result.get()?;
        let item = asked.get_untracked()?;
        let readings = item.readings();
        let more = if item.is_plain() {
            Some(item.meaning())
        } else {
            (readings.len() > 1).then(|| format!("also {}", readings[1..].join("、")))
        };
        let (look, verdict) =
            if right { ("text-matcha-800 dark:text-matcha-200", "Right: ") } else { ("text-rose-700 dark:text-rose-300", "It's ") };
        Some(
            view! {
                <p class=look>
                    {verdict} <span class="font-jp font-bold text-lg" lang="ja">{readings[0].clone()}</span>
                    <button
                        type="button"
                        class="ml-1 p-1.5 align-middle rounded-full hover:bg-zinc-100 dark:hover:bg-dim-800 disabled:opacity-40"
                        aria-label="Listen"
                        disabled=!speech::is_supported()
                        on:click=move |_| speech::say(&item.spoken())
                    >
                        <Icon name=IconName::Volume class="w-4 h-4" />
                    </button>
                    {more.map(|m| view! { <span class="block font-jp text-xs">{m}</span> })}
                </p>
            }
            .into_any(),
        )
    };

    view! {
        <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4" aria-label="Numbers quiz">
            <select
                class=format!("{INPUT} max-w-full rounded-full px-3 py-1.5 text-zinc-700 dark:text-dim-200")
                aria-label="What to ask"
                on:change=choose
            >
                <option value="">"Everything"</option>
                {numbers::set_ids().map(|id| view! { <option value=id>{numbers::set_title(id)}</option> }).collect_view()}
            </select>
            <RoundStatus rounds />
            <Show when=move || rounds.is_playing() fallback=move || view! { <RoundResults rounds missed on_start=move |m| { start(m); focus_soon(input) } /> }>
                {prompt}
                <form class="max-w-md mx-auto space-y-3" on:submit=submit>
                    <input
                        node_ref=input
                        type="text"
                        class=format!("{INPUT} w-full rounded-xl px-4 py-3 text-center font-jp text-base")
                        placeholder="Type its reading in kana or romaji"
                        aria-label="Your answer"
                        autocomplete="off"
                        autocapitalize="none"
                        spellcheck="false"
                        prop:value=move || typed.get()
                        prop:readOnly=answered
                        on:input=move |ev| {
                            typed.set(event_target_value(&ev));
                            unreadable.set(false);
                        }
                    />
                    <div class="text-center text-sm" aria-live="polite">{verdict}</div>
                    <div class="flex justify-center gap-2">
                        <button type="submit" class="px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold">
                            {move || if answered() { rounds.next_label() } else { "Check" }}
                        </button>
                        <Show when=move || !answered()>
                            <button
                                type="button"
                                class="px-4 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800"
                                on:click=move |_| finish(false)
                            >
                                "Show answer"
                            </button>
                        </Show>
                    </div>
                </form>
            </Show>
        </section>
    }
}

fn missed(item: &Item) -> Missed {
    Missed { text: item.written(), about: item.meaning(), answer: item.readings().swap_remove(0), ..Missed::default() }
}
