//! The Study page's tabs (Phase 58): four groups in one row and, under
//! them, the parts of the group you are in.

use leptos::prelude::*;
use sabi_core::settings::StudyTab;

use crate::state::use_app_state;

const GROUP: &str = "shrink-0 px-3 sm:px-4 py-1.5 rounded-full text-xs font-medium border transition-colors";
const GROUP_ON: &str = "bg-zinc-900 dark:bg-white border-zinc-900 dark:border-white text-white dark:text-dim-900";
const GROUP_OFF: &str = "bg-white dark:bg-dim-900 border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:border-zinc-400";
const PART: &str = "shrink-0 px-2 sm:px-3 py-2 -mb-px text-xs font-medium border-b-2 transition-colors";
const PART_ON: &str = "border-sakura-500 text-sakura-600 dark:text-sakura-400";
const PART_OFF: &str = "border-transparent text-zinc-600 dark:text-dim-300 hover:text-zinc-900 dark:hover:text-white";

pub struct Group {
    pub name: &'static str,
    /// Its parts with their short names. The group opens on the first.
    pub parts: &'static [(StudyTab, &'static str)],
}

pub const GROUPS: [Group; 4] = [
    Group { name: "Overview", parts: &[(StudyTab::Overview, "Overview")] },
    Group {
        name: "Words",
        parts: &[(StudyTab::Words, "JLPT"), (StudyTab::Kanji, "Kanji"), (StudyTab::Pairs, "Verb pairs"), (StudyTab::Numbers, "Numbers")],
    },
    Group {
        name: "Grammar",
        parts: &[
            (StudyTab::Grammar, "Notes"),
            (StudyTab::Forms, "Forms"),
            (StudyTab::Particles, "Particles"),
            (StudyTab::Giving, "Giving"),
            (StudyTab::Keigo, "Keigo"),
            (StudyTab::Sentences, "Sentences"),
        ],
    },
    Group { name: "Listening", parts: &[(StudyTab::Listening, "Listening")] },
];

/// The place in [`GROUPS`] of the group `tab` is in.
fn group_of(tab: StudyTab) -> usize {
    match tab {
        StudyTab::Overview => 0,
        StudyTab::Words | StudyTab::Kanji | StudyTab::Pairs | StudyTab::Numbers => 1,
        StudyTab::Grammar | StudyTab::Forms | StudyTab::Particles | StudyTab::Giving | StudyTab::Keigo | StudyTab::Sentences => 2,
        StudyTab::Listening => 3,
    }
}

#[component]
pub fn StudyTabs(view: Memo<StudyTab>) -> impl IntoView {
    let state = use_app_state();
    let group = Memo::new(move |_| group_of(view.get()));
    let groups = GROUPS
        .iter()
        .enumerate()
        .map(|(i, g)| {
            view! {
                <button
                    type="button"
                    role="tab"
                    class=move || format!("{GROUP} {}", if group.get() == i { GROUP_ON } else { GROUP_OFF })
                    aria-selected=move || (group.get() == i).to_string()
                    on:click=move |_| {
                        // Tapping the group you are in keeps your place.
                        if group.get_untracked() != i {
                            state.set_study_tab(g.parts[0].0);
                        }
                    }
                >
                    {g.name}
                </button>
            }
        })
        .collect_view();
    let parts = move || {
        let g = &GROUPS[group.get()];
        (g.parts.len() > 1).then(|| {
            view! {
                <div class="flex flex-wrap border-b border-zinc-200 dark:border-dim-800" role="tablist" aria-label=g.name>
                    {g
                        .parts
                        .iter()
                        .map(|&(tab, name)| {
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    class=move || format!("{PART} {}", if view.get() == tab { PART_ON } else { PART_OFF })
                                    aria-selected=move || (view.get() == tab).to_string()
                                    on:click=move |_| state.set_study_tab(tab)
                                >
                                    {name}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            }
        })
    };
    view! {
        <div class="space-y-2">
            <div class="flex flex-wrap gap-1.5 sm:gap-2" role="tablist" aria-label="What to study">
                {groups}
            </div>
            {parts}
        </div>
    }
        .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_in_its_group_once() {
        let mut seen = Vec::new();
        for (i, g) in GROUPS.iter().enumerate() {
            for &(tab, _) in g.parts {
                assert_eq!(group_of(tab), i, "{tab:?}");
                assert!(!seen.contains(&tab), "{tab:?}");
                seen.push(tab);
            }
        }
        assert_eq!(seen.len(), 12, "a new part needs a tab");
    }
}
