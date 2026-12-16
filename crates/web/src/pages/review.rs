use leptos::ev;
use leptos::prelude::*;
use leptos_router::components::A;
use sabi_core::DailyEntry;
use sabi_core::jlpt;
use sabi_core::quiz::{self, CHOICES, QuizMode};
use sabi_core::review::{self, Mark, ReviewFilter};
use sabi_core::sentence::{self, BuildSentence, FillBlank};
use sabi_core::srs::{self, Rating};
use wasm_bindgen::JsCast;

use crate::components::form_cards::FormCardsPanel;
use crate::components::audio_settings::AudioSettings;
use crate::components::empty_state::EmptyState;
use crate::components::heatmap::{Heatmap, Palette};
use crate::components::furigana::{FuriganaToggle, Ruby, RubySentence, reading_beside};
use crate::components::icon::{Icon, IconName};
use crate::components::jlpt_badge::JlptBadge;
use crate::components::quiz_card::QuizCard;
use crate::components::review_stats::ReviewStatsPanel;
use crate::components::weekly::WeeklySummary;
use crate::services::random::random_below;
use crate::services::base::app_href;
use crate::services::{clock, dictionary, speech};
use crate::state::use_app_state;

const TOOL_BTN: &str = "p-2 rounded-xl bg-white dark:bg-dim-800 border border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-700 transition-colors";
const NAV_BTN: &str = "px-4 py-2.5 rounded-xl bg-white dark:bg-dim-800 border border-zinc-200 dark:border-dim-700 text-xs font-bold text-zinc-700 dark:text-dim-300 disabled:opacity-40 hover:bg-zinc-50 dark:hover:bg-dim-700 flex items-center gap-1.5";

fn short_label(mode: QuizMode) -> &'static str {
    match mode {
        QuizMode::Flashcards => "Flashcards",
        QuizMode::TypeReading => "Type reading",
        QuizMode::Choice => "Pick meaning",
        QuizMode::FillBlank => "Fill blank",
        QuizMode::BuildSentence => "Build",
        QuizMode::Listen => "Listen",
    }
}

/// The word and example lists the sentence modes need.
#[derive(Clone, PartialEq)]
enum Sentences {
    Idle,
    Loading,
    Ready,
    Failed(String),
}

/// A question in one of the sentence modes.
#[derive(Clone, PartialEq)]
enum SentenceQuestion {
    Fill(FillBlank),
    Build(BuildSentence),
}

fn filter_btn(active: bool) -> &'static str {
    if active {
        "flex items-center gap-1 px-2.5 py-1 rounded-lg font-semibold bg-white dark:bg-dim-700 text-zinc-900 dark:text-white shadow-sm"
    } else {
        "flex items-center gap-1 px-2.5 py-1 rounded-lg font-semibold text-zinc-500 dark:text-dim-400"
    }
}

#[component]
pub fn ReviewPage() -> impl IntoView {
    let state = use_app_state();
    let session = state.review;

    // Time used to order the Due queue. Updated on each answer, not on a
    // timer, so the current card never changes under the user.
    let now_ms = RwSignal::new(clock::now_ms());

    // Rebuild the deck only when the words, filter or shuffle change
    // (or, for Due, the schedule).
    let deck_key = Memo::new(move |_| session.with(|s| (s.filter, s.order.clone(), s.level, s.list.clone())));
    let deck = Memo::new(move |_| {
        let (filter, order, level, list) = deck_key.get();
        let mut cards: Vec<DailyEntry> = if filter == ReviewFilter::Due {
            let cutoff = clock::start_of_day_ms(state.today.get().next());
            let now = now_ms.get();
            state.entries.with(|list| state.srs.with(|s| srs::due_queue(list, s, now, cutoff).into_iter().cloned().collect()))
        } else {
            state.entries.with(|list| review::deck(list, filter, &order).into_iter().cloned().collect())
        };
        if level.is_some() {
            cards.retain(|c| state.level_of(c) == level);
        }
        if let Some(list) = &list {
            cards.retain(|c| sabi_core::lists::contains(c, list));
        }
        cards
    });
    let list_names = Memo::new(move |_| state.entries.with(|e| sabi_core::lists::counts(e)).into_iter().map(|(n, _)| n).collect::<Vec<_>>());
    // In Due mode the current card is always the head of the queue.
    let index = Memo::new(move |_| {
        let n = deck.with(Vec::len);
        if deck_key.with(|k| k.0) == ReviewFilter::Due { 0 } else { session.with(|s| s.index_in(n)) }
    });
    let counts = Memo::new(move |_| {
        deck.with(|d| {
            let refs: Vec<&DailyEntry> = d.iter().collect();
            session.with(|s| s.counts(&refs))
        })
    });
    let flipped = RwSignal::new(false);
    Effect::new(move |_| {
        index.track();
        flipped.set(false);
    });

    let mode = move || session.with(|s| s.mode);
    // The card being asked, and a count of answers so a card that comes
    // straight back (a missed Due word) is asked afresh.
    let current = Memo::new(move |_| {
        let i = index.get();
        deck.with(|d| d.get(i).cloned())
    });
    let current_id = Memo::new(move |_| current.with(|c| c.as_ref().map(|c| c.id.clone())));
    let asked = RwSignal::new(0u32);
    let typed = RwSignal::new(String::new());
    let hints = RwSignal::new(0u8);
    let result = RwSignal::new(None::<bool>);
    let picked = RwSignal::new(None::<usize>);
    let choice = Memo::new(move |_| {
        current_id.track();
        asked.track();
        if !mode().picks_meaning() {
            return None;
        }
        let card = current.get_untracked()?;
        state.entries.with_untracked(|pool| quiz::meaning_choices(&card, pool, random_below))
    });
    // The sentence modes load the word list and example sentences first.
    let sentences = RwSignal::new(if dictionary::loaded().is_some() && dictionary::examples().is_some() {
        Sentences::Ready
    } else {
        Sentences::Idle
    });
    Effect::new(move |_| {
        if mode().uses_sentences() && sentences.with(|s| *s == Sentences::Idle) {
            sentences.set(Sentences::Loading);
            leptos::task::spawn_local(async move {
                let loaded = match dictionary::load().await {
                    Ok(_) => dictionary::load_examples().await.map(|_| ()),
                    Err(e) => Err(e),
                };
                sentences.set(match loaded {
                    Ok(()) => Sentences::Ready,
                    Err(e) => Sentences::Failed(e),
                });
            });
        }
    });
    let sentence_question = Memo::new(move |_| {
        current_id.track();
        asked.track();
        let m = mode();
        if !m.uses_sentences() || sentences.with(|s| *s != Sentences::Ready) {
            return None;
        }
        let card = current.get_untracked()?;
        let (dict, examples) = (dictionary::loaded()?, dictionary::examples()?);
        let word = sentence::dictionary_word(&card, &dict)?;
        let found = examples.for_word(word);
        if m == QuizMode::FillBlank {
            state.entries.with_untracked(|pool| sentence::fill_blank(&card, &found, pool, random_below)).map(SentenceQuestion::Fill)
        } else {
            sentence::build_sentence(&found, random_below).map(SentenceQuestion::Build)
        }
    });
    // Pieces picked so far in "Build the sentence", by index.
    let order = RwSignal::new(Vec::<usize>::new());
    // Whether the current card can be asked in the chosen mode; if not it
    // is shown as a flashcard.
    let quizzable = Memo::new(move |_| match mode() {
        QuizMode::Flashcards => false,
        QuizMode::TypeReading => current.with(|c| c.as_ref().is_some_and(|c| !quiz::reading_answers(c).is_empty())),
        QuizMode::Choice => choice.with(Option::is_some),
        QuizMode::Listen => speech::is_supported() && choice.with(Option::is_some),
        QuizMode::FillBlank | QuizMode::BuildSentence => sentence_question.with(Option::is_some),
    });
    // Reading aloud: Listen plays each card as it appears; with auto-play on,
    // the other modes do too (unless the sound gives the answer away), and
    // every mode reads the word or sentence once answered.
    Effect::new(move |_| {
        current_id.track();
        asked.track();
        let m = mode();
        sentence_question.track();
        let Some(card) = current.get_untracked() else { return };
        if m == QuizMode::Listen || (state.auto_play() && !m.hides_sound() && !m.uses_sentences()) {
            speech::say(&card.japanese);
        }
    });
    Effect::new(move |prev: Option<bool>| {
        let answered = result.with(Option::is_some);
        if answered && prev == Some(false) && state.settings.with_untracked(|s| s.auto_play) {
            let sentence = sentence_question.with_untracked(|q| match q {
                Some(SentenceQuestion::Fill(f)) => Some(format!("{}{}{}", f.before, f.hidden, f.after)),
                Some(SentenceQuestion::Build(b)) => Some(b.japanese.clone()),
                None => None,
            });
            let text = sentence.or_else(|| (mode() != QuizMode::Listen).then(|| current.with_untracked(|c| c.as_ref().map(|c| c.japanese.clone()))).flatten());
            if let Some(text) = text {
                speech::say(&text);
            }
        }
        answered
    });
    Effect::new(move |_| {
        current_id.track();
        asked.track();
        mode();
        typed.set(String::new());
        hints.set(0);
        result.set(None);
        picked.set(None);
        order.set(Vec::new());
    });

    let filter = move || session.with(|s| s.filter);
    let set_mode = move |m: QuizMode| session.update(|s| s.mode = m);
    let set_filter = move |f: ReviewFilter| session.update(|s| s.set_filter(f));
    let go_to = move |i: usize| {
        let n = deck.with_untracked(Vec::len);
        session.update(|s| s.go_to(i, n));
    };
    let mark = move |m: Mark| {
        let i = index.get_untracked();
        let id = deck.with_untracked(|d| d.get(i).map(|e| e.id.clone()));
        if let Some(id) = id {
            let n = deck.with_untracked(Vec::len);
            state.mark_card(&id, m, n);
            if index.get_untracked() >= n {
                state.fire_confetti();
            }
        }
    };
    let rate = move |r: Rating| {
        let id = deck.with_untracked(|d| d.first().map(|e| e.id.clone()));
        if let Some(id) = id {
            state.rate_card(&id, r);
            now_ms.set(clock::now_ms());
            flipped.set(false);
            if deck.with_untracked(Vec::is_empty) {
                state.fire_confetti();
            }
        }
    };
    // 1 / 2 answer in either mode.
    let answer = move |known: bool| {
        if filter() == ReviewFilter::Due {
            // A right answer that needed a hint is a shorter step.
            rate(match (known, hints.get_untracked() > 0) {
                (false, _) => Rating::Fail,
                (true, true) => Rating::Hard,
                (true, false) => Rating::Pass,
            });
        } else {
            mark(if known { Mark::Known } else { Mark::NeedReview });
        }
    };

    let check = move || {
        if result.get_untracked().is_some() {
            return;
        }
        let text = typed.get_untracked();
        let right = current.with_untracked(|c| {
            let c = c.as_ref()?;
            if mode() == QuizMode::FillBlank {
                sentence_question.with_untracked(|q| match q {
                    Some(SentenceQuestion::Fill(f)) => f.check_typed(c, &text),
                    _ => None,
                })
            } else {
                quiz::check_reading(c, &text)
            }
        });
        if right.is_some() {
            result.set(right);
        }
    };
    let pick = move |i: usize| {
        if result.get_untracked().is_none() {
            picked.set(Some(i));
            let answer = match mode() {
                QuizMode::FillBlank => sentence_question.with_untracked(|q| match q {
                    Some(SentenceQuestion::Fill(f)) => Some(f.answer),
                    _ => None,
                }),
                _ => choice.with_untracked(|c| c.as_ref().map(|c| c.answer)),
            };
            result.set(answer.map(|a| a == i));
        }
    };
    let check_order = move || {
        if result.get_untracked().is_some() {
            return;
        }
        if let Some(SentenceQuestion::Build(b)) = sentence_question.get_untracked() {
            let o = order.get_untracked();
            if o.len() == b.pieces.len() {
                result.set(Some(b.is_right(&o)));
            }
        }
    };
    let next = move || {
        // Cleared first, so a second Enter can't answer the next card too.
        if let Some(right) = result.get_untracked() {
            result.set(None);
            answer(right);
            asked.update(|n| *n += 1);
        }
    };

    // Keyboard: Space flips, 1 = need review, 2 = remembered, arrows move.
    // In the quiz modes: 1–4 pick a meaning, Enter moves on.
    let handle = window_event_listener(ev::keydown, move |e| {
        if state.backup_open.get_untracked() || e.ctrl_key() || e.meta_key() || e.alt_key() || e.repeat() {
            return;
        }
        let key = e.key();
        if let Some(el) = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let tag = el.tag_name();
            if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT") {
                return;
            }
            // Space or Enter on a focused button already clicks it.
            if tag == "BUTTON" && (key == " " || key == "Enter") {
                return;
            }
        }
        let due = filter() == ReviewFilter::Due;
        if quizzable.get_untracked() {
            match key.as_str() {
                "Enter" | " " if result.get_untracked().is_some() => {
                    e.prevent_default();
                    next();
                }
                "ArrowLeft" if !due => go_to(index.get_untracked().saturating_sub(1)),
                "ArrowRight" if !due => go_to(index.get_untracked() + 1),
                k if matches!(mode(), QuizMode::Choice | QuizMode::Listen)
                    || (mode() == QuizMode::FillBlank && !state.fill_blank_typed()) =>
                {
                    if let Some(n) = k.parse::<usize>().ok().filter(|n| (1..=CHOICES).contains(n)) {
                        pick(n - 1);
                    }
                }
                _ => {}
            }
            return;
        }
        match key.as_str() {
            " " => {
                e.prevent_default();
                flipped.update(|f| *f = !*f);
            }
            "1" => answer(false),
            "2" => answer(true),
            "ArrowLeft" if !due => go_to(index.get_untracked().saturating_sub(1)),
            "ArrowRight" if !due => go_to(index.get_untracked() + 1),
            _ => {}
        }
    });
    on_cleanup(move || handle.remove());
    // Leaving the page stops anything still being read.
    on_cleanup(speech::stop);
    let shuffle = move |_| {
        deck.with_untracked(|d| {
            let refs: Vec<&DailyEntry> = d.iter().collect();
            session.update(|s| s.shuffle(&refs, random_below));
        });
    };
    let restart = move |_| {
        if window().confirm_with_message("Start today's review over? Your marks for today will be cleared.").unwrap_or(false) {
            session.update(|s| s.restart());
        }
    };

    let header = view! {
        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
            <div>
                <h1 class="text-2xl font-bold font-jp-serif text-zinc-900 dark:text-white flex items-center gap-2">
                    <Icon name=IconName::Layers class="w-6 h-6 text-sakura-500" />
                    "Review"
                </h1>
                <p class="text-xs text-zinc-500 dark:text-dim-400 mt-0.5">
                    {move || {
                        if filter() == ReviewFilter::Due {
                            "Spaced repetition: words you remember come back less and less often."
                        } else {
                            "Flip each card, then say whether you remembered it."
                        }
                    }}
                </p>
            </div>
            <div class="flex items-center gap-2">
                <div
                    class="flex items-center bg-zinc-100 dark:bg-dim-800 p-1 rounded-xl border border-zinc-200 dark:border-dim-700 text-xs"
                    role="group"
                    aria-label="Which words to review"
                >
                    <button
                        type="button"
                        class=move || filter_btn(filter() == ReviewFilter::All)
                        aria-pressed=move || (filter() == ReviewFilter::All).to_string()
                        on:click=move |_| set_filter(ReviewFilter::All)
                    >
                        "All (" {move || state.stats.with(|s| s.total_entries)} ")"
                    </button>
                    <button
                        type="button"
                        class=move || filter_btn(filter() == ReviewFilter::Favorites)
                        aria-pressed=move || (filter() == ReviewFilter::Favorites).to_string()
                        on:click=move |_| set_filter(ReviewFilter::Favorites)
                    >
                        <Icon name=IconName::Star class="w-3 h-3 fill-current text-amber-400" />
                        "Favorites (" {move || state.stats.with(|s| s.favorites)} ")"
                    </button>
                    <button
                        type="button"
                        class=move || filter_btn(filter() == ReviewFilter::Due)
                        aria-pressed=move || (filter() == ReviewFilter::Due).to_string()
                        title="Spaced repetition: words due today"
                        on:click=move |_| {
                            now_ms.set(clock::now_ms());
                            set_filter(ReviewFilter::Due);
                        }
                    >
                        <Icon name=IconName::RotateCw class="w-3 h-3" />
                        "Due (" {move || state.due_count.get()} ")"
                    </button>
                </div>
                <Show when=move || filter() != ReviewFilter::Due>
                    <button type="button" class=TOOL_BTN title="Shuffle the deck" aria-label="Shuffle the deck" on:click=shuffle>
                        <Icon name=IconName::Shuffle />
                    </button>
                    <button
                        type="button"
                        class=TOOL_BTN
                        title="Start today's review over"
                        aria-label="Start today's review over"
                        on:click=restart
                    >
                        <Icon name=IconName::RotateCcw />
                    </button>
                </Show>
            </div>
        </div>
    };

    let mode_picker = view! {
        <div class="flex flex-wrap items-center gap-2 text-xs">
            <span class="hidden sm:inline text-zinc-500 dark:text-dim-400 font-semibold">"Ask by"</span>
            <div
                class="flex items-center bg-zinc-100 dark:bg-dim-800 p-1 rounded-xl border border-zinc-200 dark:border-dim-700"
                role="group"
                aria-label="How to ask each card"
            >
                {QuizMode::ALL
                    .iter()
                    .map(|&m| {
                        view! {
                            <button
                                type="button"
                                class=move || filter_btn(mode() == m)
                                aria-pressed=move || (mode() == m).to_string()
                                title=m.label()
                                on:click=move |_| set_mode(m)
                            >
                                {short_label(m)}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <Show when=move || mode() == QuizMode::FillBlank>
                <div
                    class="flex items-center bg-zinc-100 dark:bg-dim-800 p-1 rounded-xl border border-zinc-200 dark:border-dim-700"
                    role="group"
                    aria-label="How to answer Fill blank"
                >
                    {[(false, "Pick", "Pick the word from four"), (true, "Type", "Type the word, in kana or romaji")]
                        .into_iter()
                        .map(|(on, name, hint)| {
                            view! {
                                <button
                                    type="button"
                                    class=move || filter_btn(state.fill_blank_typed() == on)
                                    aria-pressed=move || (state.fill_blank_typed() == on).to_string()
                                    title=hint
                                    on:click=move |_| state.set_fill_blank_typed(on)
                                >
                                    {name}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </Show>
            <div class="ml-auto flex flex-wrap items-center gap-3">
            <Show when=move || list_names.with(|n| !n.is_empty()) || session.with(|s| s.list.is_some())>
                <label class="flex items-center gap-1.5">
                    <span class="text-zinc-500 dark:text-dim-400 font-semibold">"List"</span>
                    <select
                        class="max-w-[10rem] rounded-lg border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 px-2 py-1 text-xs"
                        aria-label="Only words in this list"
                        on:change=move |ev| {
                            let name = event_target_value(&ev);
                            session.update(|s| s.set_list((!name.is_empty()).then_some(name)));
                        }
                    >
                        <option value="" selected=move || session.with(|s| s.list.is_none())>
                            "All words"
                        </option>
                        <For each=move || list_names.get() key=|n| n.clone() let:name>
                            {
                                let value = name.clone();
                                let n = StoredValue::new(name.clone());
                                view! {
                                    <option value=value selected=move || n.with_value(|n| session.with(|s| s.list.as_ref() == Some(n)))>
                                        {name}
                                    </option>
                                }
                            }
                        </For>
                    </select>
                </label>
            </Show>
            <Show when=move || state.jlpt.with(Option::is_some)>
                <label class="flex items-center gap-1.5">
                    <span class="text-zinc-500 dark:text-dim-400 font-semibold">"JLPT"</span>
                    <select
                        class="rounded-lg border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 px-2 py-1 text-xs"
                        aria-label="Only words at this JLPT level"
                        on:change=move |ev| {
                            let level = event_target_value(&ev).parse::<u8>().ok();
                            session.update(|s| s.set_level(level));
                        }
                    >
                        <option value="" selected=move || session.with(|s| s.level.is_none())>
                            "All levels"
                        </option>
                        {jlpt::LEVELS
                            .iter()
                            .map(|&l| {
                                view! {
                                    <option value=l.to_string() selected=move || session.with(|s| s.level == Some(l))>
                                        {jlpt::label(l)}
                                    </option>
                                }
                            })
                            .collect_view()}
                    </select>
                </label>
            </Show>
            </div>
        </div>
    };

    // Why a card is shown as a flashcard in a quiz mode.
    let fallback_note = move || match mode() {
        QuizMode::TypeReading => Some("No reading saved: flip it instead"),
        QuizMode::Choice => Some("Needs 2+ words with meanings: flip it instead"),
        QuizMode::Listen if !speech::is_supported() => Some("This browser can't read aloud: flip it instead"),
        QuizMode::Listen => Some("Needs 2+ words with meanings: flip it instead"),
        QuizMode::FillBlank | QuizMode::BuildSentence => Some(match sentences.get() {
            Sentences::Idle | Sentences::Loading => "Loading example sentences…",
            Sentences::Failed(_) => "Couldn't load example sentences: flip it instead",
            Sentences::Ready if mode() == QuizMode::FillBlank => "No example sentence with this word (or no other word to pick): flip it instead",
            Sentences::Ready => "No short example sentence for this word: flip it instead",
        }),
        QuizMode::Flashcards => None,
    };
    let quiz_card = move |card: DailyEntry, info: Option<String>| {
        view! {
            <QuizCard
                card
                mode=mode()
                choice=choice.get_untracked()
                fill=sentence_question.with_untracked(|q| match q {
                    Some(SentenceQuestion::Fill(f)) => Some(f.clone()),
                    _ => None,
                })
                sentence=sentence_question.with_untracked(|q| match q {
                    Some(SentenceQuestion::Build(b)) => Some(b.clone()),
                    _ => None,
                })
                order
                on_check_order=Callback::new(move |_| check_order())
                fill_typed=state.fill_blank_typed()
                typed
                hints
                result
                picked
                info=info.unwrap_or_default()
                on_check=Callback::new(move |_| check())
                on_reveal=Callback::new(move |_| {
                    if result.get_untracked().is_none() {
                        result.set(Some(false));
                    }
                })
                on_pick=Callback::new(pick)
                on_next=Callback::new(move |_| next())
            />
        }
    };

    let progress = move || {
        let n = deck.with(Vec::len);
        let (known, need) = counts.get();
        let done = known + need;
        let pct = (done * 100).checked_div(n).unwrap_or(0);
        let pos = (index.get() + 1).min(n);
        view! {
            <div class="space-y-1.5">
                <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 text-xs font-semibold text-zinc-500 dark:text-dim-400">
                    <div class="flex items-center gap-3">
                        <span>"Card " {pos} " of " {n}</span>
                        <span class="text-matcha-600 dark:text-matcha-400">"✓ " {known} " remembered"</span>
                        <span class="text-rose-600 dark:text-rose-400">"✗ " {need} " to review"</span>
                    </div>
                    <span>{pct} "% reviewed"</span>
                </div>
                <div class="w-full h-2 rounded-full bg-zinc-100 dark:bg-dim-800 overflow-hidden">
                    <div
                        class="h-full bg-gradient-to-r from-sakura-500 to-sakura-400 transition-all duration-300"
                        style:width=format!("{pct}%")
                    ></div>
                </div>
                <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                    "Progress saves automatically and starts over at midnight."
                </p>
            </div>
        }
    };

    let due_progress = move || {
        let left = deck.with(Vec::len);
        let since = clock::start_of_day_ms(state.today.get());
        let done = state.srs.with(|s| srs::reviewed_since(s, since));
        let pct = (done * 100).checked_div(done + left).unwrap_or(100);
        view! {
            <div class="space-y-1.5">
                <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 text-xs font-semibold text-zinc-500 dark:text-dim-400">
                    <span>{left} " due · " {done} " reviewed today"</span>
                    <span>{pct} "% done"</span>
                </div>
                <div class="w-full h-2 rounded-full bg-zinc-100 dark:bg-dim-800 overflow-hidden">
                    <div
                        class="h-full bg-gradient-to-r from-indigoPaper-500 to-indigoPaper-400 transition-all duration-300"
                        style:width=format!("{pct}%")
                    ></div>
                </div>
                <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                    "A word you miss comes back in 10 minutes. One you remember waits 1 day, then 6, then longer."
                </p>
            </div>
        }
    };

    let main = move || {
        let n = deck.with(Vec::len);
        if let Some(list) = session.with(|s| s.list.clone()).filter(|_| n == 0 && state.entries.with(|l| !l.is_empty())) {
            let message = match filter() {
                ReviewFilter::All => format!("The list {list} has no words at this level."),
                ReviewFilter::Favorites => format!("None of your favorites are in the list {list}."),
                ReviewFilter::Due => format!("None of the words due today are in the list {list}."),
            };
            return view! {
                <EmptyState kanji="組" title=format!("Nothing to review in {list}") message=message>
                    <button
                        type="button"
                        class="px-4 py-2 rounded-full bg-sakura-500 hover:bg-sakura-600 text-white text-sm font-semibold"
                        on:click=move |_| session.update(|s| s.set_list(None))
                    >
                        "Review all words"
                    </button>
                </EmptyState>
            }
            .into_any();
        }
        if let Some(level) = session.with(|s| s.level).filter(|_| n == 0 && state.entries.with(|l| !l.is_empty())) {
            let name = jlpt::label(level);
            let what = match filter() {
                ReviewFilter::All => "your words",
                ReviewFilter::Favorites => "your favorites",
                ReviewFilter::Due => "the words due today",
            };
            return view! {
                <EmptyState kanji="級" title=format!("No {name} words here") message=format!("None of {what} are on the JLPT {name} list.")>
                    <button
                        type="button"
                        class="px-4 py-2 rounded-full bg-sakura-500 hover:bg-sakura-600 text-white text-sm font-semibold"
                        on:click=move |_| session.update(|s| s.set_level(None))
                    >
                        "Show all levels"
                    </button>
                </EmptyState>
            }
            .into_any();
        }
        if n == 0 && filter() == ReviewFilter::Due && state.entries.with(|l| !l.is_empty()) {
            let next = state.entries.with(|list| state.srs.with(|s| srs::next_due(list, s)));
            let next_day = next.map(|ms| clock::date_of(ms).format_ja()).unwrap_or_default();
            return view! {
                <div class="space-y-6">
                    {due_progress}
                    <section class="rounded-3xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-8 text-center space-y-3">
                        <p class="font-jp-serif text-5xl font-bold text-zinc-900 dark:text-white">"完了"</p>
                        <h2 class="text-xl font-semibold text-zinc-900 dark:text-white">"All caught up"</h2>
                        <p class="text-sm text-zinc-600 dark:text-dim-300">
                            "Nothing else is due today. Next review: " <span class="font-jp">{next_day}</span> "."
                        </p>
                    </section>
                </div>
            }
            .into_any();
        }
        if n == 0 {
            if filter() == ReviewFilter::Favorites {
                return view! {
                    <EmptyState kanji="☆" title="No favorites yet" message="Star some words to review just those, or review everything.">
                        <button
                            type="button"
                            class="px-4 py-2 rounded-full bg-sakura-500 hover:bg-sakura-600 text-white text-sm font-semibold"
                            on:click=move |_| set_filter(ReviewFilter::All)
                        >
                            "Review all words"
                        </button>
                    </EmptyState>
                }
                .into_any();
            }
            return view! {
                <EmptyState kanji="復習" title="No cards to review" message="Log some words first, then review them here as flashcards.">
                    <A
                        href=app_href("/")
                        attr:class="inline-flex px-4 py-2 rounded-full bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-sm font-semibold"
                    >
                        "Go to Today"
                    </A>
                </EmptyState>
            }
            .into_any();
        }

        let i = index.get();
        if filter() == ReviewFilter::Due {
            let card = deck.with_untracked(|d| d[0].clone());
            let schedule = state.srs.with(|s| s.get(&card.id).cloned());
            let info = match schedule {
                None => "New word".to_owned(),
                Some(c) if c.interval == 0 => "Learning again".to_owned(),
                Some(c) if c.interval == 1 => "Last gap: 1 day".to_owned(),
                Some(c) => format!("Last gap: {} days", c.interval),
            };
            if quizzable.get() {
                return view! {
                    <div class="space-y-6">
                        {due_progress} {quiz_card(card, Some(info))} {quiz_hint(mode())}
                    </div>
                }
                .into_any();
            }
            let info = match fallback_note() {
                Some(note) => format!("{info} · {note}"),
                None => info,
            };
            return view! {
                <div class="space-y-6">
                    {due_progress}
                    <Flashcard card flipped current_mark=None info />
                    <div class="flex items-center gap-2 w-full sm:justify-end">
                        <MarkButton mark=Mark::NeedReview current=None on_click=Callback::new(move |_| rate(Rating::Fail)) />
                        <MarkButton mark=Mark::Known current=None on_click=Callback::new(move |_| rate(Rating::Pass)) />
                    </div>
                    {shortcut_hint(true)}
                </div>
            }
            .into_any();
        }
        if i >= n {
            let (known, need) = counts.get_untracked();
            return view! {
                <div class="space-y-6">
                    {progress}
                    <section class="rounded-3xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-8 text-center space-y-4">
                        <p class="font-jp-serif text-5xl font-bold text-zinc-900 dark:text-white">"完了"</p>
                        <h2 class="text-xl font-semibold text-zinc-900 dark:text-white">"Review complete"</h2>
                        <p class="text-sm text-zinc-600 dark:text-dim-300">
                            "You remembered " <b>{known}</b> " of " {n} {if n == 1 { " card" } else { " cards" }}
                            {(need > 0).then(|| format!(", and marked {need} to review again"))} "."
                        </p>
                        <div class="flex flex-col sm:flex-row items-center justify-center gap-2 pt-2">
                            <button type="button" class=NAV_BTN on:click=move |_| go_to(n - 1)>
                                <Icon name=IconName::ChevronLeft />
                                "Back to the last card"
                            </button>
                            <button
                                type="button"
                                class="px-4 py-2.5 rounded-xl bg-sakura-500 hover:bg-sakura-600 text-white text-xs font-bold flex items-center gap-1.5"
                                on:click=move |_| session.update(|s| s.restart())
                            >
                                <Icon name=IconName::RotateCw />
                                "Review again"
                            </button>
                        </div>
                    </section>
                </div>
            }
            .into_any();
        }

        let card = deck.with_untracked(|d| d[i].clone());
        let current_mark = session.with(|s| s.mark_of(&card.id));
        let at_start = i == 0;
        if quizzable.get() {
            return view! {
                <div class="space-y-6">
                    {progress}
                    {quiz_card(card, None)}
                    <div class="flex items-center gap-2 justify-between sm:justify-start">
                        <button type="button" class=NAV_BTN disabled={at_start} on:click=move |_| go_to(i.saturating_sub(1))>
                            <Icon name=IconName::ChevronLeft />
                            "Previous"
                        </button>
                        <button type="button" class=NAV_BTN on:click=move |_| go_to(i + 1)>
                            "Skip"
                            <Icon name=IconName::ChevronRight />
                        </button>
                    </div>
                    {quiz_hint(mode())}
                </div>
            }
            .into_any();
        }
        view! {
            <div class="space-y-6">
                {progress}
                <Flashcard card=card.clone() flipped current_mark info=fallback_note().unwrap_or_default() />
                <div class="flex flex-col sm:flex-row items-center justify-between gap-3">
                    <div class="flex items-center gap-2 w-full sm:w-auto justify-between sm:justify-start">
                        <button type="button" class=NAV_BTN disabled={at_start} on:click=move |_| go_to(i.saturating_sub(1))>
                            <Icon name=IconName::ChevronLeft />
                            "Previous"
                        </button>
                        <button type="button" class=NAV_BTN on:click=move |_| go_to(i + 1)>
                            "Skip"
                            <Icon name=IconName::ChevronRight />
                        </button>
                    </div>
                    <div class="flex items-center gap-2 w-full sm:w-auto">
                        <MarkButton
                            mark=Mark::NeedReview
                            current=current_mark
                            count=Signal::derive(move || counts.get().1)
                            on_click=Callback::new(move |_| mark(Mark::NeedReview))
                        />
                        <MarkButton
                            mark=Mark::Known
                            current=current_mark
                            count=Signal::derive(move || counts.get().0)
                            on_click=Callback::new(move |_| mark(Mark::Known))
                        />
                    </div>
                </div>
                {shortcut_hint(false)}
            </div>
        }
        .into_any()
    };

    view! {
        <div class="max-w-2xl mx-auto space-y-6">
            {header}
            {mode_picker}
            <AudioSettings />
            <div class="flex justify-end">
                <FuriganaToggle />
            </div>
            {main}
            <FormCardsPanel />
            <WeeklySummary />
            <Show when=move || state.entries.with(|l| !l.is_empty())>
                <ReviewStatsPanel />
            </Show>
            <Heatmap title="Cards reviewed" unit="reviews" counts=state.review_days() palette=Palette::Matcha />
        </div>
    }
}

#[component]
fn MarkButton(
    mark: Mark,
    current: Option<Mark>,
    /// Shown in brackets after the label.
    #[prop(optional, into)]
    count: Option<Signal<usize>>,
    on_click: Callback<()>,
) -> impl IntoView {
    let active = current == Some(mark);
    let (class, icon, label) = match (mark, active) {
        (Mark::NeedReview, true) => ("bg-rose-500 text-white border-rose-600 ring-2 ring-rose-300", IconName::CircleX, "Need review"),
        (Mark::NeedReview, false) => (
            "bg-rose-50 dark:bg-rose-950/40 border-rose-200 dark:border-rose-900/60 text-rose-700 dark:text-rose-300 hover:bg-rose-100",
            IconName::CircleX,
            "Need review",
        ),
        (Mark::Known, true) => ("bg-matcha-500 text-white border-matcha-600 ring-2 ring-matcha-300", IconName::CircleCheck, "I remembered"),
        (Mark::Known, false) => (
            "bg-matcha-50 dark:bg-matcha-900/40 border-matcha-200 dark:border-matcha-900/60 text-matcha-700 dark:text-matcha-300 hover:bg-matcha-100",
            IconName::CircleCheck,
            "I remembered",
        ),
    };
    view! {
        <button
            type="button"
            class=format!("flex-1 sm:flex-none px-4 py-2.5 rounded-xl border text-xs font-bold flex items-center justify-center gap-1.5 transition-all {class}")
            aria-pressed=active.to_string()
            on:click=move |_| on_click.run(())
        >
            <Icon name=icon />
            {label}
            {count.map(|c| view! { " (" {c} ")" })}
        </button>
    }
}

#[component]
fn Flashcard(
    card: DailyEntry,
    flipped: RwSignal<bool>,
    current_mark: Option<Mark>,
    /// Extra note in the header, e.g. the card's SM-2 state.
    #[prop(optional, into)]
    info: Option<String>,
) -> impl IntoView {
    let state = use_app_state();
    let level = Signal::derive({
        let card = card.clone();
        move || state.level_of(&card)
    });
    let speaking = RwSignal::new(false);
    let japanese = StoredValue::new(card.japanese.clone());
    let speak = move |_| {
        if speaking.get_untracked() {
            return;
        }
        speaking.set(true);
        japanese.with_value(|jp| speech::speak(jp, move || speaking.set(false)));
    };
    let no_speech = !speech::is_supported();

    let badge = current_mark.map(|m| match m {
        Mark::Known => view! {
            <span class="px-2 py-0.5 rounded-full bg-matcha-100 dark:bg-matcha-900/60 text-matcha-700 dark:text-matcha-300 font-bold text-[10px]">
                "Remembered ✓"
            </span>
        },
        Mark::NeedReview => view! {
            <span class="px-2 py-0.5 rounded-full bg-rose-100 dark:bg-rose-950/60 text-rose-700 dark:text-rose-300 font-bold text-[10px]">
                "Needs review ✗"
            </span>
        },
    });

    let front = {
        let card = card.clone();
        move || {
            view! {
                <span class="block font-jp text-4xl sm:text-5xl font-bold text-zinc-900 dark:text-white tracking-wide break-words">
                    <Ruby text=card.japanese.clone() reading=card.reading.clone() />
                </span>
                {reading_beside(&card.japanese, &card.reading)
                    .map(|r| view! { <span class="block mt-3 font-jp text-base font-medium text-sakura-600 dark:text-sakura-400">{r}</span> })}
            }
        }
    };
    let back = {
        let card = card.clone();
        move || {
            view! {
                <span class="block text-xs uppercase font-bold tracking-wider text-zinc-400">"Meaning"</span>
                <span class="block mt-1 text-2xl sm:text-3xl font-bold text-zinc-900 dark:text-white">{card.translation.clone()}</span>
                {card
                    .notes
                    .clone()
                    .map(|n| {
                        view! {
                            <span class="block mt-4 p-3 rounded-xl bg-amber-50/70 dark:bg-amber-950/30 border border-amber-200/50 dark:border-amber-900/40 text-xs text-amber-900 dark:text-amber-200 max-w-md mx-auto whitespace-pre-line">
                                {n}
                            </span>
                        }
                    })}
                {card
                    .example_sentence
                    .clone()
                    .map(|ex| {
                        view! {
                            <span class="block mt-3 p-3 rounded-xl bg-zinc-50 dark:bg-dim-800/60 border border-zinc-100 dark:border-dim-800 text-xs max-w-md mx-auto">
                                <span class="block font-jp font-semibold text-zinc-800 dark:text-dim-200">
                                    <RubySentence text=ex.japanese reading=ex.reading.unwrap_or_default() entry=Some(card.clone()) />
                                </span>
                                {(!ex.translation.is_empty())
                                    .then(|| view! { <span class="block mt-1 text-zinc-500 italic">{ex.translation}</span> })}
                            </span>
                        }
                    })}
            }
        }
    };

    view! {
        <section class="rounded-3xl border-2 border-zinc-200/90 dark:border-dim-800 bg-white dark:bg-dim-900 p-5 sm:p-8 flex flex-col gap-4 min-h-[320px] sm:min-h-[360px]">
            <div class="flex items-center justify-between gap-2 text-xs text-zinc-400">
                <div class="flex items-center gap-2">
                    <span class="font-semibold uppercase tracking-wider">{move || if flipped.get() { "Back" } else { "Front" }}</span>
                    {badge}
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
            <button
                type="button"
                class="flex-1 w-full rounded-2xl text-center py-6 cursor-pointer select-none hover:bg-zinc-50/60 dark:hover:bg-dim-800/30 focus:outline-none focus-visible:ring-2 focus-visible:ring-sakura-300"
                aria-label=move || if flipped.get() { "Show the front" } else { "Show the meaning" }
                on:click=move |_| flipped.update(|f| *f = !*f)
            >
                {move || if flipped.get() { back().into_any() } else { front().into_any() }}
            </button>
            <div class="flex items-center justify-between gap-2 pt-3 border-t border-zinc-100 dark:border-dim-800 text-xs">
                <ul class="flex flex-wrap gap-1">
                    {sabi_core::lists::plain_tags(&card.tags)
                        .map(|t| {
                            view! {
                                <li class="text-[10px] px-2 py-0.5 rounded bg-zinc-100 dark:bg-dim-800 text-zinc-600 dark:text-dim-400">
                                    "#"{t.clone()}
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
                <div class="flex items-center gap-1 shrink-0">
                    <button
                        type="button"
                        class="p-2 rounded-xl bg-sakura-50 dark:bg-sakura-950/60 text-sakura-600 dark:text-sakura-400 hover:scale-105 transition-transform disabled:opacity-40"
                        title="Listen to pronunciation"
                        aria-label="Listen to pronunciation"
                        disabled={no_speech}
                        on:click=speak
                    >
                        <span class=move || if speaking.get() { "block animate-pulse" } else { "block" }>
                            <Icon name=IconName::Volume />
                        </span>
                    </button>
                    <button
                        type="button"
                        class="flex items-center gap-1 px-2 py-1.5 rounded-lg font-semibold text-sakura-600 dark:text-sakura-400 hover:bg-sakura-50 dark:hover:bg-dim-800"
                        on:click=move |_| flipped.update(|f| *f = !*f)
                    >
                        <Icon name=IconName::RotateCw class="w-3.5 h-3.5" />
                        "Flip"
                    </button>
                </div>
            </div>
        </section>
    }
}

/// Keyboard shortcuts in the quiz modes, larger screens only.
fn quiz_hint(mode: QuizMode) -> impl IntoView {
    view! {
        <p class="hidden sm:block text-center text-[11px] text-zinc-400 dark:text-dim-500">
            "Keys: "
            {matches!(mode, QuizMode::Choice | QuizMode::FillBlank | QuizMode::Listen)
                .then(|| view! { <kbd class="font-sans font-semibold">"1–4"</kbd> " pick · " })}
            {(mode == QuizMode::TypeReading).then(|| view! { <kbd class="font-sans font-semibold">"Enter"</kbd> " check · " })}
            <kbd class="font-sans font-semibold">"Enter"</kbd>
            " next"
        </p>
    }
}

/// Keyboard shortcuts, shown on larger screens only.
fn shortcut_hint(due: bool) -> impl IntoView {
    view! {
        <p class="hidden sm:block text-center text-[11px] text-zinc-400 dark:text-dim-500">
            "Keys: " <kbd class="font-sans font-semibold">"Space"</kbd> " flip · " <kbd class="font-sans font-semibold">"1"</kbd>
            " need review · " <kbd class="font-sans font-semibold">"2"</kbd> " remembered"
            {(!due).then(|| view! { " · " <kbd class="font-sans font-semibold">"← →"</kbd> " move" })}
        </p>
    }
}
