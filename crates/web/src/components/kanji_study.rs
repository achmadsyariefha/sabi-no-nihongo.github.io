//! The kanji in your saved words (Phase 17): details for each, the words
//! that use it, and a quick quiz on meanings and readings.

use leptos::prelude::*;
use leptos::task::spawn_local;
use sabi_core::kanji::{self, Kanji, KanjiAsk, KanjiQuestion, YourKanji};

use crate::services::dictionary;
use crate::state::use_app_state;

const OPTION: &str = "w-full text-left px-4 py-3 rounded-xl border text-sm font-medium transition-colors";

/// A number in `0..n`.
fn random_below(n: usize) -> usize {
    (js_sys::Math::random() * n as f64) as usize % n
}

#[derive(Clone, PartialEq)]
enum Load {
    Loading,
    Ready,
    Failed(String),
}

#[component]
pub fn KanjiStudy() -> impl IntoView {
    let state = use_app_state();
    let load = RwSignal::new(if dictionary::kanji().is_some() { Load::Ready } else { Load::Loading });
    if load.get_untracked() == Load::Loading {
        spawn_local(async move {
            load.set(match dictionary::load().await {
                Ok(_) if dictionary::kanji().is_some() => Load::Ready,
                Ok(_) => Load::Failed("The kanji list couldn't be loaded.".into()),
                Err(e) => Load::Failed(e),
            });
        });
    }
    let yours = Memo::new(move |_| {
        if load.with(|l| *l != Load::Ready) {
            return Vec::new();
        }
        let Some(list) = dictionary::kanji() else { return Vec::new() };
        state.entries.with(|e| kanji::your_kanji(e, &list))
    });
    let selected = RwSignal::new(None::<char>);
    let quizzing = RwSignal::new(false);

    let grid = move || {
        yours
            .get()
            .into_iter()
            .map(|y| {
                let c = y.kanji.literal;
                let n = y.words.len();
                let on = move || selected.get() == Some(c);
                view! {
                    <button
                        type="button"
                        class=move || {
                            format!(
                                "relative aspect-square rounded-2xl border flex flex-col items-center justify-center transition-colors {}",
                                if on() {
                                    "border-sakura-400 bg-sakura-50/70 dark:bg-sakura-950/30"
                                } else {
                                    "border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 hover:border-zinc-400"
                                },
                            )
                        }
                        aria-pressed=move || on().to_string()
                        aria-label=format!("{c}, in {n} of your words")
                        on:click=move |_| {
                            quizzing.set(false);
                            selected.set(if selected.get_untracked() == Some(c) { None } else { Some(c) });
                        }
                    >
                        <span class="font-jp text-3xl text-zinc-900 dark:text-white" lang="ja">{c.to_string()}</span>
                        <span class="absolute top-1 right-1.5 text-[10px] font-bold text-zinc-400 dark:text-dim-500">{n}</span>
                    </button>
                }
            })
            .collect_view()
    };

    let details = move || {
        let c = selected.get()?;
        let y = yours.with(|ys| ys.iter().find(|y| y.kanji.literal == c).cloned())?;
        Some(view! { <KanjiDetails yours=y /> })
    };

    view! {
        {move || match load.get() {
            Load::Loading => view! { <p class="py-12 text-center text-sm text-zinc-500 dark:text-dim-400">"Loading the kanji list…"</p> }.into_any(),
            Load::Failed(e) => view! { <p class="py-12 text-center text-sm text-sakura-600 dark:text-sakura-400">{e}</p> }.into_any(),
            Load::Ready if yours.with(Vec::is_empty) => view! {
                <p class="py-12 text-center text-sm text-zinc-500 dark:text-dim-400">
                    "No kanji yet. Words you save that are written with kanji show up here."
                </p>
            }
            .into_any(),
            Load::Ready => view! {
                <div class="space-y-4">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <p class="text-sm text-zinc-600 dark:text-dim-300">
                            {move || yours.with(Vec::len)} " kanji in your words. Tap one for details."
                        </p>
                        <button
                            type="button"
                            class=move || {
                                format!(
                                    "px-4 py-2 rounded-full text-xs font-bold {}",
                                    if quizzing.get() {
                                        "bg-zinc-200 dark:bg-dim-800 text-zinc-700 dark:text-dim-200"
                                    } else {
                                        "bg-sakura-500 hover:bg-sakura-600 text-white"
                                    },
                                )
                            }
                            on:click=move |_| {
                                selected.set(None);
                                quizzing.update(|q| *q = !*q);
                            }
                        >
                            {move || if quizzing.get() { "Stop quiz" } else { "Quiz me" }}
                        </button>
                    </div>
                    <Show when=move || quizzing.get()>
                        <KanjiQuiz yours=yours />
                    </Show>
                    {details}
                    <div class="grid grid-cols-5 sm:grid-cols-8 gap-2" role="group" aria-label="Your kanji">
                        {grid}
                    </div>
                    <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                        "The number on each kanji is how many of your words use it. Kanji details from KANJIDIC2 (EDRDG, CC BY-SA 4.0)."
                    </p>
                </div>
            }
            .into_any(),
        }}
    }
}

/// Meanings, readings and facts for one kanji, and your words that use it.
#[component]
fn KanjiDetails(yours: YourKanji) -> impl IntoView {
    let state = use_app_state();
    let k = yours.kanji;
    let words: Vec<(String, String, String)> = state.entries.with_untracked(|list| {
        yours
            .words
            .iter()
            .filter_map(|id| list.iter().find(|e| &e.id == id))
            .map(|e| (e.japanese.clone(), e.reading.clone(), e.translation.clone()))
            .collect()
    });
    let facts = [
        Some(format!("{} strokes", k.strokes)),
        k.grade_label(),
        k.frequency.map(|f| format!("#{f} most used")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ");
    let reading_row = |label: &'static str, list: &[String]| {
        (!list.is_empty()).then(|| {
            view! {
                <p class="text-sm">
                    <span class="inline-block w-10 text-xs font-semibold text-zinc-400 dark:text-dim-500">{label}</span>
                    <span class="font-jp text-zinc-800 dark:text-dim-100" lang="ja">{list.join("、")}</span>
                </p>
            }
        })
    };
    view! {
        <section class="rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 flex flex-col sm:flex-row gap-5" aria-live="polite">
            <div class="shrink-0 text-center">
                <span class="block font-jp text-7xl leading-none text-zinc-900 dark:text-white" lang="ja">{k.literal.to_string()}</span>
                <span class="block mt-2 text-[11px] text-zinc-500 dark:text-dim-400">{facts}</span>
            </div>
            <div class="min-w-0 flex-1 space-y-2">
                <p class="text-base font-semibold text-zinc-900 dark:text-white">{k.meanings.join(", ")}</p>
                {reading_row("On", &k.on)}
                {reading_row("Kun", &k.kun)}
                <div class="pt-2 border-t border-zinc-100 dark:border-dim-800">
                    <p class="text-xs font-semibold text-zinc-400 dark:text-dim-500 mb-1">"In your words"</p>
                    <ul class="space-y-0.5">
                        {words
                            .into_iter()
                            .map(|(jp, rd, tr)| {
                                view! {
                                    <li class="text-sm">
                                        <span class="font-jp text-zinc-900 dark:text-white" lang="ja">{jp}</span>
                                        {(!rd.is_empty()).then(|| view! { <span class="font-jp text-sakura-600 dark:text-sakura-400">" " {rd}</span> })}
                                        <span class="text-zinc-500 dark:text-dim-400">" · " {tr}</span>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </div>
            </div>
        </section>
    }
}

/// Asks the meaning or reading of your kanji, one at a time, and keeps a
/// score for the session. Wrong options come from your other kanji, and
/// the most common kanji when you have few.
#[component]
fn KanjiQuiz(yours: Memo<Vec<YourKanji>>) -> impl IntoView {
    let question = RwSignal::new(None::<KanjiQuestion>);
    let picked = RwSignal::new(None::<usize>);
    let score = RwSignal::new((0u32, 0u32));
    let new_question = move || {
        let (_, asked) = score.get_untracked();
        let ask = if asked % 2 == 0 { KanjiAsk::Meaning } else { KanjiAsk::Reading };
        let q = yours.with_untracked(|ys| {
            if ys.is_empty() {
                return None;
            }
            let mut pool: Vec<Kanji> = ys.iter().map(|y| y.kanji.clone()).collect();
            if pool.len() < 8
                && let Some(list) = dictionary::kanji()
            {
                pool.extend(list.all().iter().filter(|k| k.frequency.is_some_and(|f| f <= 300)).take(30).cloned());
            }
            let refs: Vec<&Kanji> = pool.iter().collect();
            // A few tries: a kanji may have nothing to ask (no reading).
            (0..6).find_map(|_| {
                let target = &ys[random_below(ys.len())].kanji;
                kanji::kanji_question(target, &refs, ask, random_below)
            })
        });
        picked.set(None);
        question.set(q);
    };
    new_question();
    let pick = move |i: usize| {
        if picked.get_untracked().is_some() {
            return;
        }
        picked.set(Some(i));
        let right = question.with_untracked(|q| q.as_ref().is_some_and(|q| q.answer == i));
        score.update(|(r, n)| {
            *n += 1;
            if right {
                *r += 1;
            }
        });
    };

    view! {
        <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4">
            <div class="flex items-center justify-between text-xs text-zinc-400">
                <span class="font-semibold uppercase tracking-wider">"Kanji quiz"</span>
                <span>{move || { let (r, n) = score.get(); format!("{r} of {n} right") }}</span>
            </div>
            {move || match question.get() {
                None => view! { <p class="text-sm text-zinc-500 dark:text-dim-400">"Not enough kanji to make a question yet."</p> }.into_any(),
                Some(q) => {
                    let what = match q.ask {
                        KanjiAsk::Meaning => "What does it mean?",
                        KanjiAsk::Reading => "How is it read?",
                    };
                    let japanese = q.ask == KanjiAsk::Reading;
                    let answer = q.answer;
                    view! {
                        <div class="text-center space-y-1">
                            <span class="block font-jp text-6xl text-zinc-900 dark:text-white" lang="ja">{q.literal.to_string()}</span>
                            <span class="block text-xs text-zinc-500 dark:text-dim-400">{what}</span>
                        </div>
                        <ol class="max-w-md mx-auto space-y-2" aria-label=what>
                            {q.options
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
                                        format!("{OPTION} {look} {}", if japanese { "font-jp" } else { "" })
                                    };
                                    view! {
                                        <li>
                                            <button type="button" class=class disabled=move || picked.get().is_some() on:click=move |_| pick(i)>
                                                {text}
                                            </button>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ol>
                        <Show when=move || picked.get().is_some()>
                            <div class="flex justify-center">
                                <button
                                    type="button"
                                    class="px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold"
                                    on:click=move |_| new_question()
                                >
                                    "Next"
                                </button>
                            </div>
                        </Show>
                    }
                    .into_any()
                }
            }}
        </section>
    }
}
