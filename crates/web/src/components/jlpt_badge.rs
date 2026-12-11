//! A small "N5" badge for a word's JLPT level.

use leptos::prelude::*;
use sabi_core::jlpt;

/// Shows nothing for `None`.
#[component]
pub fn JlptBadge(#[prop(into)] level: Signal<Option<u8>>) -> impl IntoView {
    move || {
        level.get().map(|l| {
            let name = jlpt::label(l);
            let title = format!("JLPT {name} (from an unofficial word list)");
            view! {
                <span
                    class="inline-flex items-center px-1.5 py-px rounded-md text-[10px] font-bold tracking-wide bg-emerald-50 dark:bg-emerald-950/50 text-emerald-700 dark:text-emerald-300 border border-emerald-200/70 dark:border-emerald-900"
                    title=title
                >
                    {name}
                </span>
            }
        })
    }
}
