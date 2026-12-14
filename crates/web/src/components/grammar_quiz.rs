//! The grammar quiz (Phase 29): fill the gap in an example sentence, then
//! see the note behind it.

use std::collections::BTreeMap;

use leptos::prelude::*;
use sabi_core::grammar::Point;
use sabi_core::grammar_quiz::{self, Question, Score};

use crate::components::furigana::{RubySentence, sentence_reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds};
use crate::services::random::random_below;
use crate::services::speech;
use crate::state::use_app_state;

const OPTION: &str = "w-full px-4 py-3 rounded-xl border text-center font-jp text-base font-medium transition-colors";

/// Asks one gap at a time from points of the chosen level, weaker points
/// more often. Answers count toward each point's score, today's reviews and
/// the streak.
#[component]
pub fn GrammarQuiz(scores: Memo<BTreeMap<&'static str, Score>>) -> impl IntoView {
    let state = use_app_state();
    let question = RwSignal::new(None::<Question>);
    let picked = RwSignal::new(None::<usize>);
    // A point and which of its examples.
    let rounds = Rounds::<(&'static Point, usize)>::new();
    let no_speech = !speech::is_supported();

    let next = move |level: Option<u8>| {
        let last = question.with_untracked(|q| q.as_ref().map(|q| q.point.id));
        picked.set(None);
        question.set(match rounds.planned() {
            Some((point, example)) => grammar_quiz::again(point, example, random_below),
            None => scores.with_untracked(|s| grammar_quiz::question(s, last, level, random_below)),
        });
    };
    // A first question, and a new round when the level changes.
    let level = Memo::new(move |_| state.grammar_level());
    // `get`, not `track`: a memo that is never read never notices changes.
    Effect::new(move |_| {
        let level = level.get();
        rounds.restart(false);
        next(level);
    });
    let start = move |missed: bool| {
        rounds.restart(missed);
        next(level.get_untracked());
    };
    let pick = move |i: usize| {
        if picked.get_untracked().is_some() {
            return;
        }
        let Some((point, example, answer)) = question.with_untracked(|q| q.as_ref().map(|q| (q.point, q.example, q.answer))) else { return };
        picked.set(Some(i));
        let right = i == answer;
        rounds.answer((point, example), right);
        state.record_grammar_answer(point.id, right);
    };

    view! {
        <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4" aria-label="Grammar quiz">
            <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400">"Fill the gap"</p>
            <RoundStatus rounds />
            {move || {
                if !rounds.is_playing() {
                    return Some(view! { <RoundResults rounds missed on_start=start /> }.into_any());
                }
                question
                    .get()
                    .map(|q| {
                        let Question { point, example, before, after, options, answer } = q;
                        let ex = &point.examples[example];
                        let right = options[answer];
                        let gap = move || if picked.get().is_some() { right } else { "＿＿" };
                        view! {
                            <div class="text-center space-y-1">
                                <p class="font-jp text-2xl text-zinc-900 dark:text-white" lang="ja">
                                    {before}
                                    <span class="px-1 font-bold text-sakura-600 dark:text-sakura-400">{gap}</span>
                                    {after}
                                </p>
                                <p class="text-sm italic text-zinc-600 dark:text-dim-300">{ex.english}</p>
                            </div>
                            <ol class="max-w-md mx-auto grid grid-cols-2 gap-2" aria-label="What fits the gap?">
                                {options
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, text)| {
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
                                                    {text}
                                                </button>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ol>
                            <div aria-live="polite">
                                <Show when=move || picked.get().is_some()>
                                    <div class="space-y-3">
                                        <div class="rounded-xl bg-paper dark:bg-dim-800/60 px-4 py-3 space-y-1">
                                            <p class="text-sm font-semibold text-zinc-900 dark:text-white">
                                                {move || if picked.get() == Some(answer) { "Right. " } else { "Not quite. " }}
                                                <span class="font-jp">{point.title}</span>
                                                {format!(": {}", point.meaning)}
                                            </p>
                                            {move || match sentence_reading_beside(ex.japanese, ex.reading) {
                                                Some(r) => view! { <p class="font-jp text-xs text-zinc-500 dark:text-dim-400" lang="ja">{r}</p> }.into_any(),
                                                None => view! {
                                                    <p class="font-jp text-base text-zinc-900 dark:text-white" lang="ja">
                                                        <RubySentence text=ex.japanese reading=ex.reading />
                                                    </p>
                                                }
                                                .into_any(),
                                            }}
                                            <p class="text-sm text-zinc-700 dark:text-dim-200">{point.explanation}</p>
                                        </div>
                                        <div class="flex justify-center gap-2">
                                            <button
                                                type="button"
                                                class="px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold"
                                                on:click=move |_| if !rounds.finish() { next(level.get_untracked()) }
                                            >
                                                {move || rounds.next_label()}
                                            </button>
                                            <button
                                                type="button"
                                                class="px-3 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40"
                                                aria-label="Listen to the sentence"
                                                disabled=no_speech
                                                on:click=move |_| speech::speak(ex.japanese, || ())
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

fn missed((point, example): &(&'static Point, usize)) -> Missed {
    let ex = &point.examples[*example];
    Missed {
        text: ex.japanese.to_owned(),
        reading: ex.reading.to_owned(),
        about: format!("{}: {}", point.title, point.meaning),
        ..Missed::default()
    }
}
