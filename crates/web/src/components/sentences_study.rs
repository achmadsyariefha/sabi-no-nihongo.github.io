//! Sentence building on the Study page (Phase 45): a sentence from the
//! grammar notes, particles or verb pairs, cut into word pieces to tap back
//! into order, with the English as the clue.

use leptos::prelude::*;
use sabi_core::building::{self, Piece, Question};

use crate::components::furigana::{RubySentence, sentence_reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds};
use crate::services::random::random_below;
use crate::services::speech;
use crate::state::use_app_state;

/// How many sentences to keep from coming up again.
const RECENT: usize = 30;

const PIECE: &str = "px-3 py-2 rounded-xl border font-jp text-lg transition-colors";

#[component]
pub fn SentencesStudy() -> impl IntoView {
    let state = use_app_state();
    let scores = Memo::new(move |_| state.history.with(|h| building::scores(h)));
    // A sentence's id.
    let rounds = Rounds::<&'static str>::new();
    let question = RwSignal::new(None::<Question>);
    // Indexes into the shuffled pieces, in the order tapped.
    let placed = RwSignal::new(Vec::<usize>::new());
    let checked = RwSignal::new(None::<bool>);
    let recent = StoredValue::new(Vec::<&'static str>::new());
    let no_speech = !speech::is_supported();

    let next = move || {
        placed.set(Vec::new());
        checked.set(None);
        let q = match rounds.planned() {
            Some(id) => building::line_by_id(id).map(|l| building::ask(l, random_below)),
            None => recent.with_value(|r| scores.with_untracked(|s| building::question(s, r, random_below))),
        };
        if let Some(q) = &q {
            recent.update_value(|r| {
                r.push(q.line.id.as_str());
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
    let check = move || {
        if checked.get_untracked().is_some() {
            return;
        }
        let Some((line, right)) = question.with_untracked(|q| q.as_ref().map(|q| (q.line, q.is_right(&placed.get_untracked())))) else {
            return;
        };
        checked.set(Some(right));
        rounds.answer(line.id.as_str(), right);
        state.record_build_answer(line, right);
    };

    view! {
        <div class="space-y-5">
            <p class="text-sm text-zinc-600 dark:text-dim-300">
                "Tap the pieces into the right order to make the sentence. They come from the grammar notes, particles and verb pairs, so each one also practises what it was written for."
            </p>
            <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4" aria-label="Sentence building">
                <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400">"Build the sentence"</p>
                <RoundStatus rounds />
                {move || {
                    if !rounds.is_playing() {
                        return Some(view! { <RoundResults rounds missed on_start=start /> }.into_any());
                    }
                    question
                        .get()
                        .map(|q| {
                            let line = q.line;
                            let shuffled = q.shuffled;
                            let count = shuffled.len();
                            let built = {
                                let shuffled = shuffled.clone();
                                move || {
                                    let order = placed.get();
                                    if order.is_empty() {
                                        return view! { <span class="text-sm text-zinc-400 dark:text-dim-500">"Tap the pieces below."</span> }.into_any();
                                    }
                                    let look = match checked.get() {
                                        None => "border-sakura-300 dark:border-sakura-700 bg-sakura-50 dark:bg-sakura-950/40 text-zinc-900 dark:text-white",
                                        Some(true) => "border-matcha-400 bg-matcha-50 dark:bg-matcha-900/40 text-matcha-800 dark:text-matcha-200",
                                        Some(false) => "border-rose-300 bg-rose-50 dark:bg-rose-950/40 text-rose-800 dark:text-rose-200",
                                    };
                                    order
                                        .into_iter()
                                        .enumerate()
                                        .map(|(at, i)| {
                                            let piece = shuffled[i].clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    lang="ja"
                                                    class=format!("{PIECE} {look}")
                                                    aria-label=format!("Take back {}", piece.text())
                                                    disabled=move || checked.get().is_some()
                                                    on:click=move |_| placed.update(|p| {
                                                        p.remove(at);
                                                    })
                                                >
                                                    <PieceText piece=piece.clone() />
                                                </button>
                                            }
                                        })
                                        .collect_view()
                                        .into_any()
                                }
                            };
                            let pool = shuffled
                                .iter()
                                .cloned()
                                .enumerate()
                                .map(|(i, piece)| {
                                    let used = move || placed.with(|p| p.contains(&i));
                                    view! {
                                        <button
                                            type="button"
                                            lang="ja"
                                            class=move || {
                                                let look = if used() {
                                                    "invisible"
                                                } else {
                                                    "border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 text-zinc-800 dark:text-dim-100 hover:bg-zinc-50 dark:hover:bg-dim-800"
                                                };
                                                format!("{PIECE} {look}")
                                            }
                                            disabled=move || used() || checked.get().is_some()
                                            on:click=move |_| placed.update(|p| {
                                                if !p.contains(&i) {
                                                    p.push(i);
                                                }
                                            })
                                        >
                                            <PieceText piece />
                                        </button>
                                    }
                                })
                                .collect_view();
                            let said = line.japanese.clone();
                            let beside = {
                                let text = said.clone();
                                let reading = line.reading.clone();
                                move || sentence_reading_beside(&text, &reading).map(|r| view! { <p class="font-jp text-xs text-zinc-500 dark:text-dim-400" lang="ja">{r}</p> })
                            };
                            view! {
                                <p class="text-center text-lg font-semibold text-zinc-900 dark:text-white">{line.english.clone()}</p>
                                <div class="min-h-16 flex flex-wrap items-end justify-center gap-2 rounded-xl border border-dashed border-zinc-300 dark:border-dim-700 px-3 py-3" aria-label="Your sentence" aria-live="polite">
                                    {built}
                                </div>
                                <div class="flex flex-wrap items-end justify-center gap-2" aria-label="Pieces to place">{pool}</div>
                                <Show when=move || checked.get().is_none()>
                                    <div class="flex justify-center gap-2">
                                        <button
                                            type="button"
                                            class="px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold disabled:opacity-40"
                                            disabled=move || placed.with(|p| p.len() != count)
                                            on:click=move |_| check()
                                        >
                                            "Check"
                                        </button>
                                        <button
                                            type="button"
                                            class="px-4 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40"
                                            disabled=move || placed.with(Vec::is_empty)
                                            on:click=move |_| placed.set(Vec::new())
                                        >
                                            "Clear"
                                        </button>
                                    </div>
                                </Show>
                                <div aria-live="polite">
                                    <Show when=move || checked.get().is_some()>
                                        <div class="space-y-3">
                                            <div class="rounded-xl bg-paper dark:bg-dim-800/60 px-4 py-3 space-y-2">
                                                <p class="text-sm font-semibold text-zinc-900 dark:text-white">
                                                    {move || if checked.get() == Some(true) { "Right." } else { "Not quite. It goes:" }}
                                                </p>
                                                <p class="font-jp text-lg text-zinc-900 dark:text-white" lang="ja">
                                                    <RubySentence text=said.clone() reading=line.reading.clone() />
                                                </p>
                                                {beside.clone()}
                                                <p class="text-xs text-zinc-500 dark:text-dim-400">{line.about.clone()}</p>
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
            <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                "Sentences you get wrong come back sooner, and ones you haven't tried come up before ones you've got right. Pieces that look the same can go either way round."
            </p>
        </div>
    }
}

/// A piece, with furigana above its kanji while furigana is on.
#[component]
fn PieceText(piece: Piece) -> impl IntoView {
    let state = use_app_state();
    move || {
        piece
            .parts
            .iter()
            .cloned()
            .map(|p| match p.ruby.filter(|_| state.furigana()) {
                None => p.text.into_any(),
                Some(r) => view! { <ruby>{p.text}<rp>"("</rp><rt class="text-[10px]">{r}</rt><rp>")"</rp></ruby> }.into_any(),
            })
            .collect_view()
    }
}

fn missed(id: &&'static str) -> Missed {
    let Some(line) = building::line_by_id(id) else { return Missed::default() };
    Missed {
        text: line.japanese.clone(),
        reading: line.reading.clone(),
        about: line.english.clone(),
        answer: String::new(),
        answer_reading: String::new(),
    }
}
