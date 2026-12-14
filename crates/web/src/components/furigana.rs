//! Furigana above kanji (Phase 36), and the button that turns it off.

use leptos::prelude::*;
use sabi_core::DailyEntry;
use sabi_core::furigana::{self, Part};

use crate::state::use_app_state;

/// Japanese text with its reading above the kanji, or just the text when
/// furigana is off or can't be placed.
#[component]
pub fn Ruby(#[prop(into)] text: String, #[prop(into)] reading: String) -> impl IntoView {
    let parts = furigana::word(&text, &reading);
    view! { <RubyParts text parts /> }
}

/// The same for a sentence, whose reading may have commas in it. Without a
/// reading, only the saved word `entry` gets its own.
#[component]
pub fn RubySentence(
    #[prop(into)] text: String,
    #[prop(optional, into)] reading: String,
    #[prop(optional_no_strip)] entry: Option<DailyEntry>,
) -> impl IntoView {
    let parts = furigana::align(&text, &reading).or_else(|| furigana::word_in(&text, &entry?));
    view! { <RubyParts text parts /> }
}

#[component]
fn RubyParts(text: String, parts: Option<Vec<Part>>) -> impl IntoView {
    let state = use_app_state();
    move || match parts.as_ref().filter(|_| state.furigana()) {
        None => text.clone().into_any(),
        Some(parts) => parts
            .iter()
            .cloned()
            .map(|p| match p.ruby {
                None => p.text.into_any(),
                Some(r) => view! { <ruby>{p.text}<rp>"("</rp><rt>{r}</rt><rp>")"</rp></ruby> }.into_any(),
            })
            .collect_view()
            .into_any(),
    }
}

/// A word's reading to show beside it: nothing while furigana already shows
/// it, unless there are several.
pub fn reading_beside(text: &str, reading: &str) -> Option<String> {
    let placed = use_app_state().furigana() && !furigana::is_several(reading) && furigana::word(text, reading).is_some();
    (!placed && !reading.is_empty()).then(|| reading.to_owned())
}

/// The same for a sentence.
pub fn sentence_reading_beside(text: &str, reading: &str) -> Option<String> {
    let placed = use_app_state().furigana() && furigana::align(text, reading).is_some();
    (!placed && !reading.is_empty()).then(|| reading.to_owned())
}

#[component]
pub fn FuriganaToggle() -> impl IntoView {
    let state = use_app_state();
    view! {
        <button
            type="button"
            class=move || {
                format!(
                    "shrink-0 px-3 py-1.5 rounded-full text-xs font-medium border transition-colors {}",
                    if state.furigana() {
                        "bg-zinc-900 dark:bg-white border-zinc-900 dark:border-white text-white dark:text-dim-900"
                    } else {
                        "bg-white dark:bg-dim-900 border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:border-zinc-400"
                    },
                )
            }
            title="Show readings above kanji"
            aria-pressed=move || state.furigana().to_string()
            on:click=move |_| state.set_furigana(!state.furigana())
        >
            "Furigana"
        </button>
    }
}
