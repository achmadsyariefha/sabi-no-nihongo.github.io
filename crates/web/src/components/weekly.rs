//! "This week" on the Review page (Phase 46): the last 7 days next to the
//! 7 before, for reviews and every quiz, and what was missed most.

use leptos::prelude::*;
use sabi_core::weekly::{self, Quiz, Tally, Weak, Weekly};

use crate::services::clock;
use crate::state::{AppState, use_app_state};

const LABEL: &str = "text-[11px] font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500";
const VALUE: &str = "text-2xl font-bold text-zinc-900 dark:text-white";

fn pct(p: Option<u32>) -> String {
    p.map_or_else(|| "–".to_owned(), |p| format!("{p}%"))
}

/// How this week compares with the last: "+12", "−3", "same", or nothing
/// when there is nothing to compare with.
fn change(now: Option<u32>, before: Option<u32>, unit: &str) -> Option<(String, &'static str)> {
    let (now, before) = (i64::from(now?), i64::from(before?));
    Some(match now - before {
        0 => ("same as last week".to_owned(), "text-zinc-400 dark:text-dim-500"),
        n if n > 0 => (format!("+{n}{unit} on last week"), "text-matcha-700 dark:text-matcha-300"),
        n => (format!("−{}{unit} on last week", -n), "text-rose-600 dark:text-rose-400"),
    })
}

#[component]
pub fn WeeklySummary() -> impl IntoView {
    let state = use_app_state();
    let summary = Memo::new(move |_| {
        let today = state.today.get();
        state.history.with(|h| state.entries.with(|e| weekly::weekly(h, e, today, clock::date_of)))
    });
    move || {
        let w = summary.get();
        (!w.is_empty()).then(|| view! { <WeekCard w state /> })
    }
}

#[component]
fn WeekCard(w: Weekly, state: AppState) -> impl IntoView {
    let Weekly { this, last, weakest } = w;
    let stat = |label: &'static str, value: String, compare: Option<(String, &'static str)>| {
        view! {
            <div class="min-w-0">
                <p class=LABEL>{label}</p>
                <p class=VALUE>{value}</p>
                {compare.map(|(text, look)| view! { <p class=format!("text-[11px] {look}")>{text}</p> })}
            </div>
        }
    };
    let had = |t: Tally| (t.answers > 0).then_some(t);
    let answers = stat("Answers", this.all.answers.to_string(), change(Some(this.all.answers), Some(last.all.answers), ""));
    let right = stat("Right", pct(this.all.accuracy()), change(this.all.accuracy(), had(last.all).and_then(Tally::accuracy), " points"));
    let days = stat("Days studied", format!("{} of 7", this.days), change(Some(this.days), Some(last.days), ""));
    let words = stat("New words", this.new_words.to_string(), change(Some(this.new_words), Some(last.new_words), ""));

    let quizzes: Vec<(Quiz, Tally, Tally)> = this
        .quizzes
        .keys()
        .chain(last.quizzes.keys())
        .copied()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|q| (q, this.quizzes.get(&q).copied().unwrap_or_default(), last.quizzes.get(&q).copied().unwrap_or_default()))
        .collect();
    let rows = quizzes
        .into_iter()
        .map(|(quiz, now, before)| {
            let compare = change(now.accuracy(), had(before).and_then(Tally::accuracy), " points").map(|(t, look)| {
                view! { <span class=format!("text-[11px] {look}")>{t}</span> }
            });
            view! {
                <li class="flex items-baseline gap-2 py-1.5">
                    <span class="min-w-0 flex-1 text-sm text-zinc-700 dark:text-dim-200">{quiz.label()}</span>
                    <span class="text-xs text-zinc-500 dark:text-dim-400">
                        {if now.answers == 1 { "1 answer".to_owned() } else { format!("{} answers", now.answers) }}
                    </span>
                    <span class="w-10 text-right text-sm font-semibold text-zinc-900 dark:text-white">{pct(now.accuracy())}</span>
                    <span class="w-40 text-right hidden sm:inline">{compare}</span>
                </li>
            }
        })
        .collect_view();

    let work_on = (!weakest.is_empty()).then(|| {
        let items = weakest
            .into_iter()
            .map(|weak| {
                let name = topic_label(state, &weak);
                view! {
                    <li class="flex items-baseline gap-2">
                        <span class="text-[11px] font-semibold text-zinc-400 dark:text-dim-500">{weak.quiz.label()}</span>
                        <span class="min-w-0 flex-1 font-jp text-sm font-semibold text-zinc-900 dark:text-white" lang="ja">{name}</span>
                        <span class="shrink-0 text-xs text-rose-600 dark:text-rose-400">{format!("missed {} of {}", weak.wrong, weak.answers)}</span>
                    </li>
                }
            })
            .collect_view();
        view! {
            <div class="space-y-1.5">
                <p class=LABEL>"Missed most this week"</p>
                <ul class="space-y-1">{items}</ul>
            </div>
        }
    });

    view! {
        <section class="rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 p-4 sm:p-5 space-y-4" aria-label="This week">
            <div>
                <h2 class="text-base font-bold text-zinc-900 dark:text-white">"This week"</h2>
                <p class="text-xs text-zinc-500 dark:text-dim-400">"The last 7 days, next to the 7 before."</p>
            </div>
            <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">{answers}{right}{days}{words}</div>
            {(this.all.answers > 0 || last.all.answers > 0).then(|| view! {
                <div>
                    <p class=LABEL>"Right, by quiz"</p>
                    <ul class="divide-y divide-zinc-100 dark:divide-dim-800">{rows}</ul>
                </div>
            })}
            {work_on}
        </section>
    }
}

/// What a missed answer was about, as the Review page's figures name it.
fn topic_label(state: AppState, weak: &Weak) -> String {
    let key = weak.key.as_str();
    match weak.quiz {
        Quiz::Words => state.find(key).map(|w| w.japanese),
        Quiz::Kanji => Some(key.to_owned()),
        Quiz::Grammar => sabi_core::grammar::point(key).map(|p| p.title.to_owned()),
        Quiz::Forms => sabi_core::conjugate::Form::from_id(key).map(|f| f.label().to_owned()),
        Quiz::Listening if key.starts_with(sabi_core::listening::LINE_PREFIX) => sabi_core::listening::line(key).map(|l| l.japanese.clone()),
        Quiz::Listening => match key.strip_prefix(sabi_core::grammar::PREFIX) {
            Some(id) => sabi_core::grammar::point(id).map(|p| p.title.to_owned()),
            None => state.find(key).map(|w| w.japanese),
        },
        Quiz::Numbers => sabi_core::numbers::key_label(key),
        Quiz::Pairs => sabi_core::verb_pairs::pair_by_id(key).map(|p| p.title()),
        Quiz::Particles => sabi_core::particles::particle_by_key(key).map(|p| p.kana.to_owned()),
        Quiz::Keigo => sabi_core::keigo::word_by_id(key).map(|w| w.plain.0.to_owned()),
        Quiz::Giving => sabi_core::giving::verb_by_id(key).map(|v| v.title.to_owned()),
        Quiz::Sentences => sabi_core::building::line_by_id(key).map(|l| l.japanese.clone()),
    }
    .unwrap_or_else(|| key.to_owned())
}
