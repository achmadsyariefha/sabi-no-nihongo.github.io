//! A card in the "Type the reading" and "Pick the meaning" review modes.
//! The page decides what is right; this shows the question and the result.

use leptos::html::{Button, Input};
use leptos::prelude::*;
use sabi_core::DailyEntry;
use sabi_core::quiz::{Choice, QuizMode};

use crate::components::icon::{Icon, IconName};
use crate::components::jlpt_badge::JlptBadge;
use crate::state::use_app_state;

const OPTION_BASE: &str = "w-full flex items-center gap-3 text-left px-4 py-3 rounded-xl border text-sm font-medium transition-colors";

#[component]
pub fn QuizCard(
    card: DailyEntry,
    mode: QuizMode,
    /// The question in "Pick the meaning" mode.
    choice: Option<Choice>,
    typed: RwSignal<String>,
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
    let reading = card.reading.clone();
    let show_reading_in_prompt = mode == QuizMode::Choice && !reading.is_empty();

    let question = match mode {
        QuizMode::TypeReading => view! {
            <form
                class="w-full max-w-sm mx-auto flex flex-col sm:flex-row gap-2"
                on:submit=move |ev| {
                    ev.prevent_default();
                    on_check.run(());
                }
            >
                <label for="quiz-reading" class="sr-only">"Reading, in kana or romaji"</label>
                <input
                    id="quiz-reading"
                    node_ref=input_ref
                    type="text"
                    lang="ja"
                    autocomplete="off"
                    autocapitalize="off"
                    spellcheck="false"
                    placeholder="Reading: たべる or taberu"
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
        }
        .into_any(),
        QuizMode::Choice => {
            let Choice { options, answer } = choice.unwrap_or(Choice { options: Vec::new(), answer: 0 });
            view! {
                <ol class="w-full max-w-md mx-auto space-y-2" aria-label="Pick the meaning">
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
                                        <span class="min-w-0">{text}</span>
                                    </button>
                                </li>
                            }
                        })
                        .collect_view()}
                </ol>
            }
            .into_any()
        }
        QuizMode::Flashcards => ().into_any(),
    };

    let feedback = {
        let card = card.clone();
        move || {
            let right = result.get()?;
            let (box_class, icon, title) = if right {
                ("bg-matcha-50 dark:bg-matcha-900/30 border-matcha-200 dark:border-matcha-900/60", IconName::CircleCheck, "Right!")
            } else {
                ("bg-rose-50 dark:bg-rose-950/30 border-rose-200 dark:border-rose-900/60", IconName::CircleX, "Not quite")
            };
            let title_class = if right { "text-matcha-700 dark:text-matcha-300" } else { "text-rose-700 dark:text-rose-300" };
            let wrong_reading = (!right && mode == QuizMode::TypeReading).then(|| typed.get().trim().to_owned()).filter(|t| !t.is_empty());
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
            <div class="text-center py-2">
                <span class="block font-jp text-4xl sm:text-5xl font-bold text-zinc-900 dark:text-white tracking-wide break-words">
                    {card.japanese.clone()}
                </span>
                {show_reading_in_prompt
                    .then(|| view! { <span class="block mt-3 font-jp text-base font-medium text-sakura-600 dark:text-sakura-400">{reading}</span> })}
            </div>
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
