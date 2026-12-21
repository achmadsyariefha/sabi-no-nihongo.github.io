//! **Similar kanji** on Study → Kanji (Phase 52): a word with a kanji left
//! out, and look-alikes to pick from.

use leptos::prelude::*;
use sabi_core::similar_kanji::{self, Question};

use crate::components::furigana::{Ruby, reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds};
use crate::services::random::random_below;
use crate::services::{dictionary, speech};
use crate::state::use_app_state;

/// Kanji that wait before they are asked again.
const RECENT: usize = 40;

#[component]
pub fn SimilarKanji() -> impl IntoView {
    let state = use_app_state();
    let scores = Memo::new(move |_| state.history.with(|h| similar_kanji::scores(h)));
    let rounds = Rounds::<Question>::new();
    let question = RwSignal::new(None::<Question>);
    let picked = RwSignal::new(None::<usize>);
    let recent = StoredValue::new(Vec::<char>::new());

    let next = move || {
        picked.set(None);
        let q = rounds.planned().or_else(|| {
            recent.with_value(|r| {
                state.entries.with_untracked(|e| scores.with_untracked(|s| similar_kanji::question(e, s, r, random_below)))
            })
        });
        if let Some(q) = &q {
            recent.update_value(|r| {
                r.push(q.kanji);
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
                    format!("w-16 h-16 sm:w-20 sm:h-20 rounded-xl border font-jp text-3xl sm:text-4xl transition-colors {look}")
                };
                view! {
                    <li>
                        <button type="button" lang="ja" class=class disabled=move || picked.get().is_some() on:click=move |_| pick(i)>
                            {option.to_string()}
                        </button>
                    </li>
                }
            })
            .collect_view();
        let (kanji, all) = (q.kanji, q.options.clone());
        let (word, reading) = (q.word.clone(), q.reading.clone());
        let said = if reading.is_empty() { word.clone() } else { reading.clone() };
        let beside = {
            let (word, reading) = (word.clone(), reading.clone());
            move || reading_beside(&word, &reading).map(|r| view! { <span class="ml-2 text-sm font-normal text-sakura-600 dark:text-sakura-400">{r}</span> })
        };
        let result = move || {
            picked.get().map(|p| {
                let (word, reading, said) = (word.clone(), reading.clone(), said.clone());
                view! {
                    <div class="space-y-3">
                        <div class="max-w-md mx-auto rounded-xl bg-paper dark:bg-dim-800/60 px-4 py-3 space-y-2">
                            <p class="text-sm font-semibold text-zinc-900 dark:text-white">{if p == answer { "Right." } else { "Not quite." }}</p>
                            <p class="font-jp text-xl font-bold text-zinc-900 dark:text-white" lang="ja">
                                <Ruby text=word reading=reading /> {beside.clone()}
                            </p>
                            <ul class="space-y-2 pt-2 border-t border-black/5 dark:border-white/10" aria-label="The kanji to choose from">
                                {compared(&all, kanji)}
                            </ul>
                        </div>
                        <div class="flex justify-center gap-2">
                            <button
                                type="button"
                                class="px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold"
                                on:click=move |_| if !rounds.finish() { next() }
                            >
                                {rounds.next_label()}
                            </button>
                            <button
                                type="button"
                                class="px-3 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40"
                                aria-label="Listen"
                                disabled=!speech::is_supported()
                                on:click=move |_| speech::say(&said)
                            >
                                <Icon name=IconName::Volume />
                            </button>
                        </div>
                    </div>
                }
                    .into_any()
            })
        };
        view! {
            <div class="text-center space-y-1">
                <p class="font-jp text-4xl font-bold text-zinc-900 dark:text-white" lang="ja">{q.gap()}</p>
                {(!q.reading.is_empty()).then(|| view! { <p class="font-jp text-base text-sakura-600 dark:text-sakura-400" lang="ja">{q.reading.clone()}</p> })}
                <p class="text-sm text-zinc-600 dark:text-dim-300">{q.english.clone()}</p>
                {q.yours.then(|| view! { <p class="text-[11px] text-zinc-400 dark:text-dim-500">"From your words"</p> })}
            </div>
            <ol class="flex flex-wrap justify-center gap-2" aria-label="Which kanji is missing?">
                {options}
            </ol>
            <div aria-live="polite">{result}</div>
        }
            .into_any()
    };

    view! {
        <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4" aria-label="Similar kanji">
            <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400">"Which kanji is missing?"</p>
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

/// The options side by side with their meanings and a word each, to see
/// what sets them apart.
fn compared(options: &[char], answer: char) -> impl IntoView + use<> {
    let list = dictionary::kanji();
    options
        .iter()
        .map(|k| {
            let meaning = list.as_ref().and_then(|l| l.get(*k).map(|k| k.short_meaning())).unwrap_or_default();
            let example = similar_kanji::set_of(*k)
                .and_then(|s| s.iter().find(|f| f.kanji == *k))
                .map(|f| view! { <span class="font-jp text-zinc-700 dark:text-dim-200" lang="ja"><Ruby text=f.word reading=f.reading /></span> });
            let look = if *k == answer { "text-matcha-700 dark:text-matcha-300" } else { "text-zinc-900 dark:text-white" };
            view! {
                <li class="flex items-center gap-3">
                    <span class=format!("w-10 shrink-0 text-center font-jp text-3xl {look}") lang="ja">{k.to_string()}</span>
                    <span class="min-w-0 flex-1 text-xs text-zinc-600 dark:text-dim-300">{meaning}</span>
                    {example}
                </li>
            }
        })
        .collect_view()
}

fn missed(q: &Question) -> Missed {
    Missed { text: q.word.clone(), reading: q.reading.clone(), about: q.english.clone(), ..Missed::default() }
}
