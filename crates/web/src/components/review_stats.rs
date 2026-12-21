//! "Your progress" on the Review page: accuracy, review streak, a two-week
//! chart, where the words are in the schedule, and the words missed most.

use leptos::prelude::*;
use sabi_core::history::{QuizStats, ReviewStats};

use leptos_router::components::A;

use crate::components::icon::{Icon, IconName};
use crate::services::base::app_href;
use crate::services::clock;
use crate::state::use_app_state;

const DAYS: usize = 14;
const TILE: &str = "rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 p-3 sm:p-4";
const LABEL: &str = "text-[11px] font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500";
const VALUE: &str = "mt-1 text-2xl font-bold text-zinc-900 dark:text-white";

fn pct(p: Option<u32>) -> String {
    p.map_or_else(|| "–".to_owned(), |p| format!("{p}%"))
}

fn plural(n: impl Into<u64>, one: &str, many: &str) -> String {
    let n = n.into();
    format!("{n} {}", if n == 1 { one } else { many })
}

/// A quiz's answers and what was missed most; nothing without answers.
/// `name` turns a missed id into what to show.
fn quiz_tile(title: &'static str, quiz: QuizStats, name: impl Fn(&str) -> String) -> Option<impl IntoView> {
    let missed: Vec<_> = quiz
        .missed
        .iter()
        .map(|m| {
            view! {
                <span>
                    <span class="font-jp text-base font-semibold text-zinc-900 dark:text-white">{name(&m.id)}</span>
                    <span class="ml-1 text-rose-600 dark:text-rose-400">{format!("{}/{}", m.wrong, m.total)}</span>
                </span>
            }
        })
        .collect();
    (quiz.answers > 0).then(|| {
        view! {
            <div class=TILE>
                <div class="flex items-baseline justify-between gap-3">
                    <p class=LABEL>{title}</p>
                    <p class="text-xs text-zinc-500 dark:text-dim-400">
                        <b class="text-base text-zinc-900 dark:text-white">{pct(quiz.accuracy)}</b>
                        " right · "
                        {plural(quiz.answers, "answer", "answers")}
                    </p>
                </div>
                {(!missed.is_empty())
                    .then(|| {
                        view! {
                            <p class="mt-2 text-xs text-zinc-500 dark:text-dim-400 flex flex-wrap items-baseline gap-x-3 gap-y-1">
                                "Missed most:" {missed}
                            </p>
                        }
                    })}
            </div>
        }
    })
}

#[component]
pub fn ReviewStatsPanel() -> impl IntoView {
    let state = use_app_state();
    let stats = Memo::new(move |_| {
        let today = state.today.get();
        state.history.with(|h| {
            state.review_log.with(|log| {
                state.entries.with(|list| {
                    state.srs.with(|s| ReviewStats::compute(h, log, list, s, today, DAYS, clock::date_of))
                })
            })
        })
    });
    let word = move |id: &str| state.find(id);

    let tiles = move || {
        let s = stats.get();
        view! {
            <div class="grid grid-cols-2 sm:grid-cols-4 gap-2 sm:gap-3">
                <div class=TILE>
                    <p class=LABEL>"Right, 7 days"</p>
                    <p class=VALUE>{pct(s.accuracy_7)}</p>
                </div>
                <div class=TILE>
                    <p class=LABEL>"Right, 30 days"</p>
                    <p class=VALUE>{pct(s.accuracy_30)}</p>
                </div>
                <div class=TILE>
                    <p class=LABEL>"Answers, 30 days"</p>
                    <p class=VALUE>{s.reviewed_30}</p>
                </div>
                <div class=TILE>
                    <p class=LABEL>"Review streak"</p>
                    <p class=VALUE>{plural(s.streak, "day", "days")}</p>
                    <p class="text-[11px] text-zinc-500 dark:text-dim-400">"Best: " {plural(s.best_streak, "day", "days")}</p>
                </div>
            </div>
        }
    };

    let chart = move || {
        let s = stats.get();
        let max = s.days.iter().map(|d| d.reviewed).max().unwrap_or(0).max(1);
        let summary = format!(
            "Answers per day over the last {DAYS} days: {}",
            s.days.iter().map(|d| format!("{}: {} of {} right", d.day.format_ja(), d.correct, d.reviewed)).collect::<Vec<_>>().join("; ")
        );
        view! {
            <div class=TILE>
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <p class=LABEL>"Last 2 weeks"</p>
                    <div class="flex items-center gap-3 text-[11px] text-zinc-500 dark:text-dim-400">
                        <span class="flex items-center gap-1">
                            <span class="w-2.5 h-2.5 rounded-sm bg-matcha-500"></span>
                            "right"
                        </span>
                        <span class="flex items-center gap-1">
                            <span class="w-2.5 h-2.5 rounded-sm bg-rose-400"></span>
                            "missed"
                        </span>
                    </div>
                </div>
                <div class="mt-3 flex items-end gap-1 h-24" role="img" aria-label=summary>
                    {s
                        .days
                        .iter()
                        .map(|d| {
                            let total = d.reviewed * 100 / max;
                            let right = d.correct * 100 / max;
                            let tip = format!("{}: {} of {} right", d.day.format_ja(), d.correct, d.reviewed);
                            view! {
                                <div class="flex-1 h-full flex flex-col justify-end" title=tip>
                                    <div
                                        class="w-full rounded-t-sm bg-rose-400 dark:bg-rose-500/80 flex flex-col justify-end overflow-hidden"
                                        style:height=format!("{total}%")
                                    >
                                        <div class="w-full bg-matcha-500" style:height=format!("{}%", (right * 100).checked_div(total).unwrap_or(0))></div>
                                    </div>
                                    {(d.reviewed == 0).then(|| view! { <div class="w-full h-0.5 rounded bg-zinc-200 dark:bg-dim-800"></div> })}
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="mt-1 flex gap-1 text-[10px] text-zinc-400 dark:text-dim-500" aria-hidden="true">
                    {s
                        .days
                        .iter()
                        .enumerate()
                        .map(|(i, d)| {
                            let show = i % 2 == 1 || i + 1 == s.days.len();
                            view! { <span class="flex-1 text-center">{show.then(|| d.day.day().to_string())}</span> }
                        })
                        .collect_view()}
                </div>
            </div>
        }
    };

    let memory = move || {
        let s = stats.get();
        let total = (s.new + s.learning + s.mature).max(1);
        let width = |n: usize| format!("{}%", n * 100 / total);
        view! {
            <div class=TILE>
                <p class=LABEL>"Spaced repetition"</p>
                <div class="mt-3 h-2.5 rounded-full bg-zinc-100 dark:bg-dim-800 overflow-hidden flex" aria-hidden="true">
                    <div class="h-full bg-matcha-500" style:width=width(s.mature)></div>
                    <div class="h-full bg-indigoPaper-400" style:width=width(s.learning)></div>
                </div>
                <ul class="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-xs text-zinc-600 dark:text-dim-300">
                    <li class="flex items-center gap-1">
                        <span class="w-2.5 h-2.5 rounded-sm bg-matcha-500"></span>
                        <b>{s.mature}</b>
                        " learned"
                    </li>
                    <li class="flex items-center gap-1">
                        <span class="w-2.5 h-2.5 rounded-sm bg-indigoPaper-400"></span>
                        <b>{s.learning}</b>
                        " learning"
                    </li>
                    <li class="flex items-center gap-1">
                        <span class="w-2.5 h-2.5 rounded-sm bg-zinc-200 dark:bg-dim-700"></span>
                        <b>{s.new}</b>
                        " not started"
                    </li>
                </ul>
                <p class="mt-1 text-[11px] text-zinc-400 dark:text-dim-500">
                    "From the Due list. A word counts as learned once it waits 3 weeks or more between reviews."
                </p>
            </div>
        }
    };

    // Quiz answers, kept apart from the word figures (Phases 24, 30, 32, 33, 35, 38 and 40).
    let kanji = move || quiz_tile("Kanji quiz (30 days)", stats.with(|s| s.kanji.clone()), str::to_owned);
    let grammar = move || {
        quiz_tile("Grammar quiz (30 days)", stats.with(|s| s.grammar.clone()), |id| {
            sabi_core::grammar::point(id).map_or(id, |p| p.title).to_owned()
        })
    };

    let forms = move || {
        quiz_tile("Word forms quiz (30 days)", stats.with(|s| s.forms.clone()), |id| {
            sabi_core::conjugate::Form::from_id(id).map_or(id, |f| f.label()).to_owned()
        })
    };

    let listening = move || {
        quiz_tile("Listening (30 days)", stats.with(|s| s.listening.clone()), move |key| {
            if let Some(line) = sabi_core::listening::line(key) {
                return line.japanese.clone();
            }
            match key.strip_prefix(sabi_core::grammar::PREFIX) {
                Some(id) => sabi_core::grammar::point(id).map(|p| p.title.to_owned()),
                None => word(key).map(|w| w.japanese),
            }
            .unwrap_or_default()
        })
    };

    let numbers = move || {
        quiz_tile("Numbers quiz (30 days)", stats.with(|s| s.numbers.clone()), |key| sabi_core::numbers::key_label(key).unwrap_or_default())
    };

    let pairs = move || {
        quiz_tile("Verb pairs quiz (30 days)", stats.with(|s| s.pairs.clone()), |id| {
            sabi_core::verb_pairs::pair_by_id(id).map(|p| p.title()).unwrap_or_default()
        })
    };

    let particles = move || {
        quiz_tile("Particles quiz (30 days)", stats.with(|s| s.particles.clone()), |key| {
            sabi_core::particles::particle_by_key(key).map(|p| p.kana.to_owned()).unwrap_or_default()
        })
    };

    let building = move || {
        quiz_tile("Sentence building (30 days)", stats.with(|s| s.building.clone()), |id| {
            sabi_core::building::line_by_id(id).map(|l| l.japanese.clone()).unwrap_or_default()
        })
    };
    let keigo = move || {
        quiz_tile("Keigo quiz (30 days)", stats.with(|s| s.keigo.clone()), |id| {
            sabi_core::keigo::word_by_id(id).map(|w| w.plain.0.to_owned()).unwrap_or_default()
        })
    };
    let giving = move || {
        quiz_tile("Giving and receiving quiz (30 days)", stats.with(|s| s.giving.clone()), |id| {
            sabi_core::giving::verb_by_id(id).map(|v| v.title.to_owned()).unwrap_or_default()
        })
    };
    let missed = move || {
        let list = stats.with(|s| s.most_missed.clone());
        (!list.is_empty()).then(|| {
            view! {
                <div class=TILE>
                    <p class=LABEL>"Missed most (30 days)"</p>
                    <ul class="mt-2 divide-y divide-zinc-100 dark:divide-dim-800">
                        {list
                            .into_iter()
                            .filter_map(|m| word(&m.id).map(|w| (m, w)))
                            .map(|(m, w)| {
                                view! {
                                    <li class="py-1.5 flex items-baseline justify-between gap-3 text-sm">
                                        <span class="min-w-0 truncate">
                                            <span class="font-jp font-semibold text-zinc-900 dark:text-white">{w.japanese.clone()}</span>
                                            {(!w.reading.is_empty())
                                                .then(|| view! { <span class="ml-1.5 font-jp text-xs text-zinc-500 dark:text-dim-400">{w.reading.clone()}</span> })}
                                            <span class="ml-2 text-xs text-zinc-500 dark:text-dim-400">{w.translation.clone()}</span>
                                        </span>
                                        <span class="shrink-0 text-xs font-semibold text-rose-600 dark:text-rose-400">
                                            {format!("missed {} of {}", m.wrong, m.total)}
                                        </span>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </div>
            }
        })
    };

    view! {
        <section class="space-y-3" aria-labelledby="progress-title">
            <div class="flex items-center justify-between gap-3">
                <h2 id="progress-title" class="text-sm font-bold text-zinc-700 dark:text-dim-200">
                    "Your progress"
                </h2>
                <A href=app_href("/stats") attr:class="inline-flex items-center gap-1 text-xs font-semibold text-sakura-600 dark:text-sakura-400 hover:underline">
                    <Icon name=IconName::ChartColumn class="w-3.5 h-3.5" />
                    "All stats"
                </A>
            </div>
            {tiles}
            <div class="grid sm:grid-cols-2 gap-2 sm:gap-3">
                {chart}
                {memory}
            </div>
            {missed}
            {kanji}
            {grammar}
            {forms}
            {listening}
            {numbers}
            {pairs}
            {particles}
            {building}
            {keigo}
            {giving}
        </section>
    }
}
