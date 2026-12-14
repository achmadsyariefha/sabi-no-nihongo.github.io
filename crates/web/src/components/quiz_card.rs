//! A card in the review modes the app grades: "Type the reading", "Pick
//! the meaning", "Fill the blank" and "Build the sentence". The page decides
//! what is right; this shows the question and the result.

use leptos::html::{Button, Input};
use leptos::prelude::*;
use sabi_core::DailyEntry;
use sabi_core::quiz::{self, Choice, MAX_HINTS, QuizMode};
use sabi_core::sentence::{BuildSentence, FillBlank};

use crate::components::furigana::{Ruby, RubySentence, reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::jlpt_badge::JlptBadge;
use crate::services::speech;
use crate::state::use_app_state;

const OPTION_BASE: &str = "w-full flex items-center gap-3 text-left px-4 py-3 rounded-xl border text-sm font-medium transition-colors";

#[component]
pub fn QuizCard(
    card: DailyEntry,
    mode: QuizMode,
    /// The question in "Pick the meaning" mode.
    choice: Option<Choice>,
    /// The question in "Fill the blank" mode.
    fill: Option<FillBlank>,
    /// The question in "Build the sentence" mode.
    sentence: Option<BuildSentence>,
    /// Pieces picked so far in "Build the sentence".
    order: RwSignal<Vec<usize>>,
    on_check_order: Callback<()>,
    /// Answer "Fill the blank" by typing instead of picking.
    #[prop(optional)]
    fill_typed: bool,
    typed: RwSignal<String>,
    /// Hints shown so far for a typed answer (Phase 23).
    hints: RwSignal<u8>,
    /// `Some(right)` once answered.
    result: RwSignal<Option<bool>>,
    picked: RwSignal<Option<usize>>,
    /// Extra note in the header, e.g. the card's schedule.
    #[prop(optional, into)]
    info: Option<String>,
    on_check: Callback<()>,
    on_reveal: Callback<()>,
    on_pick: Callback<usize>,
    on_next: Callback<()>,
) -> impl IntoView {
    let state = use_app_state();
    let level = Signal::derive({
        let card = card.clone();
        move || state.level_of(&card)
    });
    let input_ref = NodeRef::<Input>::new();
    let next_ref = NodeRef::<Button>::new();
    // Type straight away; after answering, Enter or Space moves on.
    Effect::new(move |_| {
        if result.get().is_some() {
            if let Some(b) = next_ref.get() {
                let _ = b.focus();
            }
        } else if let Some(i) = input_ref.get() {
            let _ = i.focus();
        }
    });

    let answered = move || result.get().is_some();
    // What a hint spells out; Fill blank can fall back to the word itself.
    let hint_answer = quiz::hint_answer(&card, mode == QuizMode::FillBlank);
    let hint_text = {
        let answer = hint_answer.clone();
        move || answer.as_deref().and_then(|a| quiz::hint(a, hints.get()))
    };
    let reading = card.reading.clone();
    let show_reading_in_prompt = mode == QuizMode::Choice && !reading.is_empty();
    // The sentence, its translation and its Tatoeba page, shown once answered.
    let source = fill
        .as_ref()
        .map(|f| (format!("{}{}{}", f.before, f.hidden, f.after), f.english.clone(), f.example_url.clone()))
        .or_else(|| sentence.as_ref().map(|b| (b.japanese.clone(), b.english.clone(), b.example_url.clone())));

    let prompt = match (&fill, &sentence) {
        (Some(f), _) => {
            let hidden = f.hidden.clone();
            view! {
                <div class="text-center py-2 space-y-3">
                    <p class="font-jp text-2xl sm:text-3xl leading-relaxed text-zinc-900 dark:text-white break-words" lang="ja">
                        {f.before.clone()}
                        <span class=move || {
                            if answered() {
                                "px-1 rounded-md bg-matcha-100 dark:bg-matcha-900/50 text-matcha-800 dark:text-matcha-200 font-bold"
                            } else {
                                "inline-block min-w-[3em] mx-0.5 border-b-2 border-sakura-400 text-transparent select-none"
                            }
                        }>{move || if answered() { hidden.clone() } else { "＿".repeat(2) }}</span>
                        {f.after.clone()}
                    </p>
                    <p class="text-sm text-zinc-500 dark:text-dim-400">{f.english.clone()}</p>
                    <p class="text-[11px] text-zinc-400 dark:text-dim-500">"Which of your words goes in the blank? (It may be in another form.)"</p>
                </div>
            }
            .into_any()
        }
        (_, Some(b)) => view! {
            <div class="text-center py-2 space-y-2">
                <p class="text-[11px] font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500">"Say this in Japanese"</p>
                <p class="text-lg sm:text-xl font-medium text-zinc-900 dark:text-white">{b.english.clone()}</p>
                <p class="text-xs text-zinc-500 dark:text-dim-400">
                    "Uses " <span class="font-jp font-semibold">{card.japanese.clone()}</span>
                </p>
            </div>
        }
        .into_any(),
        _ if mode == QuizMode::Listen => {
            let japanese = StoredValue::new(card.japanese.clone());
            let word = card.japanese.clone();
            let reading = card.reading.clone();
            view! {
                <div class="text-center py-2 space-y-3">
                    <button
                        type="button"
                        class="mx-auto flex items-center justify-center w-20 h-20 rounded-full bg-sakura-500 hover:bg-sakura-600 text-white shadow-sm"
                        aria-label="Play the word again"
                        title="Play again"
                        on:click=move |_| japanese.with_value(|jp| speech::say(jp))
                    >
                        <Icon name=IconName::Volume class="w-9 h-9" />
                    </button>
                    {move || {
                        if answered() {
                            view! {
                                <p class="font-jp text-3xl font-bold text-zinc-900 dark:text-white">
                                    <Ruby text=word.clone() reading=reading.clone() />
                                    <span class="block mt-1 text-base font-medium text-sakura-600 dark:text-sakura-400">
                                        {reading_beside(&word, &reading)}
                                    </span>
                                </p>
                            }
                            .into_any()
                        } else {
                            view! { <p class="text-xs text-zinc-400 dark:text-dim-500">"Listen, then pick what it means"</p> }.into_any()
                        }
                    }}
                </div>
            }
            .into_any()
        }
        _ => {
            // Only where the reading isn't what is asked.
            let reading = if show_reading_in_prompt { reading } else { String::new() };
            let japanese = card.japanese.clone();
            view! {
                <div class="text-center py-2">
                    <span class="block font-jp text-4xl sm:text-5xl font-bold text-zinc-900 dark:text-white tracking-wide break-words">
                        <Ruby text=japanese.clone() reading=reading.clone() />
                    </span>
                    {move || {
                        reading_beside(&japanese, &reading)
                            .map(|r| view! { <span class="block mt-3 font-jp text-base font-medium text-sakura-600 dark:text-sakura-400">{r}</span> })
                    }}
                </div>
            }
            .into_any()
        }
    };

    let has_hint = hint_answer.is_some();
    let hint_used_up = move || answered() || hints.get() >= MAX_HINTS;
    let typing_form = move |label: &'static str, placeholder: &'static str| view! {
            <form
                class="w-full max-w-sm mx-auto flex flex-col sm:flex-row gap-2"
                on:submit=move |ev| {
                    ev.prevent_default();
                    on_check.run(());
                }
            >
                <label for="quiz-reading" class="sr-only">{label}</label>
                <input
                    id="quiz-reading"
                    node_ref=input_ref
                    type="text"
                    lang="ja"
                    autocomplete="off"
                    autocapitalize="off"
                    spellcheck="false"
                    placeholder=placeholder
                    class="flex-1 min-w-0 rounded-xl border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-950 px-4 py-2.5 font-jp text-base text-zinc-900 dark:text-white placeholder:text-zinc-400 disabled:opacity-70"
                    prop:value=move || typed.get()
                    on:input=move |ev| typed.set(event_target_value(&ev))
                    disabled=answered
                />
                <div class="flex gap-2">
                    <button
                        type="submit"
                        class="flex-1 sm:flex-none px-4 py-2.5 rounded-xl bg-sakura-500 hover:bg-sakura-600 text-white text-xs font-bold disabled:opacity-40"
                        disabled=move || answered() || typed.with(|t| t.trim().is_empty())
                    >
                        "Check"
                    </button>
                    {has_hint
                        .then(|| {
                            view! {
                                <button
                                    type="button"
                                    class="flex-1 sm:flex-none px-3 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40"
                                    disabled=hint_used_up
                                    title="Shows the first kana, then how long the answer is"
                                    on:click=move |_| {
                                        hints.update(|h| *h = (*h + 1).min(MAX_HINTS));
                                        if let Some(i) = input_ref.get_untracked() {
                                            let _ = i.focus();
                                        }
                                    }
                                >
                                    {move || if hints.get() == 0 { "Hint".to_owned() } else { format!("Hint {}/{MAX_HINTS}", hints.get()) }}
                                </button>
                            }
                        })}
                    <button
                        type="button"
                        class="flex-1 sm:flex-none px-3 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40"
                        disabled=answered
                        on:click=move |_| on_reveal.run(())
                    >
                        "Don't know"
                    </button>
                </div>
            </form>
            {move || {
                (!answered())
                    .then(&hint_text)
                    .flatten()
                    .map(|h| {
                        view! {
                            <p class="mt-2 text-center text-sm text-zinc-500 dark:text-dim-400" aria-live="polite">
                                "Hint: "
                                <span class="font-jp text-base font-semibold tracking-wider text-sakura-600 dark:text-sakura-400">{h}</span>
                            </p>
                        }
                    })
            }}
        };

    let question = match mode {
        QuizMode::TypeReading => typing_form("Reading, in kana or romaji", "Reading: たべる or taberu")
        .into_any(),
        QuizMode::Choice | QuizMode::Listen => {
            let Choice { options, answer } = choice.unwrap_or(Choice { options: Vec::new(), answer: 0 });
            options_list(options, answer, false, "Pick the meaning", result, picked, on_pick).into_any()
        }
        QuizMode::FillBlank if fill_typed => {
            typing_form("The hidden word, in Japanese, kana or romaji", "The word: 飲む, のむ or nomu").into_any()
        }
        QuizMode::FillBlank => {
            let (options, answer) = fill.map(|f| (f.options, f.answer)).unwrap_or_default();
            options_list(options, answer, true, "Pick the word", result, picked, on_pick).into_any()
        }
        QuizMode::BuildSentence => {
            let pieces = sentence.map(|b| b.pieces).unwrap_or_default();
            build_view(pieces, order, result, on_check_order, on_reveal).into_any()
        }
        QuizMode::Flashcards => ().into_any(),
    };

    let feedback = {
        let card = card.clone();
        move || {
            let right = result.get()?;
            let (box_class, icon, title) = if right {
                let title = if hints.get() > 0 { "Right, with a hint" } else { "Right!" };
                ("bg-matcha-50 dark:bg-matcha-900/30 border-matcha-200 dark:border-matcha-900/60", IconName::CircleCheck, title)
            } else {
                ("bg-rose-50 dark:bg-rose-950/30 border-rose-200 dark:border-rose-900/60", IconName::CircleX, "Not quite")
            };
            let title_class = if right { "text-matcha-700 dark:text-matcha-300" } else { "text-rose-700 dark:text-rose-300" };
            let wrong_reading = (!right && (mode == QuizMode::TypeReading || (mode == QuizMode::FillBlank && fill_typed))).then(|| typed.get().trim().to_owned()).filter(|t| !t.is_empty());
            Some(view! {
                <div class=format!("w-full max-w-md mx-auto rounded-2xl border p-4 text-left space-y-1 {box_class}") role="status">
                    <p class=format!("flex items-center gap-1.5 text-sm font-bold {title_class}")>
                        <Icon name=icon class="w-4 h-4" />
                        {title}
                        {wrong_reading.map(|t| view! { <span class="font-normal text-xs">"(you wrote " <span class="font-jp">{t}</span> ")"</span> })}
                    </p>
                    <p class="text-sm text-zinc-800 dark:text-dim-100">
                        <span class="font-jp font-semibold">{card.japanese.clone()}</span>
                        {(!card.reading.is_empty()).then(|| view! { <span class="font-jp text-sakura-600 dark:text-sakura-400">" · " {card.reading.clone()}</span> })}
                        {card.romaji.clone().filter(|r| !r.is_empty()).map(|r| view! { <span class="text-zinc-500 dark:text-dim-400">" · " {r}</span> })}
                    </p>
                    <p class="text-sm text-zinc-600 dark:text-dim-300">{card.translation.clone()}</p>
                    {source.clone().map(|(japanese, english, url)| {
                        view! {
                            <div class="pt-2 mt-1 border-t border-black/5 dark:border-white/10">
                                <p class="font-jp text-sm text-zinc-800 dark:text-dim-100" lang="ja">
                                    <RubySentence text=japanese entry=Some(card.clone()) />
                                </p>
                                <p class="text-xs text-zinc-500 dark:text-dim-400">
                                    {english} " · "
                                    <a href=url target="_blank" rel="noopener noreferrer" class="underline hover:text-zinc-700 dark:hover:text-dim-200">"Tatoeba"</a>
                                </p>
                            </div>
                        }
                    })}
                </div>
            })
        }
    };

    view! {
        <section class="rounded-3xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-8 flex flex-col gap-5 min-h-[320px] sm:min-h-[360px]">
            <div class="flex items-center justify-between gap-2 text-xs text-zinc-400">
                <div class="flex items-center gap-2">
                    <span class="font-semibold uppercase tracking-wider">{mode.label()}</span>
                    <JlptBadge level />
                    {info.filter(|i| !i.is_empty())
                        .map(|i| {
                            view! {
                                <span class="px-2 py-0.5 rounded-full bg-indigoPaper-50 dark:bg-dim-800 text-indigoPaper-600 dark:text-indigoPaper-300 font-semibold text-[10px]">
                                    {i}
                                </span>
                            }
                        })}
                </div>
                {card.is_favorite.then(|| view! { <Icon name=IconName::Star class="w-4 h-4 fill-current text-amber-400" /> })}
            </div>
            {prompt}
            {question}
            {feedback}
            <Show when=answered>
                <div class="flex justify-center">
                    <button
                        type="button"
                        node_ref=next_ref
                        class="px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold flex items-center gap-1.5"
                        on:click=move |_| on_next.run(())
                    >
                        "Next"
                        <Icon name=IconName::ChevronRight />
                    </button>
                </div>
            </Show>
        </section>
    }
}

/// Numbered options to pick one from: meanings, or Japanese words.
fn options_list(
    options: Vec<String>,
    answer: usize,
    japanese: bool,
    label: &'static str,
    result: RwSignal<Option<bool>>,
    picked: RwSignal<Option<usize>>,
    on_pick: Callback<usize>,
) -> impl IntoView {
    let answered = move || result.get().is_some();
    let text_class = if japanese { "min-w-0 font-jp text-base" } else { "min-w-0" };
    view! {
        <ol class="w-full max-w-md mx-auto space-y-2" aria-label=label>
            {options
                .into_iter()
                .enumerate()
                .map(|(i, text)| {
                    let class = move || {
                        let look = match (result.get(), picked.get()) {
                            (None, _) => "border-zinc-200 dark:border-dim-700 text-zinc-800 dark:text-dim-100 hover:bg-zinc-50 dark:hover:bg-dim-800",
                            (Some(_), _) if i == answer => "border-matcha-400 bg-matcha-50 dark:bg-matcha-900/40 text-matcha-800 dark:text-matcha-200",
                            (Some(_), Some(p)) if p == i => "border-rose-300 bg-rose-50 dark:bg-rose-950/40 text-rose-800 dark:text-rose-200",
                            _ => "border-zinc-200 dark:border-dim-800 text-zinc-400 dark:text-dim-500",
                        };
                        format!("{OPTION_BASE} {look}")
                    };
                    view! {
                        <li>
                            <button type="button" class=class disabled=answered on:click=move |_| on_pick.run(i)>
                                <span class="shrink-0 w-5 h-5 rounded-md bg-zinc-100 dark:bg-dim-800 text-[11px] font-bold text-zinc-500 dark:text-dim-400 flex items-center justify-center">
                                    {i + 1}
                                </span>
                                <span class=text_class>{text}</span>
                            </button>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}

const PIECE: &str = "px-3 py-2 rounded-xl border font-jp text-base transition-colors";

/// "Build the sentence": the pieces picked so far (tap one to put it back),
/// the pieces left, and Check / Don't know.
fn build_view(
    pieces: Vec<String>,
    order: RwSignal<Vec<usize>>,
    result: RwSignal<Option<bool>>,
    on_check: Callback<()>,
    on_reveal: Callback<()>,
) -> impl IntoView {
    let answered = move || result.get().is_some();
    let n = pieces.len();
    let pieces = StoredValue::new(pieces);
    let text = move |i: usize| pieces.with_value(|p| p[i].clone());
    let chosen = move || {
        let picked = order.get();
        if picked.is_empty() {
            return view! { <span class="text-xs text-zinc-400 dark:text-dim-500 self-center">"Tap the pieces in order"</span> }.into_any();
        }
        picked
            .into_iter()
            .enumerate()
            .map(|(pos, i)| {
                let look = match result.get() {
                    None => "border-sakura-300 bg-sakura-50 dark:bg-sakura-950/30 text-zinc-900 dark:text-white hover:border-sakura-500",
                    Some(true) => "border-matcha-400 bg-matcha-50 dark:bg-matcha-900/40 text-matcha-800 dark:text-matcha-200",
                    Some(false) => "border-rose-300 bg-rose-50 dark:bg-rose-950/40 text-rose-800 dark:text-rose-200",
                };
                view! {
                    <button
                        type="button"
                        class=format!("{PIECE} {look}")
                        lang="ja"
                        aria-label=format!("Remove {}", text(i))
                        disabled=answered
                        on:click=move |_| order.update(|o| {
                            o.remove(pos);
                        })
                    >
                        {text(i)}
                    </button>
                }
            })
            .collect_view()
            .into_any()
    };
    view! {
        <div class="w-full max-w-lg mx-auto space-y-3">
            <div
                class="min-h-[3.25rem] flex flex-wrap gap-2 p-2 rounded-2xl border-2 border-dashed border-zinc-200 dark:border-dim-700"
                aria-label="Your sentence"
            >
                {chosen}
            </div>
            <div class="flex flex-wrap justify-center gap-2" aria-label="Pieces">
                {(0..n)
                    .map(|i| {
                        let used = move || order.with(|o| o.contains(&i));
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    format!(
                                        "{PIECE} {}",
                                        if used() {
                                            "border-zinc-100 dark:border-dim-800 text-transparent bg-zinc-50 dark:bg-dim-900"
                                        } else {
                                            "border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-800 text-zinc-900 dark:text-white hover:border-zinc-400"
                                        },
                                    )
                                }
                                lang="ja"
                                disabled=move || used() || answered()
                                on:click=move |_| order.update(|o| o.push(i))
                            >
                                {text(i)}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="flex justify-center gap-2">
                <button
                    type="button"
                    class="px-4 py-2.5 rounded-xl bg-sakura-500 hover:bg-sakura-600 text-white text-xs font-bold disabled:opacity-40"
                    disabled=move || answered() || order.with(|o| o.len() != n)
                    on:click=move |_| on_check.run(())
                >
                    "Check"
                </button>
                <button
                    type="button"
                    class="px-3 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40"
                    disabled=move || answered() || order.with(Vec::is_empty)
                    on:click=move |_| order.set(Vec::new())
                >
                    "Clear"
                </button>
                <button
                    type="button"
                    class="px-3 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40"
                    disabled=answered
                    on:click=move |_| on_reveal.run(())
                >
                    "Don't know"
                </button>
            </div>
        </div>
    }
}
