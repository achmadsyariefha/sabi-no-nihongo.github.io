//! Study by JLPT level (Phase 14): browse a level's words, see which are
//! already in the journal, and add new ones in one tap.

use std::collections::BTreeSet;

use leptos::prelude::*;
use leptos::task::spawn_local;
use sabi_core::dict::{Word, search_key};
use sabi_core::settings::StudyTab;
use sabi_core::{jlpt, lists};

use crate::components::forms_study::FormsStudy;
use crate::components::grammar_study::GrammarStudy;
use crate::components::furigana::{Ruby, reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::kanji_study::KanjiStudy;
use crate::components::list_picker::ListNameInput;
use crate::components::listening_study::ListeningStudy;
use crate::components::numbers_study::NumbersStudy;
use crate::components::giving_study::GivingStudy;
use crate::components::keigo_study::KeigoStudy;
use crate::components::particles_study::ParticlesStudy;
use crate::components::sentences_study::SentencesStudy;
use crate::components::study_overview::StudyOverview;
use crate::components::verb_pairs_study::VerbPairsStudy;
use crate::services::dictionary;
use crate::state::use_app_state;

/// Rows shown at first, and added by "Show more".
const PAGE: usize = 50;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Which {
    All,
    ToLearn,
    Have,
}

#[derive(Clone, PartialEq)]
enum Dict {
    Loading,
    Ready,
    Failed(String),
}

/// One word of the level: its index in the list, how it's written, and the
/// dictionary word if there is one.
#[derive(Clone, PartialEq)]
struct Row {
    id: usize,
    head: String,
    reading: String,
    word: Option<Word>,
}

const CHIP: &str = "shrink-0 px-3 py-1 rounded-full text-xs font-medium border transition-colors";
const TAB: &str = "shrink-0 px-2.5 sm:px-4 py-1.5 rounded-full text-xs font-medium border transition-colors";
const CHIP_ON: &str = "bg-zinc-900 dark:bg-white border-zinc-900 dark:border-white text-white dark:text-dim-900";
const CHIP_OFF: &str = "bg-white dark:bg-dim-900 border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:border-zinc-400";

fn chip(active: bool) -> String {
    format!("{CHIP} {}", if active { CHIP_ON } else { CHIP_OFF })
}

#[component]
fn JlptWords() -> impl IntoView {
    let state = use_app_state();
    let level = RwSignal::new(5u8);
    let which = RwSignal::new(Which::All);
    let query = RwSignal::new(String::new());
    let shown = RwSignal::new(PAGE);
    let dict = RwSignal::new(if dictionary::loaded().is_some() { Dict::Ready } else { Dict::Loading });
    // Words added on this page, to say so on the row.
    let added = RwSignal::new(BTreeSet::<usize>::new());

    // Added words also go into this list, if one is named (Phase 26).
    let into_list = RwSignal::new(String::new());

    if dict.get_untracked() == Dict::Loading {
        spawn_local(async move {
            dict.set(match dictionary::load().await {
                Ok(_) => Dict::Ready,
                Err(e) => Dict::Failed(e),
            });
        });
    }
    // Back to the first page whenever the list changes.
    Effect::new(move |_| {
        level.track();
        which.track();
        query.track();
        shown.set(PAGE);
    });

    let have = Memo::new(move |_| {
        state.jlpt.with(|j| j.as_ref().map(|j| state.entries.with(|list| j.in_journal(list))).unwrap_or_default())
    });
    // (level, words, in journal) for each level.
    let progress = Memo::new(move |_| {
        state.jlpt.with(|j| {
            let Some(j) = j else { return Vec::new() };
            have.with(|have| {
                jlpt::LEVELS
                    .iter()
                    .map(|&l| {
                        let ids = j.at_level(l);
                        let got = ids.iter().filter(|i| have.contains(i)).count();
                        (l, ids.len(), got)
                    })
                    .collect::<Vec<_>>()
            })
        })
    });
    let rows = Memo::new(move |_| {
        let ready = dict.with(|d| *d == Dict::Ready);
        let l = level.get();
        state.jlpt.with(|j| {
            let Some(j) = j else { return Vec::new() };
            let ids = j.at_level(l);
            let words: Vec<Option<Word>> = match dictionary::loaded().filter(|_| ready) {
                Some(d) => j.dictionary_words(&ids, &d).into_iter().map(|w| w.cloned()).collect(),
                None => vec![None; ids.len()],
            };
            ids.into_iter()
                .zip(words)
                .map(|(id, word)| {
                    let listed = &j.words()[id];
                    let (head, reading) = match &word {
                        Some(w) => (w.headword().to_owned(), w.reading().to_owned()),
                        None => (
                            listed.written.first().unwrap_or(&listed.readings[0]).clone(),
                            listed.readings[0].clone(),
                        ),
                    };
                    let reading = if reading == head { String::new() } else { reading };
                    Row { id, head, reading, word }
                })
                .collect::<Vec<Row>>()
        })
    });
    let filtered = Memo::new(move |_| {
        let q = search_key(&query.get());
        let w = which.get();
        have.with(|have| {
            rows.with(|rows| {
                rows.iter()
                    .filter(|r| match w {
                        Which::All => true,
                        Which::ToLearn => !have.contains(&r.id),
                        Which::Have => have.contains(&r.id),
                    })
                    .filter(|r| {
                        q.is_empty()
                            || search_key(&r.head).contains(&q)
                            || search_key(&r.reading).contains(&q)
                            || r.word.as_ref().is_some_and(|w| search_key(&w.meaning()).contains(&q))
                    })
                    .cloned()
                    .collect::<Vec<Row>>()
            })
        })
    });

    let add = move |row: &Row| {
        let Some(word) = &row.word else { return };
        let mut draft = word.to_draft();
        into_list.with_untracked(|name| lists::set(&mut draft.tags, name, true));
        if state.save_draft(&draft, None).is_ok() {
            added.update(|a| {
                a.insert(row.id);
            });
        }
    };

    let level_tabs = move || {
        progress
            .get()
            .into_iter()
            .map(|(l, total, got)| {
                let pct = (got * 100).checked_div(total).unwrap_or(0);
                let active = move || level.get() == l;
                view! {
                    <button
                        type="button"
                        class=move || {
                            format!(
                                "flex-1 min-w-[6.5rem] text-left rounded-2xl border p-3 transition-colors {}",
                                if active() {
                                    "border-sakura-400 bg-sakura-50/70 dark:bg-sakura-950/30"
                                } else {
                                    "border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 hover:border-zinc-400"
                                },
                            )
                        }
                        aria-pressed=move || active().to_string()
                        on:click=move |_| level.set(l)
                    >
                        <span class="block text-sm font-bold text-zinc-900 dark:text-white">{jlpt::label(l)}</span>
                        <span class="block text-[11px] text-zinc-500 dark:text-dim-400">{got} " of " {total}</span>
                        <span class="mt-2 block h-1.5 rounded-full bg-zinc-100 dark:bg-dim-800 overflow-hidden">
                            <span class="block h-full bg-emerald-500" style:width=format!("{pct}%")></span>
                        </span>
                    </button>
                }
            })
            .collect_view()
    };

    let list = move || {
        let total = filtered.with(Vec::len);
        if total == 0 {
            let msg = match which.get() {
                Which::Have => "None of these are in your journal yet.",
                Which::ToLearn if query.with(String::is_empty) => "You have every word of this level. お見事！",
                _ => "No words match.",
            };
            return view! { <p class="py-12 text-center text-sm text-zinc-500 dark:text-dim-400">{msg}</p> }.into_any();
        }
        let n = shown.get().min(total);
        let page: Vec<Row> = filtered.with(|f| f[..n].to_vec());
        view! {
            <ul class="divide-y divide-zinc-100 dark:divide-dim-800 rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900">
                <For each=move || page.clone() key=|r| r.id let:row>
                    {
                        let id = row.id;
                        let in_journal = move || have.with(|h| h.contains(&id));
                        let just_added = move || added.with(|a| a.contains(&id));
                        let meaning = row.word.as_ref().map(Word::meaning);
                        let can_add = row.word.is_some();
                        let label = format!("Add {} to your journal", row.head);
                        let row = StoredValue::new(row);
                        view! {
                            <li class="px-4 py-3 flex items-center gap-3">
                                <div class="min-w-0 flex-1">
                                    <p class="flex flex-wrap items-baseline gap-x-2">
                                        <span class="font-jp text-lg text-zinc-900 dark:text-white">
                                            {row.with_value(|r| view! { <Ruby text=r.head.clone() reading=r.reading.clone() /> })}
                                        </span>
                                        <span class="font-jp text-sm text-sakura-600 dark:text-sakura-400">
                                            {move || row.with_value(|r| reading_beside(&r.head, &r.reading))}
                                        </span>
                                    </p>
                                    {match meaning {
                                        Some(m) => view! { <p class="text-sm text-zinc-600 dark:text-dim-300 line-clamp-2">{m}</p> }.into_any(),
                                        None => view! {
                                            <p class="text-xs italic text-zinc-400 dark:text-dim-500">
                                                "Not in the offline dictionary; add it from Today with your own meaning."
                                            </p>
                                        }
                                        .into_any(),
                                    }}
                                </div>
                                {move || {
                                    if in_journal() {
                                        view! {
                                            <span class="shrink-0 inline-flex items-center gap-1 text-xs font-semibold text-emerald-600 dark:text-emerald-400">
                                                <Icon name=IconName::CircleCheck class="w-4 h-4" />
                                                {if just_added() { "Added" } else { "In journal" }}
                                            </span>
                                        }
                                        .into_any()
                                    } else if can_add {
                                        let label = label.clone();
                                        view! {
                                            <button
                                                type="button"
                                                class="shrink-0 inline-flex items-center gap-1 px-3 py-1.5 rounded-full text-xs font-bold bg-sakura-500 hover:bg-sakura-600 text-white"
                                                aria-label=label
                                                on:click=move |_| row.with_value(|r| add(r))
                                            >
                                                <Icon name=IconName::Plus class="w-3.5 h-3.5" />
                                                "Add"
                                            </button>
                                        }
                                        .into_any()
                                    } else {
                                        ().into_any()
                                    }
                                }}
                            </li>
                        }
                    }
                </For>
            </ul>
            {(n < total)
                .then(|| {
                    view! {
                        <button
                            type="button"
                            class="mx-auto block px-4 py-2 rounded-full border border-zinc-300 dark:border-dim-700 text-sm font-semibold text-zinc-700 dark:text-dim-200 hover:bg-zinc-50 dark:hover:bg-dim-800"
                            on:click=move |_| shown.update(|s| *s += PAGE)
                        >
                            "Show more (" {total - n} " left)"
                        </button>
                    }
                })}
        }
        .into_any()
    };

    view! {
        <div class="space-y-5">
            <p class="text-sm text-zinc-500 dark:text-dim-400">
                "See which words of each level you have, and add new ones to your journal in one tap. Added words are dated today and go into review like any other."
            </p>
            <Show
                when=move || state.jlpt.with(Option::is_some)
                fallback=|| view! { <p class="py-12 text-center text-sm text-zinc-500 dark:text-dim-400">"Loading the JLPT lists…"</p> }
            >
                <div class="flex gap-2 overflow-x-auto pb-1 -mx-4 px-4 sm:mx-0 sm:px-0" role="group" aria-label="JLPT level">
                    {level_tabs}
                </div>
                <div class="flex flex-col sm:flex-row gap-3">
                    <label class="relative flex-1">
                        <span class="sr-only">"Search this level"</span>
                        <span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-zinc-400">
                            <Icon name=IconName::Search />
                        </span>
                        <input
                            type="search"
                            class="w-full rounded-full border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 pl-10 pr-4 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800"
                            placeholder="Search kanji, reading or meaning…"
                            prop:value=move || query.get()
                            on:input=move |ev| query.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="flex gap-2" role="group" aria-label="Which words">
                        {[(Which::All, "All"), (Which::ToLearn, "To learn"), (Which::Have, "In journal")]
                            .into_iter()
                            .map(|(w, name)| {
                                view! {
                                    <button
                                        type="button"
                                        class=move || format!("{} py-2", chip(which.get() == w))
                                        aria-pressed=move || (which.get() == w).to_string()
                                        on:click=move |_| which.set(w)
                                    >
                                        {name}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
                <div class="flex flex-wrap items-center gap-2 text-sm text-zinc-600 dark:text-dim-300">
                    <span>"Put added words in a list"</span>
                    <ListNameInput value=into_list id="study-lists" label="List for added words" placeholder="Optional, e.g. JLPT N5" />
                </div>
                {move || match dict.get() {
                    Dict::Loading => Some(view! { <p class="text-xs text-zinc-500">"Loading meanings from the dictionary…"</p> }.into_any()),
                    Dict::Failed(e) => Some(view! { <p class="text-xs text-sakura-600 dark:text-sakura-400">{e}</p> }.into_any()),
                    Dict::Ready => None,
                }}
                {list}
                <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                    "Levels from Jonathan Waller's JLPT lists (CC BY), unofficial. Meanings from JMdict (EDRDG, CC BY-SA 4.0)."
                </p>
            </Show>
        </div>
    }
}

/// The Study page: JLPT words by level (Phase 14), your kanji (Phase 17),
/// grammar notes (Phase 27), word forms (Phase 28), listening (Phase 33),
/// numbers (Phase 35), verb pairs (Phase 38), particles (Phase 40),
/// sentence building (Phase 45), keigo (Phase 55) and giving (Phase 56),
/// with an overview of them all (Phase 30). Opens on the part you were last on.
#[component]
pub fn StudyPage() -> impl IntoView {
    let state = use_app_state();
    let view = Memo::new(move |_| state.settings.with(|s| s.study_tab));
    let tab = move |v: StudyTab, name: &'static str| {
        view! {
            <button
                type="button"
                role="tab"
                class=move || format!("{TAB} {}", if view.get() == v { CHIP_ON } else { CHIP_OFF })
                aria-selected=move || (view.get() == v).to_string()
                on:click=move |_| state.set_study_tab(v)
            >
                {name}
            </button>
        }
    };
    view! {
        <div class="max-w-3xl mx-auto space-y-5">
            <div class="space-y-3">
                <div>
                    <p class="text-xs font-semibold uppercase tracking-wider text-sakura-600 dark:text-sakura-400">"Study"</p>
                    <h1 class="text-2xl font-bold text-zinc-900 dark:text-white">
                        {move || match view.get() {
                            StudyTab::Overview => "Overview",
                            StudyTab::Words => "JLPT words",
                            StudyTab::Kanji => "Your kanji",
                            StudyTab::Grammar => "Grammar notes",
                            StudyTab::Forms => "Word forms",
                            StudyTab::Listening => "Listening",
                            StudyTab::Numbers => "Numbers and counters",
                            StudyTab::Pairs => "Verb pairs",
                            StudyTab::Particles => "Particles",
                            StudyTab::Sentences => "Sentence building",
                            StudyTab::Keigo => "Keigo",
                            StudyTab::Giving => "Giving and receiving",
                        }}
                    </h1>
                </div>
                <div class="flex flex-wrap gap-1.5 sm:gap-2" role="tablist" aria-label="What to study">
                    {tab(StudyTab::Overview, "Overview")}
                    {tab(StudyTab::Words, "JLPT")}
                    {tab(StudyTab::Kanji, "Kanji")}
                    {tab(StudyTab::Grammar, "Grammar")}
                    {tab(StudyTab::Forms, "Forms")}
                    {tab(StudyTab::Listening, "Listening")}
                    {tab(StudyTab::Numbers, "Numbers")}
                    {tab(StudyTab::Pairs, "Verb pairs")}
                    {tab(StudyTab::Particles, "Particles")}
                    {tab(StudyTab::Sentences, "Sentences")}
                    {tab(StudyTab::Giving, "Giving")}
                    {tab(StudyTab::Keigo, "Keigo")}
                </div>
            </div>
            {move || match view.get() {
                StudyTab::Overview => view! { <StudyOverview /> }.into_any(),
                StudyTab::Words => view! { <JlptWords /> }.into_any(),
                StudyTab::Kanji => view! { <KanjiStudy /> }.into_any(),
                StudyTab::Grammar => view! { <GrammarStudy /> }.into_any(),
                StudyTab::Forms => view! { <FormsStudy /> }.into_any(),
                StudyTab::Listening => view! { <ListeningStudy /> }.into_any(),
                StudyTab::Numbers => view! { <NumbersStudy /> }.into_any(),
                StudyTab::Pairs => view! { <VerbPairsStudy /> }.into_any(),
                StudyTab::Particles => view! { <ParticlesStudy /> }.into_any(),
                StudyTab::Sentences => view! { <SentencesStudy /> }.into_any(),
                StudyTab::Keigo => view! { <KeigoStudy /> }.into_any(),
                StudyTab::Giving => view! { <GivingStudy /> }.into_any(),
            }}
        </div>
    }
}
