//! **In context** on Study → Verb pairs (Phase 54): a situation, and
//! ドアが開きました or ドアを開けました to say it with.

use leptos::prelude::*;
use sabi_core::pair_scenes::{self, Question};
use sabi_core::verb_pairs::{self, Scores};

use crate::components::furigana::{RubySentence, sentence_reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds};
use crate::components::verb_pairs_study::VerbLine;
use crate::services::random::random_below;
use crate::services::speech;
use crate::state::use_app_state;

const OPTION: &str = "w-full px-4 py-3 rounded-xl border text-center font-jp text-lg font-medium transition-colors";

/// Answers count for the pair, as in the other quiz.
#[component]
pub fn PairScenes(scores: Memo<Scores>) -> impl IntoView {
    let state = use_app_state();
    // A pair's id, and whether the transitive verb was right.
    let rounds = Rounds::<(&'static str, bool)>::new();
    let question = RwSignal::new(None::<Question>);
    let picked = RwSignal::new(None::<usize>);

    let next = move || {
        let last = question.with_untracked(|q| q.as_ref().map(|q| q.pair.id));
        picked.set(None);
        question.set(match rounds.planned() {
            Some((id, transitive)) => verb_pairs::pair_by_id(id).and_then(|p| pair_scenes::ask(p, transitive, random_below)),
            None => scores.with_untracked(|s| pair_scenes::question(s, last, random_below)),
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
    let pick = Callback::new(pick);
    let go_on = Callback::new(move |()| if !rounds.finish() { next() });
    let next_label = Signal::derive(move || rounds.next_label());

    view! {
        <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4" aria-label="Verb pairs in context">
            <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400">"What do you say?"</p>
            <RoundStatus rounds />
            {move || {
                if rounds.is_playing() {
                    question.get().map(|question| view! { <SceneView question picked pick next=go_on next_label /> }.into_any())
                } else {
                    Some(view! { <RoundResults rounds missed on_start=start /> }.into_any())
                }
            }}
        </section>
    }
        .into_any()
}

/// A situation and the two ways to put it. Also in mixed practice and the
/// mistakes notebook (Phase 57).
#[component]
pub(crate) fn SceneView(
    question: Question,
    picked: RwSignal<Option<usize>>,
    pick: Callback<usize>,
    next: Callback<()>,
    next_label: Signal<&'static str>,
) -> impl IntoView {
    let why = question.why();
    let Question { pair, about, english, options, answer, .. } = question;
    let (text, reading) = options[answer].clone();
    let said = StoredValue::new(text.clone());
    let beside = {
        let (text, reading) = (text.clone(), reading.clone());
        move || sentence_reading_beside(&text, &reading).map(|r| view! { <p class="font-jp text-xs text-zinc-500 dark:text-dim-400" lang="ja">{r}</p> })
    };
    let choices = options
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
                    <button type="button" lang="ja" class=class disabled=move || picked.get().is_some() on:click=move |_| pick.run(i)>
                        <RubySentence text=written reading=kana />
                    </button>
                </li>
            }
        })
        .collect_view();
    view! {
        <p class="max-w-md mx-auto text-center text-base text-zinc-900 dark:text-white">{about}</p>
        <ol class="max-w-md mx-auto space-y-2" aria-label="What do you say?">
            {choices}
        </ol>
        <div aria-live="polite">
            <Show when=move || picked.get().is_some()>
                <div class="space-y-3">
                    <div class="rounded-xl bg-paper dark:bg-dim-800/60 px-4 py-3 space-y-2">
                        <p class="text-sm font-semibold text-zinc-900 dark:text-white">
                            {move || if picked.get() == Some(answer) { "Right." } else { "Not quite." }}
                        </p>
                        <p class="font-jp text-base text-zinc-900 dark:text-white" lang="ja">
                            <RubySentence text=text.clone() reading=reading.clone() />
                        </p>
                        {beside.clone()}
                        <p class="text-sm italic text-zinc-600 dark:text-dim-300">{english}</p>
                        <p class="text-sm text-zinc-700 dark:text-dim-200">{why}</p>
                        <div class="space-y-1">
                            <VerbLine pair transitive=false />
                            <VerbLine pair transitive=true />
                        </div>
                    </div>
                    <div class="flex justify-center gap-2">
                        <button
                            type="button"
                            class="px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold"
                            on:click=move |_| next.run(())
                        >
                            {next_label}
                        </button>
                        <button
                            type="button"
                            class="px-3 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40"
                            aria-label="Listen to the sentence"
                            disabled=!speech::is_supported()
                            on:click=move |_| said.with_value(|s| speech::speak(s, || ()))
                        >
                            <Icon name=IconName::Volume />
                        </button>
                    </div>
                </div>
            </Show>
        </div>
    }
        .into_any()
}

pub(crate) fn missed(&(id, transitive): &(&'static str, bool)) -> Missed {
    let Some(q) = verb_pairs::pair_by_id(id).and_then(|p| pair_scenes::ask(p, transitive, |_| 0)) else { return Missed::default() };
    let [(text, reading), _] = q.options;
    Missed { text, reading, about: q.english.to_owned(), ..Missed::default() }
}
