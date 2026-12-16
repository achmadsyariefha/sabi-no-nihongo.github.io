//! Forms of your verbs and adjectives on the Study page (Phase 28): a table
//! for each word, and a quiz that asks for one form at a time and keeps a
//! score for each (Phase 32).

use std::collections::BTreeMap;

use leptos::prelude::*;
use leptos::task::spawn_local;
use sabi_core::conjugate::{self, Form, YourWord};
use sabi_core::dict::search_key;
use sabi_core::score::Score;

use crate::components::icon::{Icon, IconName};
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds, focus_soon};
use crate::services::random::random_below;
use crate::services::{dictionary, speech};
use crate::state::use_app_state;

/// Words shown before "Show more".
const PAGE: usize = 30;
const INPUT: &str = "w-full border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 text-sm focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800";
const NOTE: &str = "py-12 text-center text-sm text-zinc-500 dark:text-dim-400";

#[derive(Clone, PartialEq)]
enum Load {
    Loading,
    Ready,
    Failed(String),
}

#[component]
pub fn FormsStudy() -> impl IntoView {
    let state = use_app_state();
    let load = RwSignal::new(if dictionary::loaded().is_some() { Load::Ready } else { Load::Loading });
    if load.get_untracked() == Load::Loading {
        spawn_local(async move {
            load.set(match dictionary::load().await {
                Ok(_) => Load::Ready,
                Err(e) => Load::Failed(e),
            });
        });
    }
    let words = Memo::new(move |_| {
        if load.with(|l| *l != Load::Ready) {
            return Vec::new();
        }
        let Some(dict) = dictionary::loaded() else { return Vec::new() };
        state.entries.with(|e| conjugate::your_words(e, &dict))
    });
    let scores = Memo::new(move |_| state.history.with(|h| conjugate::scores(h)));
    let quizzing = RwSignal::new(false);

    view! {
        {move || match load.get() {
            Load::Loading => view! { <p class=NOTE>"Loading the dictionary…"</p> }.into_any(),
            Load::Failed(e) => view! { <p class="py-12 text-center text-sm text-sakura-600 dark:text-sakura-400">{e}</p> }.into_any(),
            Load::Ready if words.with(Vec::is_empty) => view! {
                <p class=NOTE>"No verbs or adjectives yet. Save one in its dictionary form, such as 食べる or 高い, and its forms show up here."</p>
            }
            .into_any(),
            Load::Ready => view! {
                <div class="space-y-5">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <p class="text-sm text-zinc-600 dark:text-dim-300">
                            {move || match words.with(Vec::len) {
                                1 => "1 of your words changes form. Tap it to see how.".to_owned(),
                                n => format!("{n} of your words change form. Tap one to see how."),
                            }}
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
                            on:click=move |_| quizzing.update(|q| *q = !*q)
                        >
                            {move || if quizzing.get() { "Stop quiz" } else { "Quiz me" }}
                        </button>
                    </div>
                    <Show when=move || quizzing.get()>
                        <FormsQuiz words scores />
                        <p class="text-xs text-center text-zinc-500 dark:text-dim-400">"Forms you miss come back on the Review page as word form cards."</p>
                    </Show>
                    <Show when=move || !scores.with(BTreeMap::is_empty)>
                        <FormScores scores />
                    </Show>
                    <WordList words />
                    <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                        "Forms are built by rule from each word's type in JMdict (EDRDG, CC BY-SA 4.0), so a few may be correct but rarely said. Words that aren't in the dictionary, or aren't saved in their dictionary form, aren't listed."
                    </p>
                </div>
            }
            .into_any(),
        }}
    }
}

/// Your words, each opening to a table of its forms.
#[component]
fn WordList(words: Memo<Vec<YourWord>>) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let shown = RwSignal::new(PAGE);
    let open = RwSignal::new(None::<String>);
    let filtered = Memo::new(move |_| {
        let q = query.with(|q| q.trim().to_lowercase());
        let kana = search_key(&sabi_core::romaji::from_romaji(&q).unwrap_or_else(|| q.clone()));
        words.with(|ws| {
            ws.iter()
                .filter(|y| {
                    q.is_empty()
                        || y.word.written().contains(&q)
                        || search_key(&y.word.kana()).contains(&kana)
                        || y.meaning.to_lowercase().contains(&q)
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let page = move || filtered.with(|f| f.iter().take(shown.get()).cloned().collect::<Vec<_>>());
    let more = move || filtered.with(Vec::len) > shown.get();

    view! {
        <div class="space-y-3">
            <label class="relative block">
                <span class="sr-only">"Search your verbs and adjectives"</span>
                <span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-zinc-400">
                    <Icon name=IconName::Search />
                </span>
                <input
                    type="search"
                    class=format!("{INPUT} rounded-full pl-10 pr-4 py-2.5")
                    placeholder="Search your verbs and adjectives…"
                    prop:value=move || query.get()
                    on:input=move |ev| {
                        query.set(event_target_value(&ev));
                        shown.set(PAGE);
                    }
                />
            </label>
            <Show when=move || filtered.with(Vec::is_empty)>
                <p class=NOTE>"No words match."</p>
            </Show>
            <ul class="space-y-3">
                <For
                    each=page
                    key=|y| (y.id.clone(), y.word.written(), y.word.kana(), y.meaning.clone())
                    let:y
                >
                    {
                        let YourWord { id, meaning, word } = y;
                        let word = StoredValue::new(word);
                        let (written, kana) = word.with_value(|w| (w.written(), w.kana()));
                        let reading = (kana != written).then_some(kana);
                        let class = word.with_value(|w| w.class);
                        let kind = format!("{}{}", class.label(), if class.is_irregular() { " · irregular" } else { "" });
                        let this = id.clone();
                        let is_open = Memo::new(move |_| open.with(|o| o.as_ref() == Some(&this)));
                        view! {
                            <li class="rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900">
                                <button
                                    type="button"
                                    class="w-full flex items-center gap-3 px-4 py-3 text-left"
                                    aria-expanded=move || is_open.get().to_string()
                                    on:click=move |_| open.update(|o| *o = if o.as_ref() == Some(&id) { None } else { Some(id.clone()) })
                                >
                                    <span class="min-w-0 flex-1">
                                        <span class="block font-jp text-lg font-bold text-zinc-900 dark:text-white" lang="ja">
                                            {written}
                                            {reading.map(|r| view! { <span class="ml-2 text-xs font-normal text-zinc-500 dark:text-dim-400">{r}</span> })}
                                        </span>
                                        <span class="block truncate text-sm text-zinc-600 dark:text-dim-300">{meaning}</span>
                                    </span>
                                    <span class="shrink-0 text-[11px] font-semibold text-zinc-400 dark:text-dim-500">{kind}</span>
                                    <span class=move || {
                                        format!("shrink-0 text-zinc-400 transition-transform {}", if is_open.get() { "rotate-90" } else { "" })
                                    }>
                                        <Icon name=IconName::ChevronRight />
                                    </span>
                                </button>
                                <Show when=move || is_open.get()>
                                    <FormTable word />
                                </Show>
                            </li>
                        }
                    }
                </For>
            </ul>
            <Show when=more>
                <button
                    type="button"
                    class="w-full py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800"
                    on:click=move |_| shown.update(|n| *n += PAGE)
                >
                    "Show more"
                </button>
            </Show>
        </div>
    }
}

#[component]
fn FormTable(word: StoredValue<conjugate::Inflector>) -> impl IntoView {
    let no_speech = !speech::is_supported();
    view! {
        <dl class="px-4 py-3 border-t border-zinc-100 dark:border-dim-800 grid sm:grid-cols-2 gap-x-6">
            {word
                .with_value(|w| w.forms())
                .into_iter()
                .map(|f| {
                    let reading = (f.kana != f.written).then(|| f.kana.clone());
                    let said = f.written.clone();
                    view! {
                        <div class="flex items-center gap-2 py-1.5">
                            <dt class="w-28 shrink-0 text-xs text-zinc-500 dark:text-dim-400">{f.form.label()}</dt>
                            <dd class="min-w-0 flex-1 font-jp text-zinc-900 dark:text-white" lang="ja">
                                <span class="block">{f.written.clone()}</span>
                                {reading.map(|r| view! { <span class="block text-[11px] text-zinc-500 dark:text-dim-400">{r}</span> })}
                            </dd>
                            <button
                                type="button"
                                class="shrink-0 p-1.5 rounded-full text-zinc-400 hover:bg-zinc-100 dark:hover:bg-dim-800 disabled:opacity-40"
                                aria-label=format!("Listen to {}", f.written)
                                disabled=no_speech
                                on:click=move |_| speech::speak(&said, || ())
                            >
                                <Icon name=IconName::Volume class="w-3.5 h-3.5" />
                            </button>
                        </div>
                    }
                })
                .collect_view()}
        </dl>
    }
}

/// How each form answered so far is going.
#[component]
fn FormScores(scores: Memo<BTreeMap<Form, Score>>) -> impl IntoView {
    view! {
        <section class="rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 p-4" aria-labelledby="form-scores">
            <h2 id="form-scores" class="text-xs font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500">
                "Your forms"
            </h2>
            <ul class="mt-2 grid grid-cols-2 sm:grid-cols-3 gap-x-6 gap-y-1">
                {move || {
                    scores
                        .get()
                        .into_iter()
                        .map(|(form, s)| {
                            let look = if s.is_weak() { "text-rose-600 dark:text-rose-400" } else { "text-matcha-700 dark:text-matcha-300" };
                            view! {
                                <li class="flex items-baseline justify-between gap-2 text-sm text-zinc-700 dark:text-dim-200">
                                    {form.label()}
                                    <span class=format!("shrink-0 text-xs font-semibold {look}")>{format!("{}/{}", s.right, s.total)}</span>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ul>
            <p class="mt-2 text-[11px] text-zinc-400 dark:text-dim-500">
                "How many of your last 5 answers for each form were right. The quiz asks more often for forms you miss or haven't tried."
            </p>
        </section>
    }
}

/// One question: a word, the form to give, and its place in the list.
#[derive(Clone, PartialEq)]
struct Asked {
    place: usize,
    word: YourWord,
    form: Form,
}

/// Asks for a form of one of your words, typed in kana or romaji,
/// weaker forms more often. Answers count toward each form's score, today's
/// reviews and the streak; your words' review schedule isn't touched, but a
/// missed form becomes a word form card on the Review page (Phase 42).
#[component]
fn FormsQuiz(words: Memo<Vec<YourWord>>, scores: Memo<BTreeMap<Form, Score>>) -> impl IntoView {
    let state = use_app_state();
    let basic = RwSignal::new(true);
    let asked = RwSignal::new(None::<Asked>);
    let typed = RwSignal::new(String::new());
    // Right or wrong, once answered.
    let result = RwSignal::new(None::<bool>);
    let unreadable = RwSignal::new(false);
    let rounds = Rounds::<Asked>::new();
    let input = NodeRef::<leptos::html::Input>::new();

    let next = move || {
        let last = asked.with_untracked(|a| a.as_ref().map(|a| a.place));
        let q = rounds.planned().or_else(|| words.with_untracked(|ws| {
            scores
                .with_untracked(|s| conjugate::question(ws, s, basic.get_untracked(), last, random_below))
                .map(|(place, form)| Asked { place, word: ws[place].clone(), form })
        }));
        typed.set(String::new());
        result.set(None);
        unreadable.set(false);
        asked.set(q);
        if let Some(i) = input.get_untracked() {
            let _ = i.focus();
        }
    };
    next();
    let start = move |missed: bool| {
        rounds.restart(missed);
        next();
        focus_soon(input);
    };
    let finish = move |right: bool| {
        result.set(Some(right));
        unreadable.set(false);
        if let Some(a) = asked.get_untracked() {
            state.record_word_form_answer(&a.word.id, a.form, right);
            rounds.answer(a, right);
        }
    };
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if result.get_untracked().is_some() {
            if !rounds.finish() {
                next();
            }
            return;
        }
        let checked = asked.with_untracked(|a| a.as_ref().and_then(|a| a.word.word.check(a.form, &typed.get_untracked())));
        match checked {
            Some(right) => finish(right),
            None => unreadable.set(typed.with_untracked(|t| !t.trim().is_empty())),
        }
    };
    let answered = move || result.with(Option::is_some);
    let choice = move |label: &'static str, value: bool| {
        view! {
            <button
                type="button"
                class=move || {
                    format!(
                        "px-3 py-1 rounded-full text-xs font-medium border transition-colors {}",
                        if basic.get() == value {
                            "bg-zinc-900 dark:bg-white border-zinc-900 dark:border-white text-white dark:text-dim-900"
                        } else {
                            "bg-white dark:bg-dim-900 border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:border-zinc-400"
                        },
                    )
                }
                aria-pressed=move || (basic.get() == value).to_string()
                on:click=move |_| {
                    if basic.get_untracked() != value {
                        basic.set(value);
                        start(false);
                    }
                }
            >
                {label}
            </button>
        }
    };

    view! {
        <section class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4" aria-label="Forms quiz">
            <div class="flex gap-2" role="group" aria-label="Which forms">
                {choice("Basic forms", true)}
                {choice("All forms", false)}
            </div>
            <RoundStatus rounds />
            <Show when=move || rounds.is_playing() fallback=move || view! { <RoundResults rounds missed on_start=start /> }>
                {move || {
                    asked
                        .get()
                        .map(|a| {
                            let (written, kana) = (a.word.word.written(), a.word.word.kana());
                            let reading = (kana != written).then_some(kana);
                            view! {
                                <div class="text-center space-y-1">
                                    <p class="font-jp text-4xl text-zinc-900 dark:text-white" lang="ja">{written}</p>
                                    {reading.map(|r| view! { <p class="font-jp text-sm text-zinc-500 dark:text-dim-400" lang="ja">{r}</p> })}
                                    <p class="text-sm text-zinc-600 dark:text-dim-300">{a.word.meaning.clone()}</p>
                                    <p class="pt-2 text-base font-bold text-sakura-600 dark:text-sakura-400">{a.form.label()}</p>
                                </div>
                            }
                        })
                }}
                <form class="max-w-md mx-auto space-y-3" on:submit=submit>
                    <input
                        node_ref=input
                        type="text"
                        class=format!("{INPUT} rounded-xl px-4 py-3 text-center font-jp text-base")
                        placeholder="Type it in kana or romaji"
                        aria-label="Your answer"
                        autocomplete="off"
                        autocapitalize="none"
                        spellcheck="false"
                        prop:value=move || typed.get()
                        prop:readOnly=answered
                        on:input=move |ev| {
                            typed.set(event_target_value(&ev));
                            unreadable.set(false);
                        }
                    />
                    <div class="text-center text-sm" aria-live="polite">
                        {move || {
                            if unreadable.get() {
                                return Some(view! { <p class="text-zinc-500 dark:text-dim-400">"That isn't kana or romaji I can read."</p> }.into_any());
                            }
                            let right = result.get()?;
                            let f = asked.with_untracked(|a| a.as_ref().and_then(|a| a.word.word.form(a.form)))?;
                            let reading = (f.kana != f.written).then_some(f.kana);
                            let (look, verdict) = if right {
                                ("text-matcha-800 dark:text-matcha-200", "Right: ")
                            } else {
                                ("text-rose-700 dark:text-rose-300", "It's ")
                            };
                            Some(
                                view! {
                                    <p class=look>
                                        {verdict} <span class="font-jp font-bold text-lg" lang="ja">{f.written}</span>
                                        {reading.map(|r| view! { <span class="font-jp ml-2 text-xs" lang="ja">{r}</span> })}
                                    </p>
                                }
                                    .into_any(),
                            )
                        }}
                    </div>
                    <div class="flex justify-center gap-2">
                        <button type="submit" class="px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold">
                            {move || if answered() { rounds.next_label() } else { "Check" }}
                        </button>
                        <Show when=move || !answered()>
                            <button
                                type="button"
                                class="px-4 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800"
                                on:click=move |_| finish(false)
                            >
                                "Show answer"
                            </button>
                        </Show>
                    </div>
                </form>
            </Show>
        </section>
    }
}

fn missed(a: &Asked) -> Missed {
    let (text, kana) = (a.word.word.written(), a.word.word.kana());
    let (answer, answer_kana) = a.word.word.form(a.form).map(|f| (f.written, f.kana)).unwrap_or_default();
    Missed {
        reading: if kana == text { String::new() } else { kana },
        text,
        about: a.form.label().to_owned(),
        answer_reading: if answer_kana == answer { String::new() } else { answer_kana },
        answer,
    }
}
