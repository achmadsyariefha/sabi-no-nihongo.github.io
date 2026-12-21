//! The mistakes notebook on the Study overview (Phase 43): what you got
//! wrong lately, and a round that asks about each again (see
//! `sabi_core::mistakes`).

use leptos::prelude::*;
use leptos::task::spawn_local;
use sabi_core::conjugate;
use sabi_core::mistakes::{self, Mistake, Topic};
use sabi_core::{counting, giving, grammar_quiz, keigo, numbers, similar_kanji};

use crate::components::mixed_practice::{Ask, MixedQuiz};
use crate::services::random::random_below;
use crate::services::{clock, dictionary};
use crate::state::use_app_state;

/// Rows shown before "Show all".
const SHOWN: usize = 6;
/// Most questions in one practice round.
const MOST: usize = 20;

#[component]
pub fn MistakesNotebook() -> impl IntoView {
    let state = use_app_state();
    let list = Memo::new(move |_| state.history.with(|h| mistakes::mistakes(h, clock::now_ms())));
    let all = RwSignal::new(false);
    let practising = RwSignal::new(false);
    let loading = RwSignal::new(false);

    // Questions about the latest mistakes, fresh each round. Word forms are
    // asked about one of your words that has the form.
    let plan = Callback::new(move |()| {
        // A new round once everything was got right: nothing to ask.
        if list.with_untracked(Vec::is_empty) {
            practising.set(false);
        }
        let words = dictionary::loaded().map(|d| state.entries.with_untracked(|e| conjugate::your_words(e, &d))).unwrap_or_default();
        let number_scores = state.history.with_untracked(|h| numbers::scores(h));
        list.with_untracked(|l| {
            l.iter()
                .filter_map(|m| match &m.topic {
                    Topic::Grammar(p) => grammar_quiz::about(p, random_below).map(|q| Ask::Grammar(q.point.id, q.example)),
                    Topic::Form(f) => {
                        let with: Vec<_> = words.iter().filter(|w| w.word.form(*f).is_some()).collect();
                        (!with.is_empty()).then(|| Ask::Form(with[random_below(with.len())].clone(), *f))
                    }
                    Topic::Number(k) => numbers::about(k, &number_scores, random_below).map(Ask::Number),
                    Topic::Pair(p) => Some(Ask::Pair(p.id, random_below(2) == 1)),
                    Topic::Particle(p) => {
                        let ss: Vec<_> = p.sentences().collect();
                        (!ss.is_empty()).then(|| Ask::Particle(ss[random_below(ss.len())].id))
                    }
                    Topic::Sentence(l) => Some(Ask::Sentence(l.id.as_str())),
                    Topic::Giving(v) => giving::about(v, random_below).map(Ask::Giving),
                    Topic::Keigo(w) => keigo::about(w, random_below).map(Ask::Keigo),
                    Topic::Counter(c) => counting::about(c.id, random_below).map(Ask::Counter),
                    Topic::Similar(k) => state.entries.with_untracked(|e| similar_kanji::about(*k, e, random_below)).map(Ask::Similar),
                })
                .take(MOST)
                .collect()
        })
    });
    let open = move |_| {
        if practising.get_untracked() {
            practising.set(false);
            return;
        }
        let needs_dict = list.with_untracked(|l| l.iter().any(|m| matches!(m.topic, Topic::Form(_))));
        if needs_dict && dictionary::loaded().is_none() {
            loading.set(true);
            spawn_local(async move {
                // Without it, word forms are left out of the round.
                let _ = dictionary::load().await;
                loading.set(false);
                practising.set(true);
            });
        } else {
            practising.set(true);
        }
    };

    view! {
        // Stays to the end of a round, so the last answer and the results show.
        <Show when=move || practising.get() || !list.with(Vec::is_empty)>
            <section class="rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 p-4 sm:p-5 space-y-4" aria-label="Mistakes notebook">
                <div class="flex items-center justify-between gap-3">
                    <div class="min-w-0">
                        <h2 class="text-sm font-bold text-zinc-900 dark:text-white">"Mistakes notebook"</h2>
                        <p class="text-xs text-zinc-600 dark:text-dim-300">
                            {move || {
                                let n = list.with(Vec::len);
                                if n == 0 {
                                    return "Nothing left: you got them all right.".to_owned();
                                }
                                format!(
                                    "{n} {} you missed last time, in the last {} days. Get one right and it leaves.",
                                    if n == 1 { "thing" } else { "things" },
                                    mistakes::WINDOW_DAYS,
                                )
                            }}
                        </p>
                    </div>
                    <button
                        type="button"
                        class=move || {
                            format!(
                                "shrink-0 px-4 py-2 rounded-full text-xs font-bold {}",
                                if practising.get() {
                                    "bg-zinc-200 dark:bg-dim-800 text-zinc-700 dark:text-dim-200"
                                } else {
                                    "bg-sakura-500 hover:bg-sakura-600 text-white"
                                },
                            )
                        }
                        disabled=move || loading.get()
                        on:click=open
                    >
                        {move || {
                            if loading.get() {
                                "Loading…"
                            } else if practising.get() {
                                "Stop"
                            } else {
                                "Practise these"
                            }
                        }}
                    </button>
                </div>
                <Show when=move || practising.get()>
                    <MixedQuiz plan=Some(plan) />
                </Show>
                <Show when=move || !practising.get()>
                    <ul class="divide-y divide-zinc-100 dark:divide-dim-800">
                        {move || {
                            let shown = if all.get() { usize::MAX } else { SHOWN };
                            list.get().into_iter().take(shown).map(|m| view! { <MistakeRow m /> }).collect_view()
                        }}
                    </ul>
                    <Show when=move || !all.get() && list.with(|l| l.len() > SHOWN)>
                        <button
                            type="button"
                            class="text-xs font-semibold text-sakura-600 dark:text-sakura-400 hover:underline"
                            on:click=move |_| all.set(true)
                        >
                            {move || format!("Show all {}", list.with(Vec::len))}
                        </button>
                    </Show>
                </Show>
            </section>
        </Show>
    }
}

#[component]
fn MistakeRow(m: Mistake) -> impl IntoView {
    let jp = !matches!(m.topic, Topic::Form(_));
    view! {
        <li class="py-2.5 flex items-start gap-3">
            <span class="mt-0.5 shrink-0 w-20 text-[10px] font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500">
                {m.topic.kind().label()}
            </span>
            <span class="min-w-0 flex-1">
                <span class=if jp { "block font-jp text-sm font-semibold text-zinc-900 dark:text-white" } else { "block text-sm font-semibold text-zinc-900 dark:text-white" } lang=if jp { "ja" } else { "en" }>
                    {m.topic.title()}
                </span>
                <span class="block text-xs text-zinc-500 dark:text-dim-400">{m.topic.note()}</span>
            </span>
            {(m.misses > 1).then(|| view! { <span class="shrink-0 text-xs text-rose-600 dark:text-rose-300">{format!("{}×", m.misses)}</span> })}
        </li>
    }
}
