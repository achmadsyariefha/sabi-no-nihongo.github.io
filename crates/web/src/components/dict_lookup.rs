//! "Look up a word": searches the offline dictionary and fills in the form.
//!
//! Finds words typed in kanji, kana, romaji or English, and inflected forms
//! (食べた finds 食べる). Each result can show its kanji: strokes, school
//! grade, readings and meanings.

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use sabi_core::EntryDraft;
use sabi_core::dict::{DEFAULT_LIMIT, Word};
use sabi_core::examples::Example;
use sabi_core::kanji::Kanji;
use sabi_core::romaji::{from_romaji, to_romaji};

use crate::components::icon::{Icon, IconName};
use crate::components::jlpt_badge::JlptBadge;
use crate::services::dictionary;
use crate::state::use_app_state;

const INPUT: &str = "w-full rounded-xl border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-950 pl-9 pr-3 py-2 text-sm text-zinc-900 dark:text-dim-100 placeholder:text-zinc-400 dark:placeholder:text-dim-600 focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800";
/// Senses shown per result; the rest are in the dictionary but rarely needed.
const SHOWN_SENSES: usize = 3;

/// A result as the list shows it.
#[derive(Clone, PartialEq)]
struct Shown {
    word: Word,
    /// Inflections undone to reach the word, dictionary form outward.
    inflection: Vec<&'static str>,
    from_romaji: bool,
}

/// One line about a kanji: `"9 strokes · grade 2 · #328 most used"`.
fn kanji_summary(k: &Kanji) -> String {
    let mut parts = vec![format!("{} stroke{}", k.strokes, if k.strokes == 1 { "" } else { "s" })];
    parts.extend(k.grade_label());
    parts.extend(k.frequency.map(|f| format!("#{f} most used")));
    parts.join(" · ")
}

/// KANJIDIC marks where a kun reading's kana ending starts with `.`:
/// `た.べる` is read た for the kanji, then べる. Returns (`"た"`, `"べる"`).
fn split_okurigana(reading: &str) -> (String, String) {
    match reading.split_once('.') {
        Some((stem, ending)) => (stem.to_owned(), ending.to_owned()),
        None => (reading.to_owned(), String::new()),
    }
}

/// `"negative → past"`: how the typed text was undone, read outward.
fn inflection_note(reasons: &[&str]) -> String {
    reasons.join(" → ")
}

#[derive(Clone, PartialEq)]
enum Status {
    Idle,
    Loading,
    Ready,
    Failed(String),
}

/// Fills the draft from a dictionary word. Keeps what was typed in the
/// Japanese field if it is one of the word's spellings (say, the kana form).
/// Puts a sentence in the form's example fields. Tatoeba gives no reading.
fn fill_example(draft: &mut EntryDraft, example: &Example) {
    draft.example_japanese = example.japanese.clone();
    draft.example_reading = String::new();
    draft.example_translation = example.english.clone();
}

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
    let state = use_app_state();
    let query = RwSignal::new(String::new());
    let status = RwSignal::new(if dictionary::loaded().is_some() { Status::Ready } else { Status::Idle });
    let filled = RwSignal::new(None::<String>);
    // Example sentences load separately, on first use.
    let examples_status = RwSignal::new(if dictionary::examples().is_some() { Status::Ready } else { Status::Idle });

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
            .map(|d| {
                d.lookup(&q, DEFAULT_LIMIT)
                    .into_iter()
                    .map(|h| Shown { word: h.word.clone(), inflection: h.inflection, from_romaji: h.from_romaji })
                    .collect::<Vec<Shown>>()
            })
            .unwrap_or_default()
    });
    // "Reading “taberu” as たべる" when romaji found something.
    let romaji_note = move || {
        results.with(|r| r.iter().any(|s| s.from_romaji)).then(|| from_romaji(&query.get())).flatten()
    };

    let use_word = move |word: Word| {
        draft.update(|d| fill(d, &word));
        filled.set(Some(word.headword().to_owned()));
        query.set(String::new());
    };
    let use_with_example = move |word: Word, example: Example| {
        draft.update(|d| {
            fill(d, &word);
            fill_example(d, &example);
        });
        filled.set(Some(format!("{} and an example sentence", word.headword())));
        query.set(String::new());
    };

    let on_keydown = move |ev: KeyboardEvent| match ev.key().as_str() {
        // Enter picks the top result instead of submitting the whole form.
        "Enter" => {
            ev.prevent_default();
            if let Some(first) = results.get_untracked().into_iter().next() {
                use_word(first.word);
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
            Status::Loading if !q.trim().is_empty() => Some("Loading the dictionary (once, about 0.8 MB)…".to_owned()),
            Status::Failed(msg) => Some(msg),
            Status::Ready if !q.trim().is_empty() && results.with(Vec::is_empty) => Some(if q.is_ascii() {
                "No matches. Try one English word, or the Japanese in romaji (taberu) or kana.".to_owned()
            } else {
                "No matches. Check the spelling, or leave out particles like を or が.".to_owned()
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
                    placeholder="食べた, taberu or eat"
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
                    romaji_note()
                        .map(|kana| {
                            view! {
                                <span>
                                    "Reading “" {query.get().trim().to_owned()} "” as "
                                    <span class="font-jp">{kana}</span> "."
                                </span>
                            }
                        })
                }}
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
                    key=|(i, s)| (*i, s.word.to_line(), s.inflection.join(","))
                    children=move |(_, shown)| {
                        let Shown { word, inflection, .. } = shown;
                        let typed = query.get_untracked().trim().to_owned();
                        let note = (!inflection.is_empty()).then(|| inflection_note(&inflection));
                        let kanji: Vec<Kanji> = dictionary::kanji()
                            .zip(word.written.first())
                            .map(|(list, w)| list.in_text(w).into_iter().cloned().collect())
                            .unwrap_or_default();
                        let open_kanji = RwSignal::new(None::<char>);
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
                                        <JlptBadge level=Signal::derive({
                                            let word = word.clone();
                                            move || state.jlpt.with(|j| j.as_ref().and_then(|j| j.level_of_word(&word)))
                                        }) />
                                        {(!pos.is_empty())
                                            .then(|| {
                                                view! {
                                                    <span class="text-[11px] text-indigoPaper-600 dark:text-indigoPaper-300">
                                                        {pos}
                                                    </span>
                                                }
                                            })}
                                    </p>
                                    {note
                                        .map(|n| {
                                            view! {
                                                <p class="text-[11px] text-emerald-700 dark:text-emerald-400">
                                                    "from " <span class="font-jp">{typed.clone()}</span> ": " {n}
                                                </p>
                                            }
                                        })}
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
                                    <KanjiDetails kanji open=open_kanji />
                                    <ExampleSentences
                                        word=word.clone()
                                        status=examples_status
                                        on_use=Callback::new({
                                            let word = word.clone();
                                            move |ex: Example| use_with_example(word.clone(), ex)
                                        })
                                    />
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
                </a> " and "
                <a
                    href="https://www.edrdg.org/wiki/index.php/KANJIDIC_Project"
                    target="_blank"
                    rel="noopener"
                    class="underline hover:text-zinc-600 dark:hover:text-dim-300"
                >
                    "KANJIDIC"
                </a> " by the "
                <a
                    href="https://www.edrdg.org/edrdg/licence.html"
                    target="_blank"
                    rel="noopener"
                    class="underline hover:text-zinc-600 dark:hover:text-dim-300"
                >
                    "EDRDG"
                </a> ", CC BY-SA 4.0. Examples: "
                <a href="https://tatoeba.org" target="_blank" rel="noopener" class="underline hover:text-zinc-600 dark:hover:text-dim-300">
                    "Tatoeba"
                </a> ", CC BY 2.0 FR. JLPT levels: Jonathan Waller's lists, CC BY (unofficial)"
            </p>
        </div>
    }
}

/// "Example sentences" under a result: loads the sentence list on first
/// open, then shows up to three sentences for the word, each of which can
/// be used with the word.
#[component]
fn ExampleSentences(word: Word, status: RwSignal<Status>, on_use: Callback<Example>) -> impl IntoView {
    let open = RwSignal::new(false);
    let word = StoredValue::new(word);
    let found = move || -> Vec<Example> {
        status.track();
        dictionary::examples().map(|list| word.with_value(|w| list.for_word(w).into_iter().cloned().collect())).unwrap_or_default()
    };
    // Once the list is here, words without sentences show no button.
    let has_none = move || status.get() == Status::Ready && found().is_empty();
    let toggle = move |_| {
        open.update(|o| *o = !*o);
        if open.get_untracked() && matches!(status.get_untracked(), Status::Idle | Status::Failed(_)) {
            status.set(Status::Loading);
            spawn_local(async move {
                match dictionary::load_examples().await {
                    Ok(_) => status.set(Status::Ready),
                    Err(msg) => status.set(Status::Failed(msg)),
                }
            });
        }
    };

    view! {
        <Show when=move || !has_none()>
            <div class="mt-1.5">
                <button
                    type="button"
                    class="text-[11px] font-semibold text-indigoPaper-600 dark:text-indigoPaper-300 hover:underline"
                    aria-expanded=move || open.get().to_string()
                    on:click=toggle
                >
                    {move || if open.get() { "Hide example sentences" } else { "Example sentences" }}
                </button>
                <Show when=move || open.get()>
                    {move || match status.get() {
                        Status::Loading => {
                            view! {
                                <p class="mt-1 text-[11px] text-zinc-500 dark:text-dim-400">
                                    "Loading example sentences (once, about 1.5 MB)…"
                                </p>
                            }
                                .into_any()
                        }
                        Status::Failed(msg) => view! { <p class="mt-1 text-[11px] text-rose-600 dark:text-rose-400">{msg}</p> }.into_any(),
                        Status::Idle => ().into_any(),
                        Status::Ready => {
                            view! {
                                <ul class="mt-1.5 space-y-2 border-l-2 border-indigoPaper-200 dark:border-dim-700 pl-3">
                                    {found()
                                        .into_iter()
                                        .map(|ex| {
                                            let url = ex.url();
                                            let pick = ex.clone();
                                            view! {
                                                <li class="text-sm">
                                                    <p class="font-jp text-zinc-900 dark:text-white">{ex.japanese}</p>
                                                    <p class="text-xs text-zinc-500 dark:text-dim-400">{ex.english}</p>
                                                    <p class="mt-0.5 flex flex-wrap items-center gap-x-3 gap-y-0.5 text-[11px]">
                                                        <button
                                                            type="button"
                                                            class="whitespace-nowrap font-semibold text-sakura-600 dark:text-sakura-400 hover:underline"
                                                            on:click=move |_| on_use.run(pick.clone())
                                                        >
                                                            "Use with this sentence"
                                                        </button>
                                                        <a
                                                            href=url
                                                            target="_blank"
                                                            rel="noopener"
                                                            class="whitespace-nowrap text-zinc-400 dark:text-dim-500 hover:underline"
                                                        >
                                                            {format!("Tatoeba #{}", ex.id)}
                                                        </a>
                                                    </p>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            }
                                .into_any()
                        }
                    }}
                </Show>
            </div>
        </Show>
    }
}

/// Buttons for a word's kanji; the one chosen opens its details below.
#[component]
fn KanjiDetails(kanji: Vec<Kanji>, open: RwSignal<Option<char>>) -> impl IntoView {
    if kanji.is_empty() {
        return ().into_any();
    }
    let details = kanji.clone();
    view! {
        <div class="mt-1.5">
            <div class="flex flex-wrap items-center gap-1" role="group" aria-label="Kanji details">
                {kanji
                    .into_iter()
                    .map(|k| {
                        let c = k.literal;
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    format!(
                                        "font-jp text-sm px-1.5 py-0.5 rounded-md border {}",
                                        if open.get() == Some(c) {
                                            "border-indigoPaper-400 bg-indigoPaper-50 dark:bg-indigoPaper-950/50 text-indigoPaper-700 dark:text-indigoPaper-200"
                                        } else {
                                            "border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800"
                                        },
                                    )
                                }
                                aria-expanded=move || (open.get() == Some(c)).to_string()
                                aria-label=format!("Kanji {c}")
                                on:click=move |_| open.update(|o| *o = if *o == Some(c) { None } else { Some(c) })
                            >
                                {c.to_string()}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            {move || {
                let c = open.get()?;
                let k = details.iter().find(|k| k.literal == c)?.clone();
                let list = |items: &[String]| items.join("、");
                Some(
                    view! {
                        <div class="mt-2 flex gap-3 rounded-xl bg-zinc-50 dark:bg-dim-900 p-3">
                            <span class="font-jp text-4xl leading-none text-zinc-900 dark:text-white">{c.to_string()}</span>
                            <dl class="min-w-0 text-xs text-zinc-600 dark:text-dim-300 space-y-0.5">
                                <dd class="text-zinc-500 dark:text-dim-400">{kanji_summary(&k)}</dd>
                                {(!k.meanings.is_empty())
                                    .then(|| view! { <dd class="text-zinc-800 dark:text-dim-100">{k.meanings.join(", ")}</dd> })}
                                {(!k.on.is_empty())
                                    .then(|| {
                                        view! {
                                            <dd>
                                                <dt class="inline font-semibold">"On: "</dt>
                                                <span class="font-jp">{list(&k.on)}</span>
                                            </dd>
                                        }
                                    })}
                                {(!k.kun.is_empty())
                                    .then(|| {
                                        let n = k.kun.len();
                                        view! {
                                            <dd>
                                                <dt class="inline font-semibold">"Kun: "</dt>
                                                <span class="font-jp">
                                                    {k
                                                        .kun
                                                        .iter()
                                                        .enumerate()
                                                        .map(|(i, r)| {
                                                            let (stem, ending) = split_okurigana(r);
                                                            view! {
                                                                {stem}
                                                                <span class="text-zinc-400 dark:text-dim-500">{ending}</span>
                                                                {(i + 1 < n).then_some("、")}
                                                            }
                                                        })
                                                        .collect_view()}
                                                </span>
                                            </dd>
                                        }
                                    })}
                            </dl>
                        </div>
                    },
                )
            }}
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kanji_summary_and_inflection_note() {
        let k = Kanji {
            literal: '食',
            strokes: 9,
            grade: Some(2),
            frequency: Some(328),
            on: vec![],
            kun: vec![],
            meanings: vec![],
        };
        assert_eq!(kanji_summary(&k), "9 strokes · grade 2 · #328 most used");
        let one = Kanji { literal: '一', strokes: 1, grade: None, frequency: None, ..k };
        assert_eq!(kanji_summary(&one), "1 stroke");
        assert_eq!(inflection_note(&["negative", "past"]), "negative → past");
        assert_eq!(split_okurigana("た.べる"), ("た".to_owned(), "べる".to_owned()));
        assert_eq!(split_okurigana("もの"), ("もの".to_owned(), String::new()));
    }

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
        let ex = Example { id: 1, japanese: "昼食を食べよう。".into(), english: "Let's eat lunch.".into() };
        let mut with = EntryDraft { example_reading: "old".into(), ..Default::default() };
        fill_example(&mut with, &ex);
        assert_eq!(
            (with.example_japanese.as_str(), with.example_reading.as_str(), with.example_translation.as_str()),
            ("昼食を食べよう。", "", "Let's eat lunch.")
        );
        let mut d = EntryDraft { japanese: "食べた".into(), ..Default::default() };
        fill(&mut d, &eat());
        assert_eq!(d.japanese, "食べる");
    }
}
