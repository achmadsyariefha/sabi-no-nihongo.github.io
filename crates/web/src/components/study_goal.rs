//! Today's answers against the study goal (Phase 34), shown on Today and
//! on the Study overview.

use leptos::prelude::*;
use sabi_core::settings::StudyGoal;

use crate::components::icon::{Icon, IconName};
use crate::state::use_app_state;

#[component]
pub fn StudyGoalCard() -> impl IntoView {
    let state = use_app_state();
    let goal = Memo::new(move |_| state.study_goal());
    let count = state.answers_today;
    let percent = move || match goal.get().count() {
        Some(n) => count.get().min(n) * 100 / n,
        None if count.get() > 0 => 100,
        None => 0,
    };
    // The choices, with a goal set by another version if it isn't one.
    let options = move || {
        let now = goal.get();
        let mut all = StudyGoal::ALL.to_vec();
        if !all.contains(&now) {
            all.push(now);
        }
        all.into_iter()
            .map(|g| view! { <option value=g.0.to_string() selected=g == now>{g.label()}</option> })
            .collect_view()
    };

    view! {
        <section class="h-full rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 p-4 sm:p-5" aria-label="Study goal">
            <div class="flex items-center justify-between gap-2">
                <p class="text-[11px] font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500">"Study today"</p>
                <select
                    aria-label="Daily study goal"
                    class="text-xs rounded-lg border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-950 px-2 py-1 text-zinc-600 dark:text-dim-300"
                    on:change=move |ev| {
                        if let Ok(n) = event_target_value(&ev).parse() {
                            state.set_study_goal(StudyGoal(n));
                        }
                    }
                >
                    {options}
                </select>
            </div>
            <div class="mt-2 flex flex-wrap items-baseline gap-x-1">
                <span class="text-3xl font-bold text-zinc-900 dark:text-white">{count}</span>
                {move || match goal.get().count() {
                    Some(n) => view! { <span class="text-sm text-zinc-400">"/" {n} " answers"</span> }.into_any(),
                    None => view! { <span class="text-sm text-zinc-400">{move || if count.get() == 1 { "answer" } else { "answers" }}</span> }.into_any(),
                }}
                <Show when=move || goal.get().is_met(count.get())>
                    <span class="ml-2 inline-flex items-center gap-1 text-xs font-semibold text-matcha-600 dark:text-matcha-400">
                        <Icon name=IconName::Trophy class="w-3.5 h-3.5" />
                        "Goal met"
                    </span>
                </Show>
            </div>
            <div class="mt-2 h-1.5 rounded-full bg-zinc-100 dark:bg-dim-800 overflow-hidden" aria-hidden="true">
                <div class="h-full rounded-full bg-matcha-500 transition-all" style:width=move || format!("{}%", percent())></div>
            </div>
        </section>
    }
}
