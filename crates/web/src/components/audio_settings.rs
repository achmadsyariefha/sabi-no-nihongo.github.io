//! Voice, speed and auto-play for reading words aloud (Phase 16).

use leptos::prelude::*;
use sabi_core::settings::SpeechRate;

use crate::components::icon::{Icon, IconName};
use crate::services::speech;
use crate::state::use_app_state;

const SELECT: &str = "w-full rounded-lg border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 px-2 py-1.5 text-xs";

#[component]
pub fn AudioSettings() -> impl IntoView {
    let state = use_app_state();
    let voices = RwSignal::new(speech::japanese_voices());
    speech::on_voices_changed(move || voices.set(speech::japanese_voices()));
    let supported = speech::is_supported();
    let chosen = move || state.settings.with(|s| s.voice.clone());

    view! {
        <details class="group rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 text-xs">
            <summary class="flex items-center gap-2 px-4 py-2.5 cursor-pointer select-none font-semibold text-zinc-600 dark:text-dim-300">
                <Icon name=IconName::Volume class="w-4 h-4" />
                "Audio"
                <span class="font-normal text-zinc-400 dark:text-dim-500">
                    {move || {
                        let rate = state.settings.with(|s| s.speech_rate.label());
                        let auto = if state.auto_play() { " · auto-play on" } else { "" };
                        format!("{rate}{auto}")
                    }}
                </span>
            </summary>
            <div class="px-4 pb-4 pt-1 space-y-3">
                {(!supported)
                    .then(|| view! { <p class="text-rose-600 dark:text-rose-400">"This browser can't read text aloud."</p> })}
                <label class="block space-y-1">
                    <span class="font-semibold text-zinc-500 dark:text-dim-400">"Voice"</span>
                    <select
                        class=SELECT
                        disabled=!supported
                        on:change=move |ev| {
                            let v = event_target_value(&ev);
                            state.set_voice((!v.is_empty()).then_some(v));
                        }
                    >
                        <option value="" selected=move || chosen().is_none()>
                            "Default Japanese voice"
                        </option>
                        {move || {
                            voices
                                .get()
                                .into_iter()
                                .map(|name| {
                                    let value = name.clone();
                                    let is = name.clone();
                                    view! {
                                        <option value=value selected=move || chosen().as_deref() == Some(is.as_str())>
                                            {name}
                                        </option>
                                    }
                                })
                                .collect_view()
                        }}
                    </select>
                    {move || {
                        voices
                            .with(Vec::is_empty)
                            .then(|| {
                                view! {
                                    <span class="block text-zinc-400 dark:text-dim-500">
                                        "No Japanese voice found on this device. Your system's speech settings can add one."
                                    </span>
                                }
                            })
                    }}
                </label>
                <div class="space-y-1">
                    <span class="block font-semibold text-zinc-500 dark:text-dim-400">"Speed"</span>
                    <div class="flex gap-1.5" role="group" aria-label="Speed">
                        {SpeechRate::ALL
                            .iter()
                            .map(|&r| {
                                let on = move || state.settings.with(|s| s.speech_rate == r);
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            format!(
                                                "px-2.5 py-1 rounded-lg border font-semibold {}",
                                                if on() {
                                                    "bg-zinc-900 dark:bg-white border-zinc-900 dark:border-white text-white dark:text-dim-900"
                                                } else {
                                                    "border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300"
                                                },
                                            )
                                        }
                                        aria-pressed=move || on().to_string()
                                        disabled=!supported
                                        on:click=move |_| {
                                            state.set_speech_rate(r);
                                            speech::configure(state.settings.with_untracked(|s| s.voice.clone()), r.rate());
                                            speech::say("こんにちは");
                                        }
                                    >
                                        {r.label()}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
                <label class="flex items-start gap-2">
                    <input
                        type="checkbox"
                        class="mt-0.5 rounded"
                        disabled=!supported
                        prop:checked=move || state.auto_play()
                        on:change=move |ev| state.set_auto_play(event_target_checked(&ev))
                    />
                    <span class="text-zinc-600 dark:text-dim-300">
                        "Read each card aloud when it appears, and the word or sentence after you answer. "
                        <span class="text-zinc-400 dark:text-dim-500">"(Not before answering in Type reading and Fill blank, where the sound gives it away.)"</span>
                    </span>
                </label>
                <button
                    type="button"
                    class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-zinc-200 dark:border-dim-700 font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40"
                    disabled=!supported
                    on:click=move |_| speech::say("今日は日本語を勉強します。")
                >
                    <Icon name=IconName::Volume class="w-3.5 h-3.5" />
                    "Try it"
                </button>
            </div>
        </details>
    }
}
