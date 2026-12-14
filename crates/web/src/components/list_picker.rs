//! Word lists in the word form (Phase 25): your lists as toggle chips, and
//! an input to start a new one. A word's lists are kept in its tags.

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use sabi_core::EntryDraft;
use sabi_core::lists;

use crate::components::icon::{Icon, IconName};
use crate::state::use_app_state;

const CHIP: &str = "inline-flex items-center gap-1 px-3 py-1 rounded-full text-xs font-medium border transition-colors";
const CHIP_ON: &str = "bg-indigoPaper-500 border-indigoPaper-500 text-white";
const CHIP_OFF: &str = "bg-white dark:bg-dim-900 border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:border-indigoPaper-300 dark:hover:border-indigoPaper-700";

#[component]
pub fn ListPicker(draft: RwSignal<EntryDraft>) -> impl IntoView {
    let state = use_app_state();
    let new_list = RwSignal::new(String::new());

    // Your lists, plus any on this word that no saved word is in yet.
    let names = Memo::new(move |_| {
        let mut names: Vec<String> = state.entries.with(|e| lists::counts(e)).into_iter().map(|(n, _)| n).collect();
        draft.with(|d| {
            for n in d.tags.iter().filter_map(|t| lists::name_of(t)) {
                if !names.iter().any(|x| x == n) {
                    names.push(n.to_owned());
                }
            }
        });
        names
    });
    let is_on = move |name: &str| draft.with(|d| lists::to_tag(name).is_some_and(|t| d.tags.contains(&t)));
    let toggle = move |name: String| {
        let on = !is_on(&name);
        draft.update(|d| {
            lists::set(&mut d.tags, &name, on);
        });
    };
    let add_new = move || {
        let name = new_list.get_untracked();
        draft.update(|d| {
            lists::set(&mut d.tags, &name, true);
        });
        new_list.set(String::new());
    };

    view! {
        <div class="space-y-2">
            <Show when=move || names.with(|n| !n.is_empty())>
                <div class="flex flex-wrap gap-2">
                    <For each=move || names.get() key=|n| n.clone() let:name>
                        {
                            let name = StoredValue::new(name);
                            let on = move || name.with_value(|n| is_on(n));
                            view! {
                                <button
                                    type="button"
                                    class=move || format!("{CHIP} {}", if on() { CHIP_ON } else { CHIP_OFF })
                                    aria-pressed=move || on().to_string()
                                    on:click=move |_| toggle(name.get_value())
                                >
                                    <Icon name=IconName::Layers class="w-3 h-3" />
                                    {name.get_value()}
                                </button>
                            }
                        }
                    </For>
                </div>
            </Show>
            <div class="flex gap-2">
                <input
                    type="text"
                    maxlength=lists::MAX_NAME.to_string()
                    class="flex-1 min-w-0 rounded-xl border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-950 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800"
                    placeholder="New list, e.g. Restaurant or Lesson 3"
                    aria-label="New list name"
                    prop:value=move || new_list.get()
                    on:input=move |ev| new_list.set(event_target_value(&ev))
                    on:keydown=move |ev: KeyboardEvent| {
                        if ev.key() == "Enter" {
                            ev.prevent_default();
                            add_new();
                        }
                    }
                />
                <button
                    type="button"
                    class="inline-flex items-center gap-1 px-3 py-2 rounded-xl text-sm font-medium bg-zinc-100 dark:bg-dim-800 text-zinc-700 dark:text-dim-200 hover:bg-zinc-200 dark:hover:bg-dim-700 disabled:opacity-40"
                    disabled=move || new_list.with(|n| n.trim().is_empty())
                    on:click=move |_| add_new()
                >
                    <Icon name=IconName::Plus />
                    "Add"
                </button>
            </div>
        </div>
    }
}

/// A text box for a list name that suggests your existing lists.
#[component]
pub fn ListNameInput(
    value: RwSignal<String>,
    /// Unique element id for the suggestions.
    id: &'static str,
    label: &'static str,
    placeholder: &'static str,
) -> impl IntoView {
    let state = use_app_state();
    let names = Memo::new(move |_| state.entries.with(|e| lists::counts(e)).into_iter().map(|(n, _)| n).collect::<Vec<_>>());
    view! {
        <input
            type="text"
            list=id
            maxlength=lists::MAX_NAME.to_string()
            class="flex-1 min-w-[10rem] rounded-xl border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-950 px-3 py-1.5 text-sm text-zinc-900 dark:text-dim-100 focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800"
            placeholder=placeholder
            aria-label=label
            prop:value=move || value.get()
            on:input=move |ev| value.set(event_target_value(&ev))
        />
        <datalist id=id>
            <For each=move || names.get() key=|n| n.clone() let:name>
                <option value=name></option>
            </For>
        </datalist>
    }
}
