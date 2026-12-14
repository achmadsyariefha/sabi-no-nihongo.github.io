//! Grammar notes on the Study page (Phase 27): the built-in points, each
//! with your words linked to it. Also the picker in the word form.

use leptos::prelude::*;
use sabi_core::EntryDraft;
use sabi_core::grammar::{self, POINTS, Point};
use sabi_core::grammar_quiz;
use sabi_core::jlpt;
use sabi_core::model::sort_newest_first;

use crate::components::grammar_quiz::GrammarQuiz;
use crate::components::furigana::{FuriganaToggle, Ruby, RubySentence, sentence_reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::services::speech;
use crate::state::use_app_state;

/// Words offered at once when linking.
const SUGGESTIONS: usize = 8;
const CHIP: &str = "inline-flex items-center gap-1 px-3 py-1 rounded-full text-xs font-medium border transition-colors";
const INPUT: &str = "w-full border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 text-sm focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800";

/// Which points to list.
#[derive(Clone, Copy, PartialEq)]
enum Which {
    All,
    /// With your words linked to them.
    Mine,
    /// Answered wrong lately in the quiz (Phase 29).
    Weak,
}

#[component]
pub fn GrammarStudy() -> impl IntoView {
    let state = use_app_state();
    let query = RwSignal::new(String::new());
    let which = RwSignal::new(Which::All);
    let quizzing = RwSignal::new(false);
    let scores = Memo::new(move |_| state.history.with(|h| grammar_quiz::scores(h)));
    let open = RwSignal::new(None::<&'static str>);

    // Words linked to each point, in the order of POINTS.
    let counts = Memo::new(move |_| {
        state.entries.with(|list| {
            POINTS.iter().map(|p| list.iter().filter(|e| grammar::is_linked(&e.tags, p.id)).count()).collect::<Vec<_>>()
        })
    });
    let count_of = move |id: &str| POINTS.iter().position(|p| p.id == id).map_or(0, |i| counts.with(|c| c[i]));
    let shown = Memo::new(move |_| {
        let which = which.get();
        let level = state.grammar_level();
        grammar::search(&query.get())
            .into_iter()
            .filter(|p| level.is_none_or(|l| p.level == l))
            .filter(|p| match which {
                Which::All => true,
                Which::Mine => count_of(p.id) > 0,
                Which::Weak => scores.with(|s| s.get(p.id).is_some_and(|s| s.is_weak())),
            })
            .map(|p| p.id)
            .collect::<Vec<_>>()
    });
    // Neither a search nor a level narrows the list.
    let unfiltered = move || query.with(|q| q.trim().is_empty()) && state.grammar_level().is_none();
    let level = move |value: Option<u8>, label: String| {
        let on = move || state.grammar_level() == value;
        view! {
            <button
                type="button"
                class=move || {
                    format!(
                        "{CHIP} {}",
                        if on() {
                            "bg-zinc-900 dark:bg-white border-zinc-900 dark:border-white text-white dark:text-dim-900"
                        } else {
                            "bg-white dark:bg-dim-900 border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:border-zinc-400"
                        },
                    )
                }
                aria-pressed=move || on().to_string()
                on:click=move |_| state.set_grammar_level(value)
            >
                {label}
            </button>
        }
    };
    let filter = move |value: Which, label: &'static str| {
        view! {
            <button
                type="button"
                class=move || {
                    format!(
                        "{CHIP} flex-1 whitespace-nowrap justify-center py-2 {}",
                        if which.get() == value {
                            "bg-zinc-900 dark:bg-white border-zinc-900 dark:border-white text-white dark:text-dim-900"
                        } else {
                            "bg-white dark:bg-dim-900 border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:border-zinc-400"
                        },
                    )
                }
                aria-pressed=move || (which.get() == value).to_string()
                on:click=move |_| which.update(|w| *w = if *w == value { Which::All } else { value })
            >
                {label}
            </button>
        }
    };

    view! {
        <div class="space-y-5">
            <div class="flex items-center justify-between gap-3">
                <p class="text-sm text-zinc-500 dark:text-dim-400">
                    {POINTS.len()} " points with examples. Open one to link words from your journal that show it."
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
            <div class="flex items-center justify-between gap-2">
                <div class="flex gap-2" role="group" aria-label="Level">
                    {level(None, "All levels".to_owned())}
                    {grammar::LEVELS.map(|l| level(Some(l), jlpt::label(l).to_string())).to_vec()}
                </div>
                <FuriganaToggle />
            </div>
            <Show when=move || quizzing.get()>
                <GrammarQuiz scores />
            </Show>
            <div class="flex flex-col sm:flex-row gap-3">
                <label class="relative flex-1">
                    <span class="sr-only">"Search grammar"</span>
                    <span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-zinc-400">
                        <Icon name=IconName::Search />
                    </span>
                    <input
                        type="search"
                        class=format!("{INPUT} rounded-full pl-10 pr-4 py-2.5")
                        placeholder="Search, e.g. because or ながら…"
                        prop:value=move || query.get()
                        on:input=move |ev| query.set(event_target_value(&ev))
                    />
                </label>
                <div class="flex gap-2">
                    {filter(Which::Mine, "With my words")}
                    {filter(Which::Weak, "To reread")}
                </div>
            </div>
            <Show
                when=move || shown.with(|s| !s.is_empty())
                fallback=move || {
                    view! {
                        <p class="py-12 text-center text-sm text-zinc-500 dark:text-dim-400">
                            {move || {
                                match which.get() {
                                    Which::Mine if unfiltered() => {
                                        "You haven't linked any words yet. Open a point and add some."
                                    }
                                    Which::Weak if unfiltered() => {
                                        "Nothing to reread. Points you get wrong in the quiz show up here."
                                    }
                                    _ => "No grammar points match.",
                                }
                            }}
                        </p>
                    }
                }
            >
                <ul class="space-y-3">
                    <For each=move || shown.get() key=|id| *id let:id>
                        {grammar::point(id)
                            .map(|p| {
                                let is_open = Memo::new(move |_| open.get() == Some(p.id));
                                view! {
                                    <li class="rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900">
                                        <button
                                            type="button"
                                            class="w-full flex items-center gap-3 px-4 py-3 text-left"
                                            aria-expanded=move || is_open.get().to_string()
                                            on:click=move |_| open.update(|o| *o = if *o == Some(p.id) { None } else { Some(p.id) })
                                        >
                                            <span class="min-w-0 flex-1">
                                                <span class="block font-jp text-lg font-bold text-zinc-900 dark:text-white">{p.title}</span>
                                                <span class="block text-sm text-zinc-600 dark:text-dim-300">{p.meaning}</span>
                                            </span>
                                            {move || {
                                                scores
                                                    .with(|s| s.get(p.id).copied())
                                                    .map(|s| {
                                                        let look = if s.is_weak() {
                                                            "text-rose-600 dark:text-rose-400"
                                                        } else {
                                                            "text-zinc-500 dark:text-dim-400"
                                                        };
                                                        view! {
                                                            <span
                                                                class=format!("shrink-0 text-[11px] font-semibold {look}")
                                                                title="Right in your latest quiz answers (up to 5)"
                                                            >
                                                                {format!("{}/{} right", s.right, s.total)}
                                                            </span>
                                                        }
                                                    })
                                            }}
                                            {move || {
                                                let n = count_of(p.id);
                                                (n > 0)
                                                    .then(|| {
                                                        view! {
                                                            <span class="shrink-0 text-[11px] font-semibold text-emerald-600 dark:text-emerald-400">
                                                                {if n == 1 { "1 word".to_owned() } else { format!("{n} words") }}
                                                            </span>
                                                        }
                                                    })
                                            }}
                                            <span class="shrink-0 text-[11px] font-semibold text-zinc-400 dark:text-dim-500" title="Roughly; there is no official list">
                                                {jlpt::label(p.level)}
                                            </span>
                                            <span class=move || {
                                                format!("shrink-0 text-zinc-400 transition-transform {}", if is_open.get() { "rotate-90" } else { "" })
                                            }>
                                                <Icon name=IconName::ChevronRight />
                                            </span>
                                        </button>
                                        <Show when=move || is_open.get()>
                                            <PointDetails point=p />
                                        </Show>
                                    </li>
                                }
                            })}
                    </For>
                </ul>
            </Show>
        </div>
    }
}

/// The note, its examples, and your words linked to it.
#[component]
fn PointDetails(point: &'static Point) -> impl IntoView {
    let state = use_app_state();
    let find = RwSignal::new(String::new());
    let no_speech = !speech::is_supported();
    let linked = Memo::new(move |_| {
        state.entries.with(|list| {
            let mut words: Vec<_> = list.iter().filter(|e| grammar::is_linked(&e.tags, point.id)).cloned().collect();
            sort_newest_first(&mut words);
            words
        })
    });
    // Saved words that match the search and aren't linked yet.
    let suggestions = Memo::new(move |_| {
        let q = find.with(|q| q.trim().to_lowercase());
        if q.is_empty() {
            return Vec::new();
        }
        state.entries.with(|list| {
            list.iter()
                .filter(|e| !grammar::is_linked(&e.tags, point.id))
                .filter(|e| {
                    let example = e.example_sentence.as_ref().map_or("", |x| x.japanese.as_str());
                    [e.japanese.as_str(), &e.reading, e.romaji.as_deref().unwrap_or(""), &e.translation, example]
                        .iter()
                        .any(|s| s.to_lowercase().contains(&q))
                })
                .take(SUGGESTIONS)
                .map(|e| (e.id.clone(), e.japanese.clone(), e.translation.clone()))
                .collect::<Vec<_>>()
        })
    });

    view! {
        <div class="px-4 pb-4 space-y-4 border-t border-zinc-100 dark:border-dim-800 pt-4">
            <ul class="rounded-xl bg-paper dark:bg-dim-800/60 px-4 py-3 space-y-1 font-jp text-sm text-zinc-800 dark:text-dim-100">
                {point.pattern.split("; ").map(|form| view! { <li>{form}</li> }).collect_view()}
            </ul>
            <p class="text-sm text-zinc-700 dark:text-dim-200">{point.explanation}</p>
            <ul class="space-y-3">
                {point
                    .examples
                    .iter()
                    .map(|e| {
                        view! {
                            <li class="flex items-start gap-2">
                                <div class="min-w-0 flex-1">
                                    <p class="font-jp text-base text-zinc-900 dark:text-white"><RubySentence text=e.japanese reading=e.reading /></p>
                                    {move || {
                                        sentence_reading_beside(e.japanese, e.reading)
                                            .map(|r| view! { <p class="font-jp text-xs text-zinc-500 dark:text-dim-400">{r}</p> })
                                    }}
                                    <p class="text-sm italic text-zinc-600 dark:text-dim-300">{e.english}</p>
                                </div>
                                <button
                                    type="button"
                                    class="shrink-0 p-2 rounded-full text-zinc-500 dark:text-dim-400 hover:bg-zinc-100 dark:hover:bg-dim-800 disabled:opacity-40"
                                    aria-label=format!("Listen to {}", e.japanese)
                                    disabled=no_speech
                                    on:click=move |_| speech::speak(e.japanese, || ())
                                >
                                    <Icon name=IconName::Volume />
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <div class="space-y-3 border-t border-zinc-100 dark:border-dim-800 pt-4">
                <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500">"Your words"</p>
                <ul class="space-y-2 empty:hidden">
                    <For each=move || linked.get() key=|e| (e.id.clone(), e.updated_at) let:entry>
                        {
                            let id = entry.id.clone();
                            view! {
                                <li class="flex items-start gap-2">
                                    <div class="min-w-0 flex-1">
                                        <p class="text-sm text-zinc-600 dark:text-dim-300">
                                            <span class="font-jp text-base text-zinc-900 dark:text-white"><Ruby text=entry.japanese.clone() reading=entry.reading.clone() /></span>
                                            " "
                                            {entry.translation.clone()}
                                        </p>
                                        {entry
                                            .example_sentence
                                            .clone()
                                            .map(|x| view! { <p class="font-jp text-xs text-zinc-500 dark:text-dim-400">{x.japanese}</p> })}
                                    </div>
                                    <button
                                        type="button"
                                        class="shrink-0 p-1.5 rounded-full text-zinc-400 hover:bg-zinc-100 dark:hover:bg-dim-800"
                                        aria-label=format!("Unlink {}", entry.japanese)
                                        title="Unlink from this point"
                                        on:click=move |_| state.link_grammar(&id, point.id, false)
                                    >
                                        <Icon name=IconName::X />
                                    </button>
                                </li>
                            }
                        }
                    </For>
                </ul>
                <input
                    type="search"
                    class=format!("{INPUT} rounded-xl px-3 py-2")
                    placeholder="Find one of your words to link…"
                    aria-label="Find one of your words to link"
                    prop:value=move || find.get()
                    on:input=move |ev| find.set(event_target_value(&ev))
                />
                <Show when=move || find.with(|f| !f.trim().is_empty())>
                    <div class="flex flex-wrap gap-2">
                        <For each=move || suggestions.get() key=|s| s.clone() let:s>
                            {
                                let (id, japanese, translation) = s;
                                view! {
                                    <button
                                        type="button"
                                        class=format!(
                                            "{CHIP} max-w-full bg-white dark:bg-dim-900 border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:border-sakura-300",
                                        )
                                        aria-label=format!("Link {japanese}")
                                        on:click=move |_| state.link_grammar(&id, point.id, true)
                                    >
                                        <Icon name=IconName::Plus class="w-3 h-3 shrink-0" />
                                        <span class="font-jp">{japanese.clone()}</span>
                                        <span class="truncate opacity-70">{translation}</span>
                                    </button>
                                }
                            }
                        </For>
                        <Show when=move || suggestions.with(Vec::is_empty)>
                            <p class="text-xs text-zinc-500 dark:text-dim-400">"None of your other words match."</p>
                        </Show>
                    </div>
                </Show>
            </div>
        </div>
    }
}

/// Links the word being written to grammar points.
#[component]
pub fn GrammarPicker(draft: RwSignal<EntryDraft>) -> impl IntoView {
    let linked = Memo::new(move |_| draft.with(|d| grammar::linked(&d.tags).into_iter().map(|p| p.id).collect::<Vec<_>>()));
    let select = NodeRef::<leptos::html::Select>::new();
    view! {
        <div class="space-y-2">
            <Show when=move || linked.with(|l| !l.is_empty())>
                <div class="flex flex-wrap gap-2">
                    <For each=move || linked.get() key=|id| *id let:id>
                        {grammar::point(id)
                            .map(|p| {
                                view! {
                                    <button
                                        type="button"
                                        class=format!("{CHIP} bg-emerald-600 border-emerald-600 text-white")
                                        aria-label=format!("Unlink {}", p.title)
                                        on:click=move |_| {
                                            draft.update(|d| {
                                                grammar::set(&mut d.tags, p.id, false);
                                            })
                                        }
                                    >
                                        <span class="font-jp">{p.title}</span>
                                        <Icon name=IconName::X class="w-3 h-3" />
                                    </button>
                                }
                            })}
                    </For>
                </div>
            </Show>
            <select
                node_ref=select
                class=format!("{INPUT} rounded-xl px-3 py-2")
                aria-label="Link a grammar point"
                on:change=move |ev| {
                    let id = event_target_value(&ev);
                    draft.update(|d| {
                        grammar::set(&mut d.tags, &id, true);
                    });
                    if let Some(s) = select.get_untracked() {
                        s.set_value("");
                    }
                }
            >
                <option value="">"Link a grammar point this word shows…"</option>
                {grammar::LEVELS
                    .map(|level| {
                        let options = POINTS
                            .iter()
                            .filter(|p| p.level == level)
                            .map(|p| {
                                view! {
                                    <option value=p.id disabled=move || linked.with(|l| l.contains(&p.id))>
                                        {format!("{} — {}", p.title, p.meaning)}
                                    </option>
                                }
                            })
                            .collect_view();
                        view! { <optgroup label=jlpt::label(level)>{options}</optgroup> }
                    })
                    .to_vec()}
            </select>
        </div>
    }
}
