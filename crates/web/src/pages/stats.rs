//! The Stats page (Phase 22): longer-term numbers than "Your progress" on
//! the Review page. Words logged per month, accuracy by quiz mode and by
//! JLPT level, kanji progress, and the words you find hardest.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use sabi_core::jlpt;
use sabi_core::kanji;
use sabi_core::stats::{self, LongStats, percent};

use crate::components::empty_state::EmptyState;
use crate::components::icon::{Icon, IconName};
use crate::services::base::app_href;
use crate::services::{clock, dictionary};
use crate::state::use_app_state;

const MONTHS: usize = 12;
const TILE: &str = "rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 p-4";
const LABEL: &str = "text-[11px] font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500";
const VALUE: &str = "mt-1 text-2xl font-bold text-zinc-900 dark:text-white";
const MONTH_NAMES: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

fn pct(p: Option<u32>) -> String {
    p.map_or_else(|| "–".to_owned(), |p| format!("{p}%"))
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn month_name(m: u8) -> &'static str {
    MONTH_NAMES[usize::from(m.clamp(1, 12) - 1)]
}

/// A labelled row with a bar for the share right.
fn accuracy_row(label: String, answers: u32, correct: u32, extra: Option<String>) -> impl IntoView {
    let p = percent(correct, answers);
    let width = format!("{}%", p.unwrap_or(0));
    let detail = if answers == 0 { "no answers yet".to_owned() } else { format!("{correct} of {answers} right") };
    view! {
        <li class="space-y-1">
            <div class="flex items-baseline justify-between gap-3 text-sm">
                <span class="font-semibold text-zinc-800 dark:text-dim-100">
                    {label}
                    {extra.map(|e| view! { <span class="ml-1.5 text-xs font-normal text-zinc-500 dark:text-dim-400">{e}</span> })}
                </span>
                <span class="shrink-0 text-xs text-zinc-500 dark:text-dim-400">
                    {detail} <b class="ml-1 text-zinc-800 dark:text-dim-100">{pct(p)}</b>
                </span>
            </div>
            <div class="h-2 rounded-full bg-zinc-100 dark:bg-dim-800 overflow-hidden" aria-hidden="true">
                <div class="h-full rounded-full bg-matcha-500" style:width=width></div>
            </div>
        </li>
    }
}

#[component]
pub fn StatsPage() -> impl IntoView {
    let state = use_app_state();
    let data = Memo::new(move |_| {
        let today = state.today.get();
        state.jlpt.track();
        state.entries.with(|list| state.history.with(|h| LongStats::compute(list, h, today, MONTHS, |e| state.level_of(e))))
    });

    // Kanji progress needs the kanji list. Load it only for someone who
    // has used the kanji quiz (they have it cached already).
    let kanji_ready = RwSignal::new(dictionary::kanji().is_some());
    if !kanji_ready.get_untracked() && state.kanji_srs.with_untracked(|s| !s.is_empty()) {
        spawn_local(async move {
            if dictionary::load().await.is_ok() {
                kanji_ready.set(dictionary::kanji().is_some());
            }
        });
    }
    let kanji_progress = Memo::new(move |_| {
        if !kanji_ready.get() {
            return None;
        }
        let list = dictionary::kanji()?;
        let cutoff = clock::start_of_day_ms(state.today.get().next());
        let yours = state.entries.with(|e| kanji::your_kanji(e, &list));
        Some((yours.len(), state.kanji_srs.with(|s| kanji::progress(&yours, s, cutoff))))
    });

    let totals = move || {
        let t = data.with(|d| d.totals);
        let since = t.since.map(|d| format!("since {}", d.format_ja()));
        view! {
            <div class="grid grid-cols-2 sm:grid-cols-4 gap-2 sm:gap-3">
                <div class=TILE>
                    <p class=LABEL>"Words"</p>
                    <p class=VALUE>{t.words}</p>
                    {since.map(|s| view! { <p class="text-[11px] text-zinc-500 dark:text-dim-400">{s}</p> })}
                </div>
                <div class=TILE>
                    <p class=LABEL>"Days logged"</p>
                    <p class=VALUE>{t.days_logged}</p>
                </div>
                <div class=TILE>
                    <p class=LABEL>"Answers"</p>
                    <p class=VALUE>{t.answers}</p>
                </div>
                <div class=TILE>
                    <p class=LABEL>"Right overall"</p>
                    <p class=VALUE>{pct(percent(t.correct, t.answers))}</p>
                </div>
            </div>
        }
    };

    let months = move || {
        let list = data.with(|d| d.months.clone());
        let max = list.iter().map(|m| m.words).max().unwrap_or(0).max(1);
        let summary = format!(
            "Words logged per month: {}",
            list.iter().map(|m| format!("{} {}: {}", month_name(m.month), m.year, m.words)).collect::<Vec<_>>().join("; ")
        );
        view! {
            <section class=TILE aria-labelledby="months-title">
                <h2 id="months-title" class=LABEL>"Words logged per month"</h2>
                <div class="mt-3 flex items-end gap-1 sm:gap-2 h-32" role="img" aria-label=summary>
                    {list
                        .iter()
                        .map(|m| {
                            let h = m.words * 100 / max;
                            let tip = format!("{} {}: {}", month_name(m.month), m.year, plural(m.words, "word", "words"));
                            let bar = if m.words > 0 {
                                "w-full rounded-t-md bg-sakura-400 dark:bg-sakura-500/80"
                            } else {
                                "w-full h-0.5 rounded bg-zinc-200 dark:bg-dim-800"
                            };
                            view! {
                                <div class="flex-1 h-full flex flex-col justify-end items-center gap-1" title=tip>
                                    <span class="text-[10px] text-zinc-500 dark:text-dim-400">{(m.words > 0).then_some(m.words)}</span>
                                    <div
                                        class=bar
                                        style:height=(m.words > 0).then(|| format!("{h}%"))
                                    ></div>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="mt-1 flex gap-1 sm:gap-2 text-[10px] text-zinc-400 dark:text-dim-500" aria-hidden="true">
                    {list.iter().map(|m| view! { <span class="flex-1 text-center">{month_name(m.month).chars().next().map(String::from)}</span> }).collect_view()}
                </div>
            </section>
        }
    };

    let modes = move || {
        let list = data.with(|d| d.modes.clone());
        view! {
            <section class=TILE aria-labelledby="modes-title">
                <h2 id="modes-title" class=LABEL>"By quiz mode"</h2>
                {if list.is_empty() {
                    view! { <p class="mt-3 text-sm text-zinc-500 dark:text-dim-400">"No answers yet. Review some words to see this."</p> }.into_any()
                } else {
                    view! {
                        <ul class="mt-3 space-y-3">
                            {list.into_iter().map(|m| accuracy_row(m.mode.label().to_owned(), m.answers, m.correct, None)).collect_view()}
                        </ul>
                    }
                    .into_any()
                }}
            </section>
        }
    };

    let levels = move || {
        let list = data.with(|d| d.levels.clone());
        view! {
            <section class=TILE aria-labelledby="levels-title">
                <h2 id="levels-title" class=LABEL>"By JLPT level"</h2>
                {if list.is_empty() {
                    view! { <p class="mt-3 text-sm text-zinc-500 dark:text-dim-400">"No words yet."</p> }.into_any()
                } else {
                    view! {
                        <ul class="mt-3 space-y-3">
                            {list
                                .into_iter()
                                .map(|l| {
                                    let name = l.level.map_or_else(|| "No level".to_owned(), jlpt::label);
                                    accuracy_row(name, l.answers, l.correct, Some(plural(l.words, "word", "words")))
                                })
                                .collect_view()}
                        </ul>
                    }
                    .into_any()
                }}
                <p class="mt-3 text-[11px] text-zinc-400 dark:text-dim-500">"Levels are a guide, from Jonathan Waller's unofficial lists."</p>
            </section>
        }
    };

    let kanji_view = move || {
        let answers = data.with(|d| d.kanji.clone());
        let quiz = (answers.answers > 0).then(|| {
            view! {
                <div class="mt-4 pt-3 border-t border-zinc-100 dark:border-dim-800 space-y-2">
                    <p class="text-sm text-zinc-700 dark:text-dim-200">
                        "Quiz: "
                        <b class="text-zinc-900 dark:text-white">{pct(percent(answers.correct, answers.answers))}</b>
                        {format!(" right ({} of {})", answers.correct, answers.answers)}
                    </p>
                    {(!answers.hardest.is_empty())
                        .then(|| {
                            view! {
                                <p class="text-xs text-zinc-500 dark:text-dim-400 flex flex-wrap items-baseline gap-x-3 gap-y-1">
                                    "Hardest:"
                                    {answers
                                        .hardest
                                        .iter()
                                        .map(|h| {
                                            view! {
                                                <span>
                                                    <span class="font-jp text-base font-semibold text-zinc-900 dark:text-white">{h.kanji.to_string()}</span>
                                                    <span class="ml-1 text-rose-600 dark:text-rose-400">{format!("{}/{}", h.correct, h.answers)}</span>
                                                </span>
                                            }
                                        })
                                        .collect_view()}
                                </p>
                            }
                        })}
                </div>
            }
        });
        let body = match kanji_progress.get() {
            Some((0, _)) => view! { <p class="mt-3 text-sm text-zinc-500 dark:text-dim-400">"None of your words use kanji yet."</p> }.into_any(),
            Some((count, p)) => {
                let total = count.max(1);
                let width = |n: usize| format!("{}%", n * 100 / total);
                view! {
                    <div class="mt-3 h-2.5 rounded-full bg-zinc-100 dark:bg-dim-800 overflow-hidden flex" aria-hidden="true">
                        <div class="h-full bg-matcha-500" style:width=width(p.learned)></div>
                        <div class="h-full bg-indigoPaper-400" style:width=width(p.learning)></div>
                    </div>
                    <ul class="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-xs text-zinc-600 dark:text-dim-300">
                        <li class="flex items-center gap-1">
                            <span class="w-2.5 h-2.5 rounded-sm bg-matcha-500"></span>
                            <b>{p.learned}</b>
                            " learned"
                        </li>
                        <li class="flex items-center gap-1">
                            <span class="w-2.5 h-2.5 rounded-sm bg-indigoPaper-400"></span>
                            <b>{p.learning}</b>
                            " learning"
                        </li>
                        <li class="flex items-center gap-1">
                            <span class="w-2.5 h-2.5 rounded-sm bg-zinc-200 dark:bg-dim-700"></span>
                            <b>{p.new}</b>
                            " not started"
                        </li>
                        <li class="flex items-center gap-1">
                            <b>{p.due}</b>
                            " due today"
                        </li>
                    </ul>
                }
                .into_any()
            }
            None => view! {
                <p class="mt-3 text-sm text-zinc-500 dark:text-dim-400">
                    "Quiz your kanji under "
                    <A
                        href=app_href("/jlpt")
                        on:click=move |_| state.set_study_tab(sabi_core::settings::StudyTab::Kanji)
                        attr:class="font-semibold text-sakura-600 dark:text-sakura-400 hover:underline">"Study → Words → Kanji"</A>
                    " to see their progress here."
                </p>
            }
            .into_any(),
        };
        view! {
            <section class=TILE aria-labelledby="kanji-title">
                <h2 id="kanji-title" class=LABEL>"Kanji"</h2>
                {body}
                {quiz}
            </section>
        }
    };

    let hardest = move || {
        let list = data.with(|d| d.hardest.clone());
        view! {
            <section class=TILE aria-labelledby="hard-title">
                <h2 id="hard-title" class=LABEL>"Hardest words"</h2>
                {if list.is_empty() {
                    view! {
                        <p class="mt-3 text-sm text-zinc-500 dark:text-dim-400">
                            {format!("Words you've answered at least {} times and missed show up here.", stats::HARD_MIN_ANSWERS)}
                        </p>
                    }
                    .into_any()
                } else {
                    view! {
                        <ul class="mt-2 divide-y divide-zinc-100 dark:divide-dim-800">
                            {list
                                .into_iter()
                                .filter_map(|h| state.find(&h.id).map(|w| (h, w)))
                                .map(|(h, w)| {
                                    view! {
                                        <li class="py-2 flex items-baseline justify-between gap-3 text-sm">
                                            <span class="min-w-0 truncate">
                                                <span class="font-jp font-semibold text-zinc-900 dark:text-white">{w.japanese.clone()}</span>
                                                {(!w.reading.is_empty())
                                                    .then(|| view! { <span class="ml-1.5 font-jp text-xs text-zinc-500 dark:text-dim-400">{w.reading.clone()}</span> })}
                                                <span class="ml-2 text-xs text-zinc-500 dark:text-dim-400">{w.translation.clone()}</span>
                                            </span>
                                            <span class="shrink-0 text-xs font-semibold text-rose-600 dark:text-rose-400">
                                                {format!("{} of {} right ({})", h.correct, h.answers, pct(percent(h.correct, h.answers)))}
                                            </span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    }
                    .into_any()
                }}
            </section>
        }
    };

    let content = move || {
        if state.entries.with(Vec::is_empty) {
            return view! {
                <EmptyState kanji="統" title="No stats yet" message="Log a word on Today and review it to start seeing your numbers here." />
            }
            .into_any();
        }
        view! {
            <div class="space-y-3">
                {totals}
                {months}
                <div class="grid md:grid-cols-2 gap-3">
                    {modes}
                    {levels}
                </div>
                <div class="grid md:grid-cols-2 gap-3">
                    {kanji_view}
                    {hardest}
                </div>
                <p class="text-[11px] text-zinc-400 dark:text-dim-500">
                    "Answers are counted from your review history, which keeps your newest 5,000."
                </p>
            </div>
        }
        .into_any()
    };

    view! {
        <div class="space-y-6">
            <div>
                <h1 class="text-2xl font-bold font-jp-serif text-zinc-900 dark:text-white flex items-center gap-2">
                    <Icon name=IconName::ChartColumn class="w-6 h-6 text-sakura-500" />
                    "Stats"
                </h1>
                <p class="text-xs text-zinc-500 dark:text-dim-400 mt-0.5">"Your words and reviews over the long run."</p>
            </div>
            {content}
        </div>
    }
}
