//! Keigo on the Study page (Phase 55): respectful and humble verbs side by
//! side, and a quiz that asks which one fits who a sentence is about.

use leptos::prelude::*;
use sabi_core::keigo::{self, Question, Scores, Side, WORDS, Word};
use sabi_core::mixed::Choice;

use crate::components::furigana::{Ruby, RubySentence, sentence_reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::mixed_practice::ChoiceView;
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds};
use crate::services::random::random_below;
use crate::services::speech;
use crate::state::use_app_state;

/// Sentences that wait before they are asked again.
const RECENT: usize = 20;

#[component]
pub fn KeigoStudy() -> impl IntoView {
    let state = use_app_state();
    let scores = Memo::new(move |_| state.history.with(|h| keigo::scores(h)));
    let quizzing = RwSignal::new(false);
    let open = RwSignal::new(None::<&'static str>);
    view! {
        <div class="space-y-5">
            <div class="flex items-center justify-between gap-3">
                <p class="text-sm text-zinc-600 dark:text-dim-300">
                    "In polite speech some verbs change. Use the respectful one for what someone you look up to does (先生が召し上がる), and the humble one for what you or your own side does (私がいただく)."
                </p>
                <button
                    type="button"
                    class=move || {
                        format!(
                            "shrink-0 px-4 py-2 rounded-full text-xs font-bold {}",
                            if quizzing.get() {
                                "bg-zinc-200 dark:bg-dim-800 text-zinc-700 dark:text-dim-200"
                            } else {
                                "bg-sakura-500 hover:bg-sakura-600 text-white"
                            },
                        )
                    }
                    on:click=move |_| quizzing.update(|q| *q = !*q)
                >
                    {move || if quizzing.get() { "Stop quiz" } else { "Quiz me" }}
                </button>
            </div>
            {move || quizzing.get().then(|| view! { <KeigoQuiz scores /> })}
            <ul class="space-y-3">
                {WORDS.iter().map(|word| view! { <WordRow word scores open /> }).collect_view()}
            </ul>
            <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                "Your own side includes your family and, when you speak to a customer, your colleagues. The figure beside each word is how many of your last 5 answers were right. The quiz asks more often for words you miss or haven't tried."
            </p>
        </div>
    }
        .into_any()
}

#[component]
fn WordRow(word: &'static Word, scores: Memo<Scores>, open: RwSignal<Option<&'static str>>) -> impl IntoView {
    let id = word.id;
    let is_open = move || open.get() == Some(id);
    let score = move || {
        scores.with(|s| s.get(id).copied()).map(|s| {
            let look = if s.is_weak() { "text-rose-600 dark:text-rose-400" } else { "text-matcha-700 dark:text-matcha-300" };
            view! { <span class=format!("shrink-0 text-xs font-semibold {look}")>{format!("{}/{}", s.right, s.total)}</span> }
        })
    };
    let side = |side: Side| {
        let v = word.verb(side);
        view! {
            <span class="flex items-baseline gap-2">
                <span class="w-20 shrink-0 text-[11px] text-zinc-500 dark:text-dim-400">{side.label()}</span>
                <span class="min-w-0 font-jp font-bold text-sakura-600 dark:text-sakura-400" lang="ja">
                    <Ruby text=v.written reading=v.kana />
                </span>
            </span>
        }
    };
    view! {
        <li class="rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900">
            <button
                type="button"
                class="w-full flex items-center gap-3 px-4 py-3 text-left"
                aria-expanded=move || is_open().to_string()
                on:click=move |_| open.update(|o| *o = if *o == Some(id) { None } else { Some(id) })
            >
                <span class="min-w-0 flex-1 space-y-1">
                    <span class="flex items-baseline gap-2">
                        <span class="shrink-0 font-jp font-bold text-zinc-900 dark:text-white" lang="ja">
                            <Ruby text=word.plain.0 reading=word.plain.1 />
                        </span>
                        <span class="min-w-0 text-sm text-zinc-600 dark:text-dim-300">{word.meaning}</span>
                    </span>
                    {side(Side::Respectful)}
                    {side(Side::Humble)}
                </span>
                {score}
                <span class=move || format!("shrink-0 text-zinc-400 transition-transform {}", if is_open() { "rotate-90" } else { "" })>
                    <Icon name=IconName::ChevronRight />
                </span>
            </button>
            {move || {
                is_open()
                    .then(|| {
                        view! {
                            <ul class="px-4 py-3 border-t border-zinc-100 dark:border-dim-800 space-y-3">
                                {word.lines().map(|line| view! { <Example full=line.full() english=line.english /> }).collect_view()}
                            </ul>
                        }
                    })
            }}
        </li>
    }
        .into_any()
}

/// An example sentence, given with its reading. Also on the giving page
/// (Phase 56).
#[component]
pub(crate) fn Example(full: (String, String), english: &'static str) -> impl IntoView {
    let (text, reading) = full;
    let said = text.clone();
    let beside = {
        let (text, reading) = (text.clone(), reading.clone());
        move || sentence_reading_beside(&text, &reading).map(|r| view! { <span class="block font-jp text-xs text-zinc-500 dark:text-dim-400" lang="ja">{r}</span> })
    };
    view! {
        <li class="flex items-start gap-2">
            <span class="min-w-0 flex-1">
                <span class="block font-jp text-base text-zinc-900 dark:text-white" lang="ja">
                    <RubySentence text reading />
                </span>
                {beside}
                <span class="block text-sm text-zinc-600 dark:text-dim-300">{english}</span>
            </span>
            <button
                type="button"
                class="shrink-0 p-1.5 rounded-full text-zinc-400 hover:bg-zinc-100 dark:hover:bg-dim-800 disabled:opacity-40"
                aria-label="Listen to the sentence"
                disabled=!speech::is_supported()
                on:click=move |_| speech::speak(&said, || ())
            >
                <Icon name=IconName::Volume class="w-3.5 h-3.5" />
            </button>
        </li>
    }
        .into_any()
}

/// Which verb fits the gap. Answers count toward each word's score, today's
/// reviews and the streak.
#[component]
fn KeigoQuiz(scores: Memo<Scores>) -> impl IntoView {
    let state = use_app_state();
    let rounds = Rounds::<Question>::new();
    let question = RwSignal::new(None::<Question>);
    let picked = RwSignal::new(None::<usize>);
    let recent = StoredValue::new(Vec::<&'static str>::new());

    let next = move || {
        picked.set(None);
        let q = rounds
            .planned()
            .or_else(|| recent.with_value(|r| scores.with_untracked(|s| keigo::question(s, r, random_below))));
        if let Some(q) = &q {
            recent.update_value(|r| {
                r.push(q.line.key());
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
    let pick = Callback::new(move |i: usize| {
        if picked.get_untracked().is_some() {
            return;
        }
        let Some(q) = question.get_untracked() else { return };
        let right = i == q.answer;
        picked.set(Some(i));
        state.record_quiz_event(keigo::event_id(q.word), right);
        rounds.answer(q, right);
    });
    let go_on = Callback::new(move |()| if !rounds.finish() { next() });
    let next_label = Signal::derive(move || rounds.next_label());

    view! {
        <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4" aria-label="Keigo quiz">
            <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400">"Which verb fits?"</p>
            <RoundStatus rounds />
            {move || {
                if rounds.is_playing() {
                    question.get().map(|q| view! { <ChoiceView choice=Choice::keigo(q) picked pick next=go_on next_label /> }.into_any())
                } else {
                    Some(view! { <RoundResults rounds missed on_start=start /> }.into_any())
                }
            }}
        </section>
    }
        .into_any()
}

fn missed(q: &Question) -> Missed {
    let (text, reading) = q.line.full();
    let (answer, reading_of) = q.options[q.answer].clone();
    // Kana says how it is read already.
    let answer_reading = if answer == reading_of { String::new() } else { reading_of };
    Missed { text, reading, about: q.line.english.to_owned(), answer, answer_reading }
}
