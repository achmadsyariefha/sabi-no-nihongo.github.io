//! "Look up a word": searches the offline dictionary and fills in the form.

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use sabi_core::EntryDraft;
use sabi_core::dict::{DEFAULT_LIMIT, Word};
use sabi_core::romaji::to_romaji;

use crate::components::icon::{Icon, IconName};
use crate::services::dictionary;

const INPUT: &str = "w-full rounded-xl border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-950 pl-9 pr-3 py-2 text-sm text-zinc-900 dark:text-dim-100 placeholder:text-zinc-400 dark:placeholder:text-dim-600 focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800";
/// Senses shown per result; the rest are in the dictionary but rarely needed.
const SHOWN_SENSES: usize = 3;

#[derive(Clone, PartialEq)]
enum Status {
    Idle,
    Loading,
    Ready,
    Failed(String),
}

/// Fills the draft from a dictionary word. Keeps what was typed in the
/// Japanese field if it is one of the word's spellings (say, the kana form).
fn fill(draft: &mut EntryDraft, word: &Word) {
    let typed = draft.japanese.trim();
    if !word.written.iter().chain(&word.readings).any(|f| f == typed) {
        draft.japanese = word.headword().to_owned();
    }
    draft.reading = word.reading().to_owned();
    draft.romaji = to_romaji(word.reading());
    draft.translation = word.meaning();
}

#[component]
pub fn DictLookup(draft: RwSignal<EntryDraft>) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let status = RwSignal::new(if dictionary::loaded().is_some() { Status::Ready } else { Status::Idle });
    let filled = RwSignal::new(None::<String>);

    let ensure_loaded = move || {
        if !matches!(status.get_untracked(), Status::Idle | Status::Failed(_)) {
            return;
        }
        status.set(Status::Loading);
        spawn_local(async move {
            match dictionary::load().await {
                Ok(_) => status.set(Status::Ready),
                Err(msg) => status.set(Status::Failed(msg)),
            }
        });
    };

    let results = Memo::new(move |_| {
        if status.get() != Status::Ready {
            return Vec::new();
        }
        let q = query.get();
        dictionary::loaded()
            .map(|d| d.search(&q, DEFAULT_LIMIT).into_iter().cloned().collect::<Vec<Word>>())
            .unwrap_or_default()
    });

    let use_word = move |word: Word| {
        draft.update(|d| fill(d, &word));
        filled.set(Some(word.headword().to_owned()));
        query.set(String::new());
    };

    let on_keydown = move |ev: KeyboardEvent| match ev.key().as_str() {
        // Enter picks the top result instead of submitting the whole form.
        "Enter" => {
            ev.prevent_default();
            if let Some(first) = results.get_untracked().into_iter().next() {
                use_word(first);
            }
        }
        "Escape" if !query.get_untracked().is_empty() => {
            ev.prevent_default();
            ev.stop_propagation();
            query.set(String::new());
        }
        _ => {}
    };

    let message = move || -> Option<String> {
        let q = query.get();
        match status.get() {
            Status::Loading if !q.trim().is_empty() => Some("Loading the dictionary (once, about 0.7 MB)…".to_owned()),
            Status::Failed(msg) => Some(msg),
            Status::Ready if !q.trim().is_empty() && results.with(Vec::is_empty) => Some(if q.is_ascii() {
                "No matches. Try a single English word, or type the word in Japanese.".to_owned()
            } else {
                "No matches. Try the dictionary form (食べる, not 食べた).".to_owned()
            }),
            _ => None,
        }
    };

    view! {
        <div class="rounded-2xl border border-dashed border-zinc-200 dark:border-dim-700 p-4 space-y-3">
            <label for="dict-query" class="block text-sm font-semibold text-zinc-800 dark:text-dim-200">
                "Look up a word "
                <span class="font-normal text-zinc-500 dark:text-dim-400">"(optional, fills in the fields below)"</span>
            </label>
            <div class="relative">
                <Icon
                    name=IconName::Search
                    class="w-4 h-4 absolute left-3 top-1/2 -translate-y-1/2 text-zinc-400 pointer-events-none"
                />
                <input
                    id="dict-query"
                    type="search"
                    autocomplete="off"
                    spellcheck="false"
                    class=format!("{INPUT} font-jp")
                    placeholder="食べる, たべる or eat"
                    aria-describedby="dict-status"
                    prop:value=move || query.get()
                    on:focus=move |_| ensure_loaded()
                    on:input=move |ev| {
                        filled.set(None);
                        query.set(event_target_value(&ev));
                        ensure_loaded();
                    }
                    on:keydown=on_keydown
                />
            </div>
            <div id="dict-status" role="status" class="text-xs text-zinc-500 dark:text-dim-400">
                {move || message()}
                {move || {
                    matches!(status.get(), Status::Failed(_))
                        .then(|| {
                            view! {
                                <button
                                    type="button"
                                    class="ml-2 font-semibold text-indigoPaper-600 dark:text-indigoPaper-300 hover:underline"
                                    on:click=move |_| ensure_loaded()
                                >
                                    "Try again"
                                </button>
                            }
                        })
                }}
                {move || {
                    filled
                        .get()
                        .map(|w| {
                            view! {
                                <span>
                                    "Filled in " <span class="font-jp">{w}</span>
                                    ". Change anything you like before saving."
                                </span>
                            }
                        })
                }}
            </div>
            <ul class="divide-y divide-zinc-100 dark:divide-dim-800" aria-label="Dictionary results">
                <For
                    each=move || results.get().into_iter().enumerate()
                    key=|(i, w)| (*i, w.to_line())
                    children=move |(_, word)| {
                        let head = word.headword().to_owned();
                        let reading = (word.reading() != head).then(|| word.reading().to_owned());
                        let hint = word.kanji_hint().map(str::to_owned);
                        let pos = word.pos_label();
                        let more = word.senses.len().saturating_sub(SHOWN_SENSES);
                        let senses: Vec<String> = word.senses.iter().take(SHOWN_SENSES).map(|s| s.join("; ")).collect();
                        let numbered = senses.len() > 1;
                        let label = format!("Use {head}");
                        view! {
                            <li class="py-2.5 flex items-start gap-3">
                                <div class="min-w-0 flex-1">
                                    <p class="flex flex-wrap items-baseline gap-x-2">
                                        <span class="font-jp text-lg text-zinc-900 dark:text-white">{head}</span>
                                        {reading
                                            .map(|r| {
                                                view! {
                                                    <span class="font-jp text-sm text-zinc-500 dark:text-dim-400">{r}</span>
                                                }
                                            })}
                                        {hint
                                            .map(|k| {
                                                view! {
                                                    <span class="font-jp text-xs text-zinc-400 dark:text-dim-500">
                                                        "(" {k} ")"
                                                    </span>
                                                }
                                            })}
                                        {(!pos.is_empty())
                                            .then(|| {
                                                view! {
                                                    <span class="text-[11px] text-indigoPaper-600 dark:text-indigoPaper-300">
                                                        {pos}
                                                    </span>
                                                }
                                            })}
                                    </p>
                                    <ol class="mt-0.5 text-sm text-zinc-600 dark:text-dim-300 space-y-0.5">
                                        {senses
                                            .into_iter()
                                            .enumerate()
                                            .map(|(i, s)| {
                                                view! {
                                                    <li>
                                                        {numbered
                                                            .then(|| {
                                                                view! {
                                                                    <span class="text-zinc-400 dark:text-dim-500 mr-1">
                                                                        {format!("{}.", i + 1)}
                                                                    </span>
                                                                }
                                                            })}
                                                        {s}
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ol>
                                    {(more > 0)
                                        .then(|| {
                                            view! {
                                                <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                                                    {format!("+{more} more meaning{}", if more == 1 { "" } else { "s" })}
                                                </p>
                                            }
                                        })}
                                </div>
                                <button
                                    type="button"
                                    class="shrink-0 px-3 py-1.5 rounded-lg text-xs font-semibold bg-sakura-100 dark:bg-sakura-950/60 text-sakura-700 dark:text-sakura-300 hover:bg-sakura-200 dark:hover:bg-sakura-900"
                                    aria-label=label
                                    on:click={
                                        let word = word.clone();
                                        move |_| use_word(word.clone())
                                    }
                                >
                                    "Use"
                                </button>
                            </li>
                        }
                    }
                />
            </ul>
            <p class="text-[10px] text-zinc-400 dark:text-dim-500">
                "Dictionary: "
                <a
                    href="https://www.edrdg.org/wiki/index.php/JMdict-EDICT_Dictionary_Project"
                    target="_blank"
                    rel="noopener"
                    class="underline hover:text-zinc-600 dark:hover:text-dim-300"
                >
                    "JMdict"
                </a> " by the "
                <a
                    href="https://www.edrdg.org/edrdg/licence.html"
                    target="_blank"
                    rel="noopener"
                    class="underline hover:text-zinc-600 dark:hover:text-dim-300"
                >
                    "EDRDG"
                </a> ", CC BY-SA 4.0"
            </p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eat() -> Word {
        Word {
            written: vec!["食べる".into()],
            readings: vec!["たべる".into()],
            pos: vec!["v1".into()],
            usually_kana: false,
            senses: vec![vec!["to eat".into()], vec!["to live on".into()]],
        }
    }

    #[test]
    fn fill_sets_reading_romaji_and_meaning() {
        let mut d = EntryDraft { notes: "my note".into(), ..Default::default() };
        fill(&mut d, &eat());
        assert_eq!(
            (d.japanese.as_str(), d.reading.as_str(), d.romaji.as_str(), d.translation.as_str()),
            ("食べる", "たべる", "taberu", "to eat")
        );
        assert_eq!(d.notes, "my note", "other fields are left alone");
    }

    #[test]
    fn fill_keeps_a_matching_spelling_and_replaces_other_text() {
        let mut d = EntryDraft { japanese: "たべる".into(), ..Default::default() };
        fill(&mut d, &eat());
        assert_eq!(d.japanese, "たべる");
        let mut d = EntryDraft { japanese: "食べた".into(), ..Default::default() };
        fill(&mut d, &eat());
        assert_eq!(d.japanese, "食べる");
    }
}
