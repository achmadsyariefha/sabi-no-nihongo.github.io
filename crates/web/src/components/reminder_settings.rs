//! The daily reminder panel on the Today page (Phase 18).

use leptos::prelude::*;
use leptos::task::spawn_local;
use sabi_core::reminder::{self, ReminderSettings};

use crate::components::icon::{Icon, IconName};
use crate::services::notify::{self, Permission};
use crate::services::reminders;
use crate::state::use_app_state;

#[component]
pub fn ReminderSettingsPanel() -> impl IntoView {
    let state = use_app_state();
    let supported = notify::is_supported();
    let permission = RwSignal::new(notify::permission());
    let note = RwSignal::new(None::<String>);
    let current = move || state.settings.with(|s| s.reminder);

    let set = move |r: ReminderSettings| state.set_reminder(r);
    let turn_on = move |on: bool| {
        note.set(None);
        if !on {
            set(ReminderSettings { enabled: false, ..current() });
            return;
        }
        spawn_local(async move {
            // Ask the browser each time: permission can change in its site settings.
            let answer = match notify::permission() {
                Permission::Ask => notify::request_permission().await,
                known => known,
            };
            permission.set(answer);
            set(ReminderSettings { enabled: answer == Permission::Granted, ..current() });
        });
    };
    let test = move |_| {
        let m = reminders::current_message(state).unwrap_or(reminder::Message {
            title: "Nothing left today".into(),
            body: "Today's goals are met and no cards are due. This is how reminders will look.".into(),
        });
        spawn_local(async move {
            note.set(Some(match notify::show(&m.title, &m.body).await {
                Ok(()) => "Sent. If you don't see it, check your system's notification settings.".into(),
                Err(e) => e,
            }));
        });
    };

    view! {
        <details
            class="group rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900 text-xs"
            on:toggle=move |_| permission.set(notify::permission())
        >
            <summary class="flex items-center gap-2 px-4 py-2.5 cursor-pointer select-none font-semibold text-zinc-600 dark:text-dim-300">
                <Icon name=IconName::Bell class="w-4 h-4" />
                "Daily reminder"
                <span class="font-normal text-zinc-400 dark:text-dim-500">
                    {move || {
                        let r = current();
                        match (r.enabled, permission.get()) {
                            (false, _) => "off".to_owned(),
                            (true, Permission::Granted) => format!("at {}", reminder::format_time(r.at)),
                            (true, _) => format!("at {} · notifications blocked", reminder::format_time(r.at)),
                        }
                    }}
                </span>
            </summary>
            <div class="px-4 pb-4 pt-1 space-y-3">
                {if supported {
                    view! {
                        <div class="flex flex-wrap items-center gap-3">
                            <label class="flex items-center gap-2 cursor-pointer">
                                <input
                                    type="checkbox"
                                    class="w-4 h-4 accent-sakura-500"
                                    prop:checked=move || current().enabled
                                    on:change=move |ev| turn_on(event_target_checked(&ev))
                                />
                                <span class="font-semibold text-zinc-700 dark:text-dim-200">"Remind me every day at"</span>
                            </label>
                            <input
                                type="time"
                                class="rounded-lg border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 px-2 py-1 text-xs"
                                aria-label="Reminder time"
                                prop:value=move || reminder::format_time(current().at)
                                on:change=move |ev| {
                                    if let Some(at) = reminder::parse_time(&event_target_value(&ev)) {
                                        set(ReminderSettings { at, ..current() });
                                    }
                                }
                            />
                            <Show when=move || current().enabled>
                                <button
                                    type="button"
                                    class="px-3 py-1.5 rounded-lg border border-zinc-200 dark:border-dim-700 font-semibold text-zinc-600 dark:text-dim-300 hover:bg-zinc-50 dark:hover:bg-dim-800"
                                    on:click=test
                                >
                                    "Send a test"
                                </button>
                            </Show>
                        </div>
                        <Show when=move || permission.get() == Permission::Denied>
                            <p class="text-rose-600 dark:text-rose-400">
                                "Notifications are blocked for this site. Allow them in your browser's site settings, then turn the reminder on again."
                            </p>
                        </Show>
                        {move || note.get().map(|n| view! { <p class="text-zinc-600 dark:text-dim-300" role="status">{n}</p> })}
                        <p class="text-zinc-500 dark:text-dim-400">
                            "It reminds you only if today's word goal or study goal isn't met, or cards are due. Reminders show while Sabi no Nihongo is open in a tab or installed as an app; if it's closed at that time, you're reminded when you next open it that day. This setting is kept on this device."
                        </p>
                    }
                    .into_any()
                } else {
                    view! { <p class="text-rose-600 dark:text-rose-400">"This browser can't show notifications."</p> }.into_any()
                }}
            </div>
        </details>
    }
}
