//! Listening practice on the Study page (Phase 33): type the word you
//! heard, pick what a sentence means, or (Phase 48) build the sentence you
//! heard from its pieces.

use leptos::html::Input;
use leptos::prelude::*;
use sabi_core::grammar::{Example, Point};
use sabi_core::listening::{self, Scores, Sentence};
use sabi_core::building::{self, Question};
use sabi_core::{DailyEntry, grammar, jlpt};

use crate::components::audio_settings::AudioSettings;
use crate::components::furigana::{Ruby, RubySentence, reading_beside, sentence_reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::rounds::{Missed, RoundResults, RoundStatus, Rounds, focus_soon};
use crate::components::sentences_study::BuildView;
use crate::services::random::random_below;
use crate::services::speech;
use crate::state::use_app_state;

const CHIP: &str = "px-3 py-1 rounded-full text-xs font-medium border transition-colors";
const CHIP_ON: &str = "bg-zinc-900 dark:bg-white border-zinc-900 dark:border-white text-white dark:text-dim-900";
const CHIP_OFF: &str = "bg-white dark:bg-dim-900 border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:border-zinc-400";
const MAIN: &str = "px-5 py-2.5 rounded-xl bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-xs font-bold";
const SIDE: &str = "px-4 py-2.5 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800";
const RIGHT: &str = "text-matcha-800 dark:text-matcha-200";
const WRONG: &str = "text-rose-700 dark:text-rose-300";

/// A sentence that was asked, and the point it shows.
type Heard = (&'static Point, &'static Example);

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Words,
    Sentences,
    Build,
}

#[component]
pub fn ListeningStudy() -> impl IntoView {
    let state = use_app_state();
    let kind = RwSignal::new(Kind::Words);
    // Browsers only speak after a tap, so nothing plays until Start.
    let started = RwSignal::new(false);
    let supported = speech::is_supported();
    let voices = RwSignal::new(speech::japanese_voices().len());
    speech::on_voices_changed(move || {
        // The page may be gone by now.
        let _ = voices.try_set(speech::japanese_voices().len());
    });
    let scores = Memo::new(move |_| state.history.with(|h| listening::scores(h)));
    let has_words = Memo::new(move |_| state.entries.with(|l| l.iter().any(|e| listening::spoken(e).is_some())));
    on_cleanup(speech::stop);

    let kind_chip = move |value: Kind, label: &'static str| {
        view! {
            <button
                type="button"
                class=move || format!("{CHIP} {}", if kind.get() == value { CHIP_ON } else { CHIP_OFF })
                aria-pressed=move || (kind.get() == value).to_string()
                on:click=move |_| {
                    if kind.get_untracked() != value {
                        speech::stop();
                        kind.set(value);
                    }
                }
            >
                {label}
            </button>
        }
    };
    let level_chip = move |value: Option<u8>, label: String| {
        let on = move || state.grammar_level() == value;
        view! {
            <button
                type="button"
                class=move || format!("{CHIP} {}", if on() { CHIP_ON } else { CHIP_OFF })
                aria-pressed=move || on().to_string()
                on:click=move |_| state.set_grammar_level(value)
            >
                {label}
            </button>
        }
    };

    view! {
        <div class="space-y-5">
            <p class="text-sm text-zinc-600 dark:text-dim-300">
                "Hear Japanese without seeing it. Type one of your words as you heard it, pick what a sentence means, or put the pieces of a sentence you heard in order."
            </p>
            <Show when=move || !supported>
                <p class="text-sm text-rose-600 dark:text-rose-400">"This browser can't read text aloud, so there is nothing to listen to here."</p>
            </Show>
            <Show when=move || supported && voices.get() == 0>
                <p class="text-sm text-amber-700 dark:text-amber-300">
                    "No Japanese voice found on this device, so words may sound wrong or stay silent. You can add one in the device's language or text-to-speech settings."
                </p>
            </Show>
            <div class="flex flex-wrap gap-2" role="group" aria-label="What to hear">
                {kind_chip(Kind::Words, "Type the word")}
                {kind_chip(Kind::Sentences, "Understand a sentence")}
                {kind_chip(Kind::Build, "Build what you hear")}
            </div>
            <Show when=move || kind.get() == Kind::Sentences>
                <div class="flex flex-wrap gap-2" role="group" aria-label="Level">
                    {level_chip(None, "All levels".to_owned())}
                    {grammar::LEVELS.map(|l| level_chip(Some(l), jlpt::label(l))).to_vec()}
                </div>
            </Show>
            <section
                class="rounded-2xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-6 space-y-4"
                aria-label="Listening quiz"
            >
                <p class="text-xs font-semibold uppercase tracking-wider text-zinc-400">
                    {move || match kind.get() {
                        Kind::Words => "Type what you hear",
                        Kind::Sentences => "What does it mean?",
                        Kind::Build => "Build what you hear",
                    }}
                </p>
                {move || {
                    if kind.get() == Kind::Words && !has_words.get() {
                        view! {
                            <p class="py-6 text-center text-sm text-zinc-500 dark:text-dim-400">
                                "Save a word with its reading first, or try the sentences."
                            </p>
                        }
                            .into_any()
                    } else if !started.get() {
                        view! {
                            <div class="py-6 text-center">
                                <button
                                    type="button"
                                    class="px-6 py-3 rounded-full bg-sakura-500 hover:bg-sakura-600 disabled:opacity-40 text-white text-sm font-bold"
                                    disabled=!supported
                                    on:click=move |_| started.set(true)
                                >
                                    "Start listening"
                                </button>
                            </div>
                        }
                            .into_any()
                    } else {
                        match kind.get() {
                            Kind::Words => view! { <WordQuiz scores /> }.into_any(),
                            Kind::Sentences => view! { <SentenceQuiz scores /> }.into_any(),
                            Kind::Build => view! { <BuildQuiz scores /> }.into_any(),
                        }
                    }
                }}
            </section>
            <AudioSettings />
            <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                "Anything you miss or haven't heard yet comes up more often. To hear a word and pick its meaning, choose Listen on the Review page."
            </p>
        </div>
    }
}

/// Plays the question again, at the usual speed or slowly.
#[component]
fn PlayButtons(#[prop(into)] text: Signal<String>) -> impl IntoView {
    view! {
        <div class="text-center space-y-2">
            <button
                type="button"
                class="mx-auto flex items-center justify-center w-20 h-20 rounded-full bg-sakura-500 hover:bg-sakura-600 text-white shadow-sm"
                aria-label="Play again"
                title="Play again"
                on:click=move |_| text.with_untracked(|t| speech::say(t))
            >
                <Icon name=IconName::Volume class="w-9 h-9" />
            </button>
            <button
                type="button"
                class="text-xs font-semibold text-zinc-500 dark:text-dim-400 hover:underline"
                on:click=move |_| text.with_untracked(|t| speech::say_slowly(t))
            >
                "Play slowly"
            </button>
        </div>
    }
}

#[component]
fn WordQuiz(scores: Memo<Scores>) -> impl IntoView {
    let state = use_app_state();
    let rounds = Rounds::<DailyEntry>::new();
    let asked = RwSignal::new(None::<DailyEntry>);
    let typed = RwSignal::new(String::new());
    // Right or wrong, once answered.
    let result = RwSignal::new(None::<bool>);
    let unreadable = RwSignal::new(false);
    let input = NodeRef::<Input>::new();
    let spoken = Signal::derive(move || asked.with(|a| a.as_ref().and_then(listening::spoken)).unwrap_or_default());

    let next = move || {
        let last = asked.with_untracked(|a| a.as_ref().map(|e| e.id.clone()));
        let word = rounds.planned().or_else(|| state.entries.with_untracked(|list| {
            scores.with_untracked(|s| listening::next_word(list, s, last.as_deref(), random_below)).map(|i| list[i].clone())
        }));
        typed.set(String::new());
        result.set(None);
        unreadable.set(false);
        asked.set(word);
        spoken.with_untracked(|t| speech::say(t));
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
        let Some(entry) = asked.get_untracked() else { return };
        result.set(Some(right));
        unreadable.set(false);
        state.record_listening_answer(&entry.id, right);
        rounds.answer(entry, right);
    };
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if result.get_untracked().is_some() {
            if !rounds.finish() {
                next();
            }
            return;
        }
        match asked.with_untracked(|a| a.as_ref().and_then(|e| listening::check_word(e, &typed.get_untracked()))) {
            Some(right) => finish(right),
            None => unreadable.set(typed.with_untracked(|t| !t.trim().is_empty())),
        }
    };
    let answered = move || result.with(Option::is_some);

    view! {
        <RoundStatus rounds />
        <Show when=move || rounds.is_playing() fallback=move || view! { <RoundResults rounds missed=missed_word on_start=start /> }>
            <PlayButtons text=spoken />
            <form class="max-w-md mx-auto space-y-3" on:submit=submit>
                <input
                    node_ref=input
                    type="text"
                    class="w-full rounded-xl border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 px-4 py-3 text-center font-jp text-base focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800"
                    placeholder="Type it in kana or romaji"
                    aria-label="What you heard"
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
                        let e = asked.get_untracked()?;
                        let (look, verdict) = if right { (RIGHT, "Right: ") } else { (WRONG, "It's ") };
                        Some(
                            view! {
                                <p class=look>
                                    {verdict} <span class="font-jp font-bold text-lg" lang="ja"><Ruby text=e.japanese.clone() reading=e.reading.clone() /></span>
                                    <span class="font-jp ml-2 text-xs" lang="ja">{reading_beside(&e.japanese, &e.reading)}</span>
                                </p>
                                <p class="text-zinc-600 dark:text-dim-300">{e.translation}</p>
                            }
                                .into_any(),
                        )
                    }}
                </div>
                <div class="flex justify-center gap-2">
                    <button type="submit" class=MAIN>
                        {move || if answered() { rounds.next_label() } else { "Check" }}
                    </button>
                    <Show when=move || !answered()>
                        <button type="button" class=SIDE on:click=move |_| finish(false)>
                            "Show answer"
                        </button>
                    </Show>
                </div>
            </form>
        </Show>
    }
}

#[component]
fn SentenceQuiz(scores: Memo<Scores>) -> impl IntoView {
    let state = use_app_state();
    let rounds = Rounds::<Heard>::new();
    let question = RwSignal::new(None::<Sentence>);
    let picked = RwSignal::new(None::<usize>);
    let spoken = Signal::derive(move || question.with(|q| q.as_ref().map(|q| q.example.japanese.to_owned())).unwrap_or_default());

    let next = move |level: Option<u8>| {
        let last = question.with_untracked(|q| q.as_ref().map(|q| q.point.id));
        picked.set(None);
        question.set(match rounds.planned() {
            Some((point, example)) => Some(listening::sentence(point, example, level, random_below)),
            None => scores.with_untracked(|s| listening::next_sentence(s, last, level, random_below)),
        });
        spoken.with_untracked(|t| speech::say(t));
    };
    // A first question, and a new round when the level changes.
    let level = Memo::new(move |_| state.grammar_level());
    Effect::new(move |_| {
        let level = level.get();
        rounds.restart(false);
        next(level);
    });
    let start = move |missed: bool| {
        rounds.restart(missed);
        next(level.get_untracked());
    };
    let pick = move |i: usize| {
        if picked.get_untracked().is_some() {
            return;
        }
        let Some((point, example, answer)) = question.with_untracked(|q| q.as_ref().map(|q| (q.point, q.example, q.choice.answer))) else {
            return;
        };
        picked.set(Some(i));
        rounds.answer((point, example), i == answer);
        state.record_listening_answer(&listening::point_key(point), i == answer);
    };

    view! {
        <RoundStatus rounds />
        <Show when=move || rounds.is_playing() fallback=move || view! { <RoundResults rounds missed=missed_sentence on_start=start /> }>
            <PlayButtons text=spoken />
            {move || {
                question
                    .get()
                    .map(|q| {
                        let Sentence { point, example, choice } = q;
                        let answer = choice.answer;
                        view! {
                            <ol class="max-w-md mx-auto space-y-2" aria-label="What it means">
                                {choice
                                    .options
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
                                            format!("w-full px-4 py-3 rounded-xl border text-left text-sm font-medium transition-colors {look}")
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
                            <div aria-live="polite">
                                <Show when=move || picked.get().is_some()>
                                    <div class="text-center space-y-1">
                                        <p class="font-jp text-lg font-bold text-zinc-900 dark:text-white" lang="ja"><RubySentence text=example.japanese reading=example.reading /></p>
                                        {move || {
                                            sentence_reading_beside(example.japanese, example.reading)
                                                .map(|r| view! { <p class="font-jp text-xs text-zinc-500 dark:text-dim-400" lang="ja">{r}</p> })
                                        }}
                                        <p class="text-xs text-zinc-500 dark:text-dim-400">
                                            "Uses " <span class="font-jp font-semibold">{point.title}</span> {format!(": {}", point.meaning)}
                                        </p>
                                        <button type="button" class=format!("mt-2 {MAIN}") on:click=move |_| if !rounds.finish() { next(level.get_untracked()) }>
                                            {move || rounds.next_label()}
                                        </button>
                                    </div>
                                </Show>
                            </div>
                        }
                    })
            }}
        </Show>
    }
}

/// Hear a sentence, then tap its pieces into order (Phase 48).
#[component]
fn BuildQuiz(scores: Memo<Scores>) -> impl IntoView {
    let state = use_app_state();
    // A sentence's id.
    let rounds = Rounds::<&'static str>::new();
    let question = RwSignal::new(None::<Question>);
    let recent = StoredValue::new(Vec::<&'static str>::new());
    let spoken = Signal::derive(move || question.with(|q| q.as_ref().map(|q| q.line.japanese.clone())).unwrap_or_default());

    let next = move || {
        let q = match rounds.planned() {
            Some(id) => building::line_by_id(id).map(|l| building::ask(l, random_below)),
            None => recent.with_value(|r| scores.with_untracked(|s| listening::next_line(s, r, random_below))),
        };
        if let Some(q) = &q {
            recent.update_value(|r| {
                r.push(q.line.id.as_str());
                if r.len() > 30 {
                    r.remove(0);
                }
            });
        }
        question.set(q);
        spoken.with_untracked(|t| speech::say(t));
    };
    next();
    let start = move |missed: bool| {
        rounds.restart(missed);
        next();
    };
    let on_check = Callback::new(move |right: bool| {
        let Some(line) = question.with_untracked(|q| q.as_ref().map(|q| q.line)) else { return };
        rounds.answer(line.id.as_str(), right);
        state.record_listening_answer(&listening::line_key(line), right);
    });
    let go_on = Callback::new(move |()| {
        if !rounds.finish() {
            next();
        }
    });
    let next_label = Signal::derive(move || rounds.next_label());

    view! {
        <RoundStatus rounds />
        {move || {
            if !rounds.is_playing() {
                return Some(view! { <RoundResults rounds missed=missed_line on_start=start /> }.into_any());
            }
            question
                .get()
                .map(|question| {
                    view! {
                        <PlayButtons text=spoken />
                        <BuildView question on_check next=go_on next_label heard=true />
                    }
                        .into_any()
                })
        }}
    }
}

fn missed_line(id: &&'static str) -> Missed {
    let Some(line) = building::line_by_id(id) else { return Missed::default() };
    Missed { text: line.japanese.clone(), reading: line.reading.clone(), about: line.english.clone(), ..Missed::default() }
}

fn missed_word(e: &DailyEntry) -> Missed {
    Missed { text: e.japanese.clone(), reading: e.reading.clone(), about: e.translation.clone(), ..Missed::default() }
}

fn missed_sentence((_, example): &Heard) -> Missed {
    Missed {
        text: example.japanese.to_owned(),
        reading: example.reading.to_owned(),
        about: example.english.to_owned(),
        ..Missed::default()
    }
}
