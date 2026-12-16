//! Particles on the Study page (Phase 40): what each one does, with
//! example sentences, and a quiz that asks which one fills a gap.

use leptos::prelude::*;
use sabi_core::particles::{self, PARTICLES, Particle, Question, Scores, Sentence};

use crate::components::furigana::{RubySentence, sentence_reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds};
use crate::services::random::random_below;
use crate::services::speech;
use crate::state::use_app_state;

/// How many sentences to keep from coming up again: a 20-question round
/// with weak particles favoured.
const RECENT: usize = 20;

const OPTION: &str = "w-full px-3 py-3 rounded-xl border text-center font-jp text-xl font-bold transition-colors";

#[component]
pub fn ParticlesStudy() -> impl IntoView {
    let state = use_app_state();
    let scores = Memo::new(move |_| state.history.with(|h| particles::scores(h)));
    let quizzing = RwSignal::new(false);
    let open = RwSignal::new(None::<&'static str>);

    view! {
        <div class="space-y-5">
            <div class="flex items-center justify-between gap-3">
                <p class="text-sm text-zinc-600 dark:text-dim-300">
                    "Particles come after a word and show what it does in the sentence: 図書館で, in the library; 本を, the book being read."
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
            <Show when=move || quizzing.get()>
                <ParticlesQuiz scores />
            </Show>
            <ul class="space-y-3">
                {PARTICLES.iter().map(|particle| view! { <ParticleRow particle scores open /> }).collect_view()}
            </ul>
            <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                "The figure beside each particle is how many of your last 5 answers were right. The quiz asks more often for particles you miss or haven't tried. Where two particles both fit, the note says so, and only the other choices are shown."
            </p>
        </div>
    }
}

/// A sentence with furigana, its meaning, and a button to hear it.
#[component]
fn SentenceLine(sentence: &'static Sentence) -> impl IntoView {
    let text = sentence.text();
    let said = text.clone();
    let beside = {
        let text = text.clone();
        move || sentence_reading_beside(&text, sentence.reading).map(|r| view! { <span class="block font-jp text-xs text-zinc-500 dark:text-dim-400">{r}</span> })
    };
    let no_speech = !speech::is_supported();
    view! {
        <li class="flex items-start gap-2">
            <span class="min-w-0 flex-1">
                <span class="block font-jp text-base text-zinc-900 dark:text-white" lang="ja">
                    <RubySentence text reading=sentence.reading />
                </span>
                {beside}
                <span class="block text-sm text-zinc-600 dark:text-dim-300">{sentence.english}</span>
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
}

#[component]
fn ParticleRow(particle: &'static Particle, scores: Memo<Scores>, open: RwSignal<Option<&'static str>>) -> impl IntoView {
    let key = particle.key;
    let is_open = move || open.get() == Some(key);
    let score = move || {
        scores.with(|s| s.get(key).copied()).map(|s| {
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
                on:click=move |_| open.update(|o| *o = if *o == Some(key) { None } else { Some(key) })
            >
                <span class="w-12 shrink-0 text-center font-jp text-2xl font-bold text-sakura-600 dark:text-sakura-400" lang="ja">
                    {particle.kana}
                </span>
                <span class="min-w-0 flex-1 text-sm text-zinc-700 dark:text-dim-200">{particle.uses}</span>
                {score}
                <span class=move || format!("shrink-0 text-zinc-400 transition-transform {}", if is_open() { "rotate-90" } else { "" })>
                    <Icon name=IconName::ChevronRight />
                </span>
            </button>
            <Show when=is_open>
                <ul class="px-4 py-3 border-t border-zinc-100 dark:border-dim-800 space-y-3">
                    {particle.sentences().map(|sentence| view! { <SentenceLine sentence /> }).collect_view()}
                </ul>
            </Show>
        </li>
    }
}

/// Which particle fills the gap, weaker particles more often. Answers count
/// toward each particle's score, today's reviews and the streak.
#[component]
fn ParticlesQuiz(scores: Memo<Scores>) -> impl IntoView {
    let state = use_app_state();
    // A sentence's id.
    let rounds = Rounds::<&'static str>::new();
    let question = RwSignal::new(None::<Question>);
    let picked = RwSignal::new(None::<usize>);
    // Sentences asked lately, newest last, so a round doesn't repeat one.
    let recent = StoredValue::new(Vec::<&'static str>::new());
    let no_speech = !speech::is_supported();

    let next = move || {
        picked.set(None);
        let q = match rounds.planned() {
            Some(id) => particles::sentence_by_id(id).and_then(|s| particles::ask(s, random_below)),
            None => recent.with_value(|r| scores.with_untracked(|s| particles::question(s, r, random_below))),
        };
        if let Some(q) = &q {
            recent.update_value(|r| {
                r.push(q.sentence.id);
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
        let Some((sentence, particle, answer)) = question.with_untracked(|q| q.as_ref().map(|q| (q.sentence, q.particle(), q.answer)))
        else {
            return;
        };
        picked.set(Some(i));
        rounds.answer(sentence.id, i == answer);
        state.record_particle_answer(particle, i == answer);
    };

    view! {
        <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4" aria-label="Particles quiz">
            <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400">"Which particle fits?"</p>
            <RoundStatus rounds />
            {move || {
                if !rounds.is_playing() {
                    return Some(view! { <RoundResults rounds missed on_start=start /> }.into_any());
                }
                question
                    .get()
                    .map(|q| {
                        let particle = q.particle();
                        let Question { sentence, before, after, options, answer } = q;
                        let gap = move || if picked.get().is_some() { options[answer] } else { "＿" };
                        let said = sentence.text();
                        let beside = {
                            let text = said.clone();
                            move || sentence_reading_beside(&text, sentence.reading).map(|r| view! { <p class="font-jp text-xs text-zinc-500 dark:text-dim-400" lang="ja">{r}</p> })
                        };
                        view! {
                            <div class="text-center space-y-1">
                                <p class="font-jp text-2xl text-zinc-900 dark:text-white" lang="ja">
                                    {before}
                                    <span class="px-1 font-bold text-sakura-600 dark:text-sakura-400">{gap}</span>
                                    {after}
                                </p>
                                <p class="text-sm italic text-zinc-600 dark:text-dim-300">{sentence.english}</p>
                            </div>
                            <ol class="max-w-md mx-auto grid grid-cols-4 gap-2" aria-label="Which particle fits the gap?">
                                {options
                                    .into_iter()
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
                                                <button
                                                    type="button"
                                                    lang="ja"
                                                    class=class
                                                    disabled=move || picked.get().is_some()
                                                    on:click=move |_| pick(i)
                                                >
                                                    {option}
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
                                                <RubySentence text=said.clone() reading=sentence.reading />
                                            </p>
                                            {beside.clone()}
                                            <p class="text-sm text-zinc-700 dark:text-dim-200">{sentence.why}</p>
                                            <p class="text-xs text-zinc-500 dark:text-dim-400">
                                                <span class="font-jp font-bold" lang="ja">{particle.kana}</span>
                                                ": "
                                                {particle.uses}
                                            </p>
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

fn missed(id: &&'static str) -> Missed {
    let Some(sentence) = particles::sentence_by_id(id) else { return Missed::default() };
    let kana = sentence.particle().map(|p| p.kana).unwrap_or_default();
    Missed {
        text: sentence.text(),
        reading: sentence.reading.to_owned(),
        about: sentence.english.to_owned(),
        answer: kana.to_owned(),
        // Kana already; a reading would only repeat it.
        answer_reading: String::new(),
    }
}
