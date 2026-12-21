//! Verb pairs on the Study page (Phase 38): 開く and 開ける side by side,
//! and quizzes that ask which one fits a sentence or a situation (Phase 54).

use leptos::prelude::*;
use sabi_core::verb_pairs::{self, PAIRS, Pair, Question, Scores};

use crate::components::furigana::{Ruby, RubySentence, sentence_reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::pair_scenes::PairScenes;
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds};
use crate::services::random::random_below;
use crate::services::speech;
use crate::state::use_app_state;

const OPTION: &str = "w-full px-4 py-3 rounded-xl border text-center font-jp text-base font-medium transition-colors";

/// The quizzes on this page.
#[derive(Clone, Copy, PartialEq)]
enum Quiz {
    Verb,
    Context,
}

#[component]
pub fn VerbPairsStudy() -> impl IntoView {
    let state = use_app_state();
    let scores = Memo::new(move |_| state.history.with(|h| verb_pairs::scores(h)));
    let quizzing = RwSignal::new(None::<Quiz>);
    let quiz_button = move |quiz: Quiz, label: &'static str| {
        let on = move || quizzing.get() == Some(quiz);
        view! {
            <button
                type="button"
                class=move || {
                    format!(
                        "px-4 py-2 rounded-full text-xs font-bold {}",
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
            <div class="flex items-center justify-between gap-3">
                <p class="text-sm text-zinc-600 dark:text-dim-300">
                    "Many verbs come in pairs: one for what happens by itself, with が (ドアが開く), and one for what someone does to something, with を (ドアを開ける)."
                </p>
                <div class="shrink-0 flex flex-col gap-2">{quiz_button(Quiz::Verb, "Quiz me")} {quiz_button(Quiz::Context, "In context")}</div>
            </div>
            {move || match quizzing.get() {
                Some(Quiz::Verb) => view! { <PairsQuiz scores /> }.into_any(),
                Some(Quiz::Context) => view! { <PairScenes scores /> }.into_any(),
                None => ().into_any(),
            }}
            <ul class="space-y-3">
                {PAIRS.iter().map(|pair| view! { <PairRow pair scores open /> }).collect_view()}
            </ul>
            <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                "The figure beside each pair is how many of your last 5 answers were right. The quizzes share it and ask more often for pairs you miss or haven't tried."
            </p>
        </div>
    }
}

/// A verb with its particle and meaning.
#[component]
pub(crate) fn VerbLine(pair: &'static Pair, transitive: bool) -> impl IntoView {
    let v = pair.verb(transitive);
    view! {
        <span class="flex items-baseline gap-2 min-w-0">
            <span class="w-5 shrink-0 font-jp text-xs font-bold text-sakura-600 dark:text-sakura-400" lang="ja">
                {v.particle(pair)}
            </span>
            <span class="shrink-0 font-jp font-bold text-zinc-900 dark:text-white" lang="ja">
                <Ruby text=v.written reading=v.kana />
            </span>
            <span class="min-w-0 truncate text-sm text-zinc-600 dark:text-dim-300">{v.meaning}</span>
        </span>
    }
}

#[component]
fn PairRow(pair: &'static Pair, scores: Memo<Scores>, open: RwSignal<Option<&'static str>>) -> impl IntoView {
    let id = pair.id;
    let is_open = move || open.get() == Some(id);
    let score = move || {
        scores.with(|s| s.get(id).copied()).map(|s| {
            let look = if s.is_weak() { "text-rose-600 dark:text-rose-400" } else { "text-matcha-700 dark:text-matcha-300" };
            view! { <span class=format!("shrink-0 text-xs font-semibold {look}")>{format!("{}/{}", s.right, s.total)}</span> }
        })
    };
    let no_speech = !speech::is_supported();
    view! {
        <li class="rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900">
            <button
                type="button"
                class="w-full flex items-center gap-3 px-4 py-3 text-left"
                aria-expanded=move || is_open().to_string()
                on:click=move |_| open.update(|o| *o = if *o == Some(id) { None } else { Some(id) })
            >
                <span class="min-w-0 flex-1 space-y-1">
                    <VerbLine pair transitive=false />
                    <VerbLine pair transitive=true />
                </span>
                {score}
                <span class=move || format!("shrink-0 text-zinc-400 transition-transform {}", if is_open() { "rotate-90" } else { "" })>
                    <Icon name=IconName::ChevronRight />
                </span>
            </button>
            <Show when=is_open>
                <ul class="px-4 py-3 border-t border-zinc-100 dark:border-dim-800 space-y-3">
                    {pair
                        .examples
                        .iter()
                        .map(|ex| {
                            let text = ex.text();
                            let said = text.clone();
                            let beside = {
                                let text = text.clone();
                                move || sentence_reading_beside(&text, ex.reading).map(|r| view! { <span class="block font-jp text-xs text-zinc-500 dark:text-dim-400">{r}</span> })
                            };
                            view! {
                                <li class="flex items-start gap-2">
                                    <span class="min-w-0 flex-1">
                                        <span class="block font-jp text-base text-zinc-900 dark:text-white" lang="ja">
                                            <RubySentence text reading=ex.reading />
                                        </span>
                                        {beside}
                                        <span class="block text-sm text-zinc-600 dark:text-dim-300">{ex.english}</span>
                                    </span>
                                    <button
                                        type="button"
                                        class="shrink-0 p-1.5 rounded-full text-zinc-400 hover:bg-zinc-100 dark:hover:bg-dim-800 disabled:opacity-40"
                                        aria-label="Listen to the sentence"
                                        disabled=no_speech
                                        on:click=move |_| speech::speak(&said, || ())
                                    >
                                        <Icon name=IconName::Volume class="w-3.5 h-3.5" />
                                    </button>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </Show>
        </li>
    }
}

/// Which of a pair fits the gap, weaker pairs more often. Answers count
/// toward each pair's score, today's reviews and the streak.
#[component]
fn PairsQuiz(scores: Memo<Scores>) -> impl IntoView {
    let state = use_app_state();
    // A pair's id, and whether it was the transitive verb's example.
    let rounds = Rounds::<(&'static str, bool)>::new();
    let question = RwSignal::new(None::<Question>);
    let picked = RwSignal::new(None::<usize>);
    let no_speech = !speech::is_supported();

    let next = move || {
        let last = question.with_untracked(|q| q.as_ref().map(|q| q.pair.id));
        picked.set(None);
        question.set(match rounds.planned() {
            Some((id, transitive)) => verb_pairs::pair_by_id(id).and_then(|p| verb_pairs::ask(p, transitive, random_below)),
            None => scores.with_untracked(|s| verb_pairs::question(s, last, random_below)),
        });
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
        let Some((pair, transitive, answer)) = question.with_untracked(|q| q.as_ref().map(|q| (q.pair, q.transitive, q.answer))) else {
            return;
        };
        picked.set(Some(i));
        rounds.answer((pair.id, transitive), i == answer);
        state.record_pair_answer(pair, i == answer);
    };

    view! {
        <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4" aria-label="Verb pairs quiz">
            <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400">"Which verb fits?"</p>
            <RoundStatus rounds />
            {move || {
                if !rounds.is_playing() {
                    return Some(view! { <RoundResults rounds missed on_start=start /> }.into_any());
                }
                question
                    .get()
                    .map(|q| {
                        let ex = q.example();
                        let Question { pair, before, after, options, answer, .. } = q;
                        let right = options[answer].0.clone();
                        let gap = move || if picked.get().is_some() { right.clone() } else { "＿＿".to_owned() };
                        let text = ex.text();
                        let said = text.clone();
                        let beside = {
                            let text = text.clone();
                            move || sentence_reading_beside(&text, ex.reading).map(|r| view! { <p class="font-jp text-xs text-zinc-500 dark:text-dim-400" lang="ja">{r}</p> })
                        };
                        view! {
                            <div class="text-center space-y-1">
                                <p class="font-jp text-2xl text-zinc-900 dark:text-white" lang="ja">
                                    {before}
                                    <span class="px-1 font-bold text-sakura-600 dark:text-sakura-400">{gap}</span>
                                    {after}
                                </p>
                                <p class="text-sm italic text-zinc-600 dark:text-dim-300">{ex.english}</p>
                            </div>
                            <ol class="max-w-md mx-auto grid grid-cols-2 gap-2" aria-label="Which verb fits the gap?">
                                {options
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, (written, kana))| {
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
                                                <button
                                                    type="button"
                                                    lang="ja"
                                                    class=class
                                                    disabled=move || picked.get().is_some()
                                                    on:click=move |_| pick(i)
                                                >
                                                    <span class="block">{written}</span>
                                                    <span class="block text-[11px] font-normal opacity-70">{kana}</span>
                                                </button>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ol>
                            <div aria-live="polite">
                                <Show when=move || picked.get().is_some()>
                                    <div class="space-y-3">
                                        <div class="rounded-xl bg-paper dark:bg-dim-800/60 px-4 py-3 space-y-2">
                                            <p class="text-sm font-semibold text-zinc-900 dark:text-white">
                                                {move || if picked.get() == Some(answer) { "Right." } else { "Not quite." }}
                                            </p>
                                            <p class="font-jp text-base text-zinc-900 dark:text-white" lang="ja">
                                                <RubySentence text=text.clone() reading=ex.reading />
                                            </p>
                                            {beside.clone()}
                                            <div class="space-y-1">
                                                <VerbLine pair transitive=false />
                                                <VerbLine pair transitive=true />
                                            </div>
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
                                                aria-label="Listen to the sentence"
                                                disabled=no_speech
                                                on:click={
                                                    let said = said.clone();
                                                    move |_| speech::speak(&said, || ())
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
                    })
            }}
        </section>
    }
}

fn missed(&(id, transitive): &(&'static str, bool)) -> Missed {
    let Some(pair) = verb_pairs::pair_by_id(id) else { return Missed::default() };
    let ex = &pair.examples[usize::from(transitive)];
    let v = pair.verb(transitive);
    Missed {
        text: ex.text(),
        reading: ex.reading.to_owned(),
        about: ex.english.to_owned(),
        answer: v.written.to_owned(),
        answer_reading: v.kana.to_owned(),
    }
}
