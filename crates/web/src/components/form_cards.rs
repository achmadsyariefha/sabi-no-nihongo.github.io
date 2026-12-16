//! Word form cards on the Review page (Phase 42): forms you missed in a
//! quiz come back here, typed in kana or romaji, until you know them (see
//! `sabi_core::form_cards`).

use leptos::prelude::*;
use leptos::task::spawn_local;
use sabi_core::conjugate::{self, YourWord};
use sabi_core::form_cards::{self, Due};

use crate::components::icon::{Icon, IconName};
use crate::components::rounds::focus_soon;
use crate::services::{clock, dictionary, speech};
use crate::state::use_app_state;

const INPUT: &str = "w-full rounded-xl px-4 py-3 border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 text-center font-jp text-base focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800";
const MAIN: &str = "px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold";
const PLAIN: &str = "px-4 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800";

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The panel: how your form cards stand, and a review of the due ones.
/// Hidden until you have missed a form in a quiz.
#[component]
pub fn FormCardsPanel() -> impl IntoView {
    let state = use_app_state();
    let progress = Memo::new(move |_| {
        let cutoff = clock::start_of_day_ms(state.today.get().next());
        state.entries.with(|e| state.form_srs.with(|s| form_cards::progress(e, s, cutoff)))
    });
    // Opened from Today's "Review forms".
    let reviewing = RwSignal::new(state.open_form_review.get_untracked());
    state.open_form_review.set(false);
    let panel = NodeRef::<leptos::html::Section>::new();
    if reviewing.get_untracked() {
        Effect::new(move |_| {
            if let Some(p) = panel.get() {
                p.scroll_into_view();
            }
        });
    }

    view! {
        <Show when=move || progress.with(|p| p.due + p.learning + p.known > 0)>
            <section node_ref=panel class="rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 p-4 sm:p-5 space-y-4 scroll-mt-20" aria-label="Word forms to review">
                <div class="flex items-center justify-between gap-3">
                    <div class="min-w-0">
                        <h2 class="text-sm font-bold text-zinc-900 dark:text-white">"Word forms to review"</h2>
                        <p class="text-xs text-zinc-600 dark:text-dim-300">
                            {move || {
                                let p = progress.get();
                                let mut parts = vec![format!("{} due today", p.due)];
                                if p.learning > 0 {
                                    parts.push(format!("{} later", p.learning));
                                }
                                if p.known > 0 {
                                    parts.push(format!("{} known", p.known));
                                }
                                parts.join(" · ")
                            }}
                        </p>
                    </div>
                    <Show when=move || reviewing.get() || progress.with(|p| p.due > 0)>
                        <button
                            type="button"
                            class=move || {
                                format!(
                                    "shrink-0 px-4 py-2 rounded-full text-xs font-bold {}",
                                    if reviewing.get() {
                                        "bg-zinc-200 dark:bg-dim-800 text-zinc-700 dark:text-dim-200"
                                    } else {
                                        "bg-sakura-500 hover:bg-sakura-600 text-white"
                                    },
                                )
                            }
                            on:click=move |_| reviewing.update(|r| *r = !*r)
                        >
                            {move || if reviewing.get() { "Stop" } else { "Review" }}
                        </button>
                    </Show>
                </div>
                <Show
                    when=move || reviewing.get()
                    fallback=|| {
                        view! {
                            <p class="text-xs text-zinc-500 dark:text-dim-400">
                                "Forms you miss in the word form quiz or mixed practice come back here, further apart each time you get them right. After 3 weeks they count as known."
                            </p>
                        }
                    }
                >
                    <FormCardReview />
                </Show>
            </section>
        </Show>
    }
}

#[derive(Clone, PartialEq)]
enum Load {
    Loading,
    Ready,
    Failed(String),
}

#[component]
fn FormCardReview() -> impl IntoView {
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
    // The card asked, fixed until "Next" so answering doesn't move it.
    let current = RwSignal::new(None::<(Due, YourWord)>);
    let typed = RwSignal::new(String::new());
    let result = RwSignal::new(None::<bool>);
    let unreadable = RwSignal::new(false);
    let done = RwSignal::new((0usize, 0usize));
    let input = NodeRef::<leptos::html::Input>::new();

    let next = move || {
        let now = clock::now_ms();
        let card = words.with_untracked(|ws| {
            state.form_srs.with_untracked(|s| form_cards::due(ws, s, now)).into_iter().next().map(|d| {
                let w = ws[d.place].clone();
                (d, w)
            })
        });
        typed.set(String::new());
        result.set(None);
        unreadable.set(false);
        current.set(card);
        focus_soon(input);
    };
    Effect::new(move |_| {
        if load.with(|l| *l == Load::Ready) && words.with(|w| !w.is_empty()) {
            next();
        }
    });
    let finish = move |right: bool| {
        let Some((d, _)) = current.get_untracked() else { return };
        result.set(Some(right));
        unreadable.set(false);
        state.review_form_card(&d.key, d.form, right);
        done.update(|(n, r)| {
            *n += 1;
            *r += usize::from(right);
        });
    };
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if result.get_untracked().is_some() {
            next();
            return;
        }
        let checked = current.with_untracked(|c| c.as_ref().and_then(|(d, w)| w.word.check(d.form, &typed.get_untracked())));
        match checked {
            Some(right) => finish(right),
            None => unreadable.set(typed.with_untracked(|t| !t.trim().is_empty())),
        }
    };
    let answered = move || result.with(Option::is_some);
    let no_speech = !speech::is_supported();

    move || match load.get() {
        Load::Loading => view! { <p class="py-6 text-center text-sm text-zinc-500 dark:text-dim-400">"Loading the dictionary…"</p> }.into_any(),
        Load::Failed(e) => view! { <p class="py-6 text-center text-sm text-sakura-600 dark:text-sakura-400">{e}</p> }.into_any(),
        Load::Ready => {
            let Some((d, w)) = current.get() else {
                let (n, right) = done.get();
                let summary = if n == 0 {
                    "No word forms are due right now.".to_owned()
                } else {
                    format!("Done for now: {right} of {} right.", plural(n, "card", "cards"))
                };
                return view! {
                    <div class="py-4 text-center space-y-1">
                        <p class="font-jp-serif text-3xl font-bold text-zinc-900 dark:text-white">"完了"</p>
                        <p class="text-sm text-zinc-600 dark:text-dim-300">{summary}</p>
                        <p class="text-xs text-zinc-500 dark:text-dim-400">"Ones you missed come back in 10 minutes."</p>
                    </div>
                }
                .into_any();
            };
            let (written, kana) = (w.word.written(), w.word.kana());
            let reading = (kana != written).then_some(kana);
            let answer = w.word.form(d.form);
            let verdict = move || {
                if unreadable.get() {
                    return Some(view! { <p class="text-zinc-500 dark:text-dim-400">"That isn't kana or romaji I can read."</p> }.into_any());
                }
                let right = result.get()?;
                let f = answer.clone()?;
                let reading = (f.kana != f.written).then(|| f.kana.clone());
                let (look, verdict) =
                    if right { ("text-matcha-800 dark:text-matcha-200", "Right: ") } else { ("text-rose-700 dark:text-rose-300", "It's ") };
                let spoken = f.written.clone();
                Some(
                    view! {
                        <p class=look>
                            {verdict}
                            <span class="font-jp font-bold text-lg" lang="ja">{f.written}</span>
                            {reading.map(|r| view! { <span class="font-jp ml-2 text-xs" lang="ja">{r}</span> })}
                            <button
                                type="button"
                                class="ml-1 p-1.5 align-middle rounded-full hover:bg-zinc-100 dark:hover:bg-dim-800 disabled:opacity-40"
                                aria-label="Listen"
                                disabled=no_speech
                                on:click=move |_| speech::speak(&spoken, || ())
                            >
                                <Icon name=IconName::Volume class="w-3.5 h-3.5" />
                            </button>
                        </p>
                        <p class="text-xs text-zinc-500 dark:text-dim-400">
                            {if right { "Next time: in a day or more." } else { "Back in 10 minutes." }}
                        </p>
                    }
                        .into_any(),
                )
            };
            view! {
                <div class="text-center space-y-1">
                    <p class="font-jp text-4xl text-zinc-900 dark:text-white" lang="ja">{written}</p>
                    {reading.map(|r| view! { <p class="font-jp text-sm text-zinc-500 dark:text-dim-400" lang="ja">{r}</p> })}
                    <p class="text-sm text-zinc-600 dark:text-dim-300">{w.meaning.clone()}</p>
                    <p class="pt-2 text-base font-bold text-sakura-600 dark:text-sakura-400">{d.form.label()}</p>
                </div>
                <form class="max-w-md mx-auto space-y-3" on:submit=submit>
                    <input
                        node_ref=input
                        type="text"
                        class=INPUT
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
                    <div class="text-center text-sm space-y-1" aria-live="polite">
                        {verdict}
                    </div>
                    <div class="flex justify-center gap-2">
                        <button type="submit" class=MAIN>
                            {move || if answered() { "Next" } else { "Check" }}
                        </button>
                        <Show when=move || !answered()>
                            <button type="button" class=PLAIN on:click=move |_| finish(false)>
                                "Show answer"
                            </button>
                        </Show>
                    </div>
                </form>
            }
            .into_any()
        }
    }
}
