//! Giving and receiving on the Study page (Phase 56): あげる, くれる and
//! もらう, alone and after a て-form, and a quiz that asks which one fits.

use leptos::prelude::*;
use sabi_core::giving::{self, Question, Scores, VERBS, Verb};
use sabi_core::mixed::Choice;

use crate::components::icon::{Icon, IconName};
use crate::components::keigo_study::Example;
use crate::components::mixed_practice::ChoiceView;
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds};
use crate::services::random::random_below;
use crate::state::use_app_state;

/// Sentences that wait before they are asked again.
const RECENT: usize = 20;

#[component]
pub fn GivingStudy() -> impl IntoView {
    let state = use_app_state();
    let scores = Memo::new(move |_| state.history.with(|h| giving::scores(h)));
    let quizzing = RwSignal::new(false);
    let open = RwSignal::new(None::<&'static str>);
    view! {
        <div class="space-y-5">
            <div class="flex items-center justify-between gap-3">
                <p class="text-sm text-zinc-600 dark:text-dim-300">
                    "Japanese has two verbs for give: あげる goes away from you, くれる comes to you or your family. もらう is to get. After a て-form they say who does something for whom: 手伝ってくれる, to help me."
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
            {move || quizzing.get().then(|| view! { <GivingQuiz scores /> })}
            <ul class="space-y-3">
                {VERBS.iter().map(|verb| view! { <VerbRow verb scores open /> }).collect_view()}
            </ul>
            <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                "The figure beside each verb is how many of your last 5 answers were right. The quiz asks more often for verbs you miss or haven't tried. With someone you look up to, use 差し上げる, くださる and いただく instead (see Keigo)."
            </p>
        </div>
    }
        .into_any()
}

#[component]
fn VerbRow(verb: &'static Verb, scores: Memo<Scores>, open: RwSignal<Option<&'static str>>) -> impl IntoView {
    let id = verb.id;
    let is_open = move || open.get() == Some(id);
    let score = move || {
        scores.with(|s| s.get(id).copied()).map(|s| {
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
                <span class="min-w-0 flex-1 space-y-1">
                    <span class="flex flex-wrap items-baseline gap-x-2">
                        <span class="shrink-0 font-jp text-lg font-bold text-sakura-600 dark:text-sakura-400" lang="ja">{verb.title}</span>
                        <span class="min-w-0 text-sm text-zinc-700 dark:text-dim-200">{verb.meaning}</span>
                    </span>
                    <span class="block font-jp text-xs text-zinc-500 dark:text-dim-400">{verb.pattern}</span>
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
                            <div class="px-4 py-3 border-t border-zinc-100 dark:border-dim-800 space-y-3">
                                <p class="text-sm text-zinc-700 dark:text-dim-200">{verb.rule}</p>
                                <ul class="space-y-3">
                                    {verb.lines().map(|line| view! { <Example full=line.full() english=line.english /> }).collect_view()}
                                </ul>
                            </div>
                        }
                    })
            }}
        </li>
    }
        .into_any()
}

/// Which verb fits the gap. Answers count toward each verb's score, today's
/// reviews and the streak.
#[component]
fn GivingQuiz(scores: Memo<Scores>) -> impl IntoView {
    let state = use_app_state();
    let rounds = Rounds::<Question>::new();
    let question = RwSignal::new(None::<Question>);
    let picked = RwSignal::new(None::<usize>);
    let recent = StoredValue::new(Vec::<&'static str>::new());

    let next = move || {
        picked.set(None);
        let q = rounds
            .planned()
            .or_else(|| recent.with_value(|r| scores.with_untracked(|s| giving::question(s, r, random_below))));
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
        state.record_quiz_event(giving::event_id(q.verb), right);
        rounds.answer(q, right);
    });
    let go_on = Callback::new(move |()| if !rounds.finish() { next() });
    let next_label = Signal::derive(move || rounds.next_label());

    view! {
        <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4" aria-label="Giving and receiving quiz">
            <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400">"Which verb fits?"</p>
            <RoundStatus rounds />
            {move || {
                if rounds.is_playing() {
                    question.get().map(|q| view! { <ChoiceView choice=Choice::giving(q) picked pick next=go_on next_label /> }.into_any())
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
    Missed { text, reading, about: q.line.english.to_owned(), answer: q.options[q.answer].clone(), answer_reading: String::new() }
}
