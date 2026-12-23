//! The Study page's overview (Phase 30): what needs work in each part, with
//! a way into it.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use sabi_core::settings::StudyTab;
use sabi_core::{building, conjugate, giving, grammar_quiz, jlpt, kanji, keigo, listening, numbers, particles, verb_pairs};

use crate::components::icon::{Icon, IconName};
use crate::components::mistakes::MistakesNotebook;
use crate::components::study_goal::StudyGoalCard;
use crate::services::base::app_href;
use crate::services::{clock, dictionary};
use crate::state::use_app_state;

const CARD: &str = "block w-full h-full text-left rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 p-4 hover:border-sakura-300 dark:hover:border-sakura-800 transition-colors";

const HEADING: &str = "text-sm font-bold text-zinc-700 dark:text-dim-200";

#[derive(Clone, Copy, PartialEq)]
enum Load {
    Loading,
    Ready,
    Failed,
}

/// What a card says: the headline, whether it calls for work, and a detail
/// line.
#[derive(Clone, PartialEq)]
struct Summary {
    headline: String,
    todo: bool,
    detail: String,
}

impl Summary {
    fn new(headline: impl Into<String>, todo: bool, detail: impl Into<String>) -> Self {
        Self { headline: headline.into(), todo, detail: detail.into() }
    }

    /// Adds the word form cards due today (Phase 44) to the word reviews.
    fn with_forms(mut self, forms: usize) -> Self {
        if forms == 0 {
            return self;
        }
        let what = if forms == 1 { "1 word form".to_owned() } else { format!("{forms} word forms") };
        if self.todo {
            self.detail = format!("{} Plus {what}.", self.detail);
        } else {
            self.headline = format!("{what} due");
            self.detail = "Forms you missed in a quiz.".to_owned();
            self.todo = true;
        }
        self
    }
}

#[component]
pub fn StudyOverview() -> impl IntoView {
    let state = use_app_state();
    let load = RwSignal::new(if dictionary::loaded().is_some() { Load::Ready } else { Load::Loading });
    if load.get_untracked() == Load::Loading {
        spawn_local(async move {
            load.set(if dictionary::load().await.is_ok() { Load::Ready } else { Load::Failed });
        });
    }
    // Cards that need the dictionary say so until it is here.
    let waiting = move || match load.get() {
        Load::Loading => Some(Summary::new("Loading…", false, "")),
        Load::Failed => Some(Summary::new("Not available", false, "The dictionary couldn't be loaded. Check your connection.")),
        Load::Ready => None,
    };

    let words = Memo::new(move |_| {
        let saved = state.entries.with(Vec::len);
        match state.due_count.get() {
            _ if saved == 0 => Summary::new("No words yet", false, "Words you save are scheduled for review here."),
            0 => Summary::new("Nothing due", false, format!("All {saved} of your words are waiting for a later day.")),
            n => Summary::new(format!("{n} due today"), true, format!("Out of {saved} saved.")),
        }
        .with_forms(state.form_due_count.get())
    });
    let kanji = Memo::new(move |_| {
        if let Some(s) = waiting() {
            return s;
        }
        let Some(list) = dictionary::kanji() else {
            return Summary::new("Not available", false, "The kanji list couldn't be loaded.");
        };
        let yours = state.entries.with(|e| kanji::your_kanji(e, &list));
        if yours.is_empty() {
            return Summary::new("No kanji yet", false, "Words written with kanji bring theirs here.");
        }
        let cutoff = clock::start_of_day_ms(state.today.get().next());
        let p = state.kanji_srs.with(|s| kanji::progress(&yours, s, cutoff));
        let detail = format!("{} of {} learned.", p.learned, yours.len());
        if p.due == 0 { Summary::new("Nothing due", false, detail) } else { Summary::new(format!("{} due today", p.due), true, detail) }
    });
    let grammar = Memo::new(move |_| {
        let t = state.history.with(|h| grammar_quiz::tally(&grammar_quiz::scores(h)));
        let detail = format!("{} going well, {} not tried yet.", t.good, t.untried);
        match t.weak {
            0 if t.good == 0 => Summary::new(format!("{} points", t.untried), false, "Read the notes, then take the quiz."),
            0 => Summary::new("Nothing to reread", false, detail),
            n => Summary::new(format!("{n} to reread"), true, detail),
        }
    });
    let forms = Memo::new(move |_| {
        if let Some(s) = waiting() {
            return s;
        }
        let n = dictionary::loaded().map_or(0, |d| state.entries.with(|e| conjugate::your_words(e, &d).len()));
        let words = if n == 1 { "1 word".to_owned() } else { format!("{n} words") };
        let scores = state.history.with(|h| conjugate::scores(h));
        let weak = scores.values().filter(|s| s.is_weak()).count();
        let detail = format!("{} going well, across {words}.", scores.len() - weak);
        match weak {
            _ if n == 0 => Summary::new("No verbs or adjectives yet", false, "Save one, such as 食べる, to see its forms."),
            0 if scores.is_empty() => Summary::new(words, false, "Practise the forms with the quiz."),
            0 => Summary::new("Nothing to practise", false, detail),
            1 => Summary::new("1 form to practise", true, detail),
            weak => Summary::new(format!("{weak} forms to practise"), true, detail),
        }
    });
    let heard = Memo::new(move |_| {
        let scores = state.history.with(|h| listening::scores(h));
        let (weak, good) = state.entries.with(|e| listening::tally(&scores, e));
        let detail = format!("{good} going well.");
        match weak {
            0 if good == 0 => Summary::new("Not tried yet", false, "Hear a word or a sentence, then say what it was."),
            0 => Summary::new("Nothing to hear again", false, detail),
            n => Summary::new(format!("{n} to hear again"), true, detail),
        }
    });
    let counts = Memo::new(move |_| {
        let scores = state.history.with(|h| numbers::scores(h)).sets;
        let weak = scores.values().filter(|s| s.is_weak()).count();
        let detail = format!("{} going well, {} not tried yet.", scores.len() - weak, numbers::set_ids().count() - scores.len());
        match weak {
            0 if scores.is_empty() => Summary::new("Not tried yet", false, "Prices, dates, times and how to count things."),
            0 => Summary::new("Nothing to practise", false, detail),
            n => Summary::new(format!("{n} to practise"), true, detail),
        }
    });
    let pairs = Memo::new(move |_| {
        let (weak, good, untried) = verb_pairs::tally(&state.history.with(|h| verb_pairs::scores(h)));
        let detail = format!("{good} going well, {untried} not tried yet.");
        match weak {
            0 if good == 0 => Summary::new("Not tried yet", false, "開く or 開ける? Which verb of a pair fits."),
            0 => Summary::new("Nothing to practise", false, detail),
            n => Summary::new(format!("{n} to practise"), true, detail),
        }
    });
    let particles = Memo::new(move |_| {
        let (weak, good, untried) = particles::tally(&state.history.with(|h| particles::scores(h)));
        let detail = format!("{good} going well, {untried} not tried yet.");
        match weak {
            0 if good == 0 => Summary::new("Not tried yet", false, "は, が, を, に, で: which particle fills the gap."),
            0 => Summary::new("Nothing to practise", false, detail),
            n => Summary::new(format!("{n} to practise"), true, detail),
        }
    });
    let sentences = Memo::new(move |_| {
        let (weak, good, untried) = building::tally(&state.history.with(|h| building::scores(h)));
        let detail = format!("{good} built right, {untried} not tried yet.");
        match weak {
            0 if good == 0 => Summary::new("Not tried yet", false, "Tap the pieces of a sentence into order."),
            0 => Summary::new("Nothing to practise", false, detail),
            n => Summary::new(format!("{n} to practise"), true, detail),
        }
    });
    let polite = Memo::new(move |_| {
        let (weak, good, untried) = keigo::tally(&state.history.with(|h| keigo::scores(h)));
        let detail = format!("{good} going well, {untried} not tried yet.");
        match weak {
            0 if good == 0 => Summary::new("Not tried yet", false, "召し上がる or いただく? Verbs for speaking politely."),
            0 => Summary::new("Nothing to practise", false, detail),
            n => Summary::new(format!("{n} to practise"), true, detail),
        }
    });
    let gifts = Memo::new(move |_| {
        let (weak, good, untried) = giving::tally(&state.history.with(|h| giving::scores(h)));
        let detail = format!("{good} going well, {untried} not tried yet.");
        match weak {
            0 if good == 0 => Summary::new("Not tried yet", false, "あげる, くれる or もらう: who gives, and who gets."),
            0 => Summary::new("Nothing to practise", false, detail),
            n => Summary::new(format!("{n} to practise"), true, detail),
        }
    });
    // (level, words, in journal) for each level; empty until they load.
    let levels = Memo::new(move |_| {
        state.jlpt.with(|j| {
            let Some(j) = j else { return Vec::new() };
            let have = state.entries.with(|list| j.in_journal(list));
            jlpt::LEVELS
                .iter()
                .map(|&l| {
                    let ids = j.at_level(l);
                    (l, ids.len(), ids.iter().filter(|i| have.contains(i)).count())
                })
                .collect::<Vec<_>>()
        })
    });

    let go = move |tab: StudyTab| {
        state.set_study_tab(tab);
        // The card may be far down the page.
        window().scroll_to_with_x_and_y(0.0, 0.0);
    };
    let card = move |tab: StudyTab, title: &'static str, summary: Memo<Summary>| {
        view! {
            // A last card on its own takes the whole row.
            <li class="sm:last:odd:col-span-2">
                <button type="button" class=CARD on:click=move |_| go(tab)>
                    <CardText title summary />
                </button>
            </li>
        }
    };

    view! {
        <div class="space-y-3">
            <StudyGoalCard />
            <MistakesNotebook />
            // The same groups as the tabs.
            <section class="pt-2 space-y-2">
                <h2 class=HEADING>"Words"</h2>
                <ul class="grid sm:grid-cols-2 gap-3">
                    <li>
                        <A href=app_href("/review") attr:class=CARD>
                            <CardText title="Word reviews" summary=words />
                        </A>
                    </li>
                    {card(StudyTab::Kanji, "Kanji", kanji)}
                    {card(StudyTab::Pairs, "Verb pairs", pairs)}
                    {card(StudyTab::Numbers, "Numbers", counts)}
                    <li class="sm:col-span-2">
                    <button type="button" class=CARD on:click=move |_| go(StudyTab::Words)>
                        <CardTitle title="JLPT words" />
                        <span class="mt-2 block space-y-2">
                            {move || {
                                levels
                                    .get()
                                    .into_iter()
                                    .map(|(l, total, got)| {
                                        view! {
                                            <span class="flex items-center gap-3 text-xs">
                                                <span class="w-6 font-bold text-zinc-700 dark:text-dim-200">{jlpt::label(l)}</span>
                                                <span class="flex-1 h-1.5 rounded-full bg-zinc-100 dark:bg-dim-800 overflow-hidden" aria-hidden="true">
                                                    <span
                                                        class="block h-full rounded-full bg-matcha-500"
                                                        style:width=format!("{:.1}%", got as f64 * 100.0 / total.max(1) as f64)
                                                    ></span>
                                                </span>
                                                <span class="w-24 text-right text-zinc-500 dark:text-dim-400">{format!("{got} of {total}")}</span>
                                            </span>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </span>
                        <Show when=move || levels.with(Vec::is_empty)>
                            <span class="block text-xs text-zinc-500 dark:text-dim-400">"The JLPT lists haven't loaded."</span>
                        </Show>
                    </button>
                    </li>
                </ul>
            </section>
            <section class="pt-2 space-y-2">
                <h2 class=HEADING>"Grammar"</h2>
                <ul class="grid sm:grid-cols-2 gap-3">
                    {card(StudyTab::Grammar, "Grammar notes", grammar)}
                    {card(StudyTab::Forms, "Word forms", forms)}
                    {card(StudyTab::Particles, "Particles", particles)}
                    {card(StudyTab::Giving, "Giving and receiving", gifts)}
                    {card(StudyTab::Keigo, "Keigo", polite)}
                    {card(StudyTab::Sentences, "Sentence building", sentences)}
                </ul>
            </section>
            <section class="pt-2 space-y-2">
                <h2 class=HEADING>"Listening"</h2>
                <ul class="grid sm:grid-cols-2 gap-3">
                    {card(StudyTab::Listening, "Words and sentences", heard)}
                </ul>
            </section>
        </div>
    }
}

#[component]
fn CardTitle(title: &'static str) -> impl IntoView {
    view! {
        <span class="flex items-center justify-between gap-2 text-xs font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500">
            {title}
            <Icon name=IconName::ChevronRight class="w-3.5 h-3.5" />
        </span>
    }
}

#[component]
fn CardText(title: &'static str, summary: Memo<Summary>) -> impl IntoView {
    let headline = move || {
        format!(
            "mt-1 block text-lg font-bold {}",
            if summary.with(|s| s.todo) { "text-sakura-600 dark:text-sakura-400" } else { "text-zinc-900 dark:text-white" },
        )
    };
    view! {
        <CardTitle title />
        <span class=headline>{move || summary.with(|s| s.headline.clone())}</span>
        <span class="block text-sm text-zinc-600 dark:text-dim-300">{move || summary.with(|s| s.detail.clone())}</span>
    }
}
