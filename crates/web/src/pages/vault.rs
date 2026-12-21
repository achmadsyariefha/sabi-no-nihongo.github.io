use std::collections::BTreeSet;

use leptos::ev::SubmitEvent;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use sabi_core::DailyEntry;
use sabi_core::backup::{self, Extras};
use sabi_core::{group_practice, jlpt, lists};
use sabi_core::model::sort_newest_first;
use sabi_core::vault::{self, GroupKey, VaultFilter, WordGroup, tag_counts};

use crate::components::empty_state::EmptyState;
use crate::components::entry_card::EntryCard;
use crate::components::furigana::{FuriganaToggle, Ruby};
use crate::components::group_practice::GroupPractice;
use crate::components::icon::{Icon, IconName};
use crate::components::list_picker::ListNameInput;
use crate::services::base::app_href;
use crate::services::{clock, dictionary, files};
use crate::state::use_app_state;

const CHIP: &str = "shrink-0 px-3 py-1 rounded-full text-xs font-medium border transition-colors disabled:opacity-40 disabled:cursor-not-allowed";
const CHIP_ON: &str = "bg-zinc-900 dark:bg-white border-zinc-900 dark:border-white text-white dark:text-dim-900";
const CHIP_OFF: &str = "bg-white dark:bg-dim-900 border-zinc-200 dark:border-dim-700 text-zinc-600 dark:text-dim-300 hover:border-zinc-400";

const BAR_BTN: &str = "inline-flex items-center gap-1 px-3 py-1.5 rounded-xl bg-white dark:bg-dim-900 border border-zinc-200 dark:border-dim-700 font-semibold text-zinc-700 dark:text-dim-200 hover:bg-zinc-50 dark:hover:bg-dim-800 disabled:opacity-40 disabled:cursor-not-allowed";

fn words(n: usize) -> String {
    format!("{n} word{}", if n == 1 { "" } else { "s" })
}

/// The id of a kanji's group on the page.
fn group_id(kanji: char) -> String {
    format!("kanji-group-{:x}", kanji as u32)
}

fn chip(active: bool) -> String {
    format!("{CHIP} {}", if active { CHIP_ON } else { CHIP_OFF })
}

#[component]
pub fn VaultPage() -> impl IntoView {
    let state = use_app_state();
    let navigate = use_navigate();
    let filter = RwSignal::new(VaultFilter::default());

    let tags = Memo::new(move |_| state.entries.with(|list| tag_counts(list)));
    let word_lists = Memo::new(move |_| state.entries.with(|list| lists::counts(list)));
    let export_error = RwSignal::new(None::<String>);
    // Saves the chosen list as a backup file holding just its words.
    let export_list = move |name: String| {
        let words: Vec<DailyEntry> = state.entries.with_untracked(|l| l.iter().filter(|e| lists::contains(e, &name)).cloned().collect());
        let body = backup::to_json(&words, &Extras::default(), clock::now_ms());
        let file = format!("sabi-list-{}.json", lists::file_slug(&name));
        export_error.set(files::download(&file, "application/json", &body).err().map(|_| "The file couldn't be saved.".to_owned()));
    };
    let review_nav = navigate.clone();
    let review_list = Callback::new(move |name: String| {
        state.review.update(|s| s.set_list(Some(name)));
        review_nav("/review", Default::default());
    });
    // The list being renamed, and its new name (Phase 26).
    let renaming = RwSignal::new(None::<String>);
    let new_name = RwSignal::new(String::new());
    let rename_list = move |from: String| {
        let Some(to) = lists::clean_name(&new_name.get_untracked()) else { return };
        let taken = to != from && word_lists.with_untracked(|l| l.iter().any(|(n, _)| *n == to));
        let msg = format!("You already have a list called \u{201c}{to}\u{201d}. Merge \u{201c}{from}\u{201d} into it?");
        if taken && !window().confirm_with_message(&msg).unwrap_or(false) {
            return;
        }
        state.rename_list(&from, &to);
        renaming.set(None);
        filter.update(|f| f.list = Some(to));
    };
    let delete_list = move |name: String| {
        let n = word_lists.with_untracked(|l| l.iter().find(|(x, _)| *x == name).map_or(0, |(_, n)| *n));
        let msg = format!("Delete the list \u{201c}{name}\u{201d}? Its {} will stay in your Vault.", words(n));
        if window().confirm_with_message(&msg).unwrap_or(false) {
            state.delete_list(&name);
            filter.update(|f| f.list = None);
        }
    };

    // Picking several words to put in a list: the ids picked, or `None` when
    // not picking.
    let picked = RwSignal::new(None::<BTreeSet<String>>);
    let picking = Memo::new(move |_| picked.with(Option::is_some));
    // Only words that still exist count.
    let picked_count = Memo::new(move |_| {
        picked.with(|p| p.as_ref().map_or(0, |p| state.entries.with(|l| l.iter().filter(|e| p.contains(&e.id)).count())))
    });
    let target = RwSignal::new(String::new());
    let pick_note = RwSignal::new(String::new());
    let put_in_list = move |name: String, on: bool| {
        let Some(name) = lists::clean_name(&name) else { return };
        let n = picked.with_untracked(|p| p.as_ref().map_or(0, |p| state.set_in_list(p, &name, on)));
        pick_note.set(match (on, n) {
            (true, 0) => format!("Those words are already in {name}."),
            (true, n) => format!("Added {} to {name}.", words(n)),
            (false, n) => format!("Took {} out of {name}.", words(n)),
        });
        picked.update(|p| {
            if let Some(p) = p {
                p.clear();
            }
        });
        // A list with no words left is gone; show all words again.
        if !word_lists.with_untracked(|l| l.iter().any(|(x, _)| *x == name)) {
            filter.update(|f| {
                if f.list.as_ref() == Some(&name) {
                    f.list = None;
                }
            });
        }
    };

    // Words per JLPT level, N5 first; empty until the levels have loaded.
    let levels = Memo::new(move |_| {
        if state.jlpt.with(Option::is_none) {
            return Vec::new();
        }
        state.entries.with(|list| {
            jlpt::LEVELS
                .iter()
                .map(|&l| (l, list.iter().filter(|e| state.level_of(e) == Some(l)).count()))
                .collect::<Vec<(u8, usize)>>()
        })
    });
    let results = Memo::new(move |_| {
        let f = filter.get();
        state.entries.with(|list| {
            let mut found: Vec<DailyEntry> = f.apply(list, |e| state.level_of(e)).into_iter().cloned().collect();
            sort_newest_first(&mut found);
            found
        })
    });

    let by_kanji = Memo::new(move |_| state.settings.with(|s| s.vault_by_kanji));

    // navigate() adds the router base itself, so pass the bare path.
    let on_edit = Callback::new(move |id: String| {
        state.editing.set(Some(id));
        navigate("/", Default::default());
    });

    view! {
        <Show
            when=move || state.entries.with(|l| !l.is_empty())
            fallback=|| {
                view! {
                    <EmptyState
                        kanji="語彙"
                        title="No words yet"
                        message="Every word you log will be collected here, searchable by text and tag."
                    >
                        <A
                            href=app_href("/")
                            attr:class="inline-flex px-4 py-2 rounded-full bg-zinc-900 dark:bg-white text-white dark:text-dim-900 text-sm font-semibold"
                        >
                            "Go to Today"
                        </A>
                    </EmptyState>
                }
            }
        >
            <div class="space-y-5">
                <div class="flex flex-col sm:flex-row sm:items-end sm:justify-between gap-2">
                    <div>
                        <p class="text-xs font-semibold uppercase tracking-wider text-sakura-600 dark:text-sakura-400">"Word Vault"</p>
                        <h1 class="text-2xl font-bold text-zinc-900 dark:text-white">
                            {move || {
                                let n = state.stats.with(|s| s.total_entries);
                                if n == 1 { "1 word".to_owned() } else { format!("{n} words") }
                            }}
                        </h1>
                    </div>
                    <Show when=move || filter.with(|f| f.is_active())>
                        <p class="text-sm text-zinc-500 dark:text-dim-400">
                            {move || results.with(|r| r.len())}
                            " shown · "
                            <button
                                type="button"
                                class="font-semibold text-sakura-600 dark:text-sakura-400 hover:underline"
                                on:click=move |_| filter.set(VaultFilter::default())
                            >
                                "Clear filters"
                            </button>
                        </p>
                    </Show>
                </div>

                <div class="flex flex-col sm:flex-row gap-3">
                    <label class="relative flex-1">
                        <span class="sr-only">"Search words"</span>
                        <span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-zinc-400">
                            <Icon name=IconName::Search />
                        </span>
                        <input
                            type="search"
                            class="w-full rounded-full border border-zinc-200 dark:border-dim-700 bg-white dark:bg-dim-900 pl-10 pr-4 py-2.5 text-sm focus:outline-none focus:ring-2 focus:ring-sakura-300 dark:focus:ring-sakura-800"
                            placeholder="Search Japanese, reading, meaning, notes, tags…"
                            prop:value=move || filter.with(|f| f.query.clone())
                            on:input=move |ev| filter.update(|f| f.query = event_target_value(&ev))
                        />
                    </label>
                    <div class="flex items-center gap-2">
                        <button
                            type="button"
                            class=move || format!("{} flex-1 inline-flex items-center justify-center gap-1.5 py-2.5 text-sm", chip(filter.with(|f| f.favorites_only)))
                            aria-pressed=move || filter.with(|f| f.favorites_only).to_string()
                            on:click=move |_| filter.update(|f| f.favorites_only = !f.favorites_only)
                        >
                            <Icon name=IconName::Star class="w-4 h-4 fill-current text-amber-400" />
                            "Favorites"
                        </button>
                        <FuriganaToggle />
                    </div>
                </div>

                <div class="flex gap-2 overflow-x-auto pb-1 -mx-4 px-4 sm:mx-0 sm:px-0 sm:flex-wrap">
                    <button
                        type="button"
                        class=move || chip(filter.with(|f| f.tag.is_none()))
                        on:click=move |_| filter.update(|f| f.tag = None)
                    >
                        "All tags"
                    </button>
                    <For each=move || tags.get() key=|(t, n)| (t.clone(), *n) let:item>
                        {
                            let (tag, n) = item;
                            let tag = StoredValue::new(tag);
                            let active = move || filter.with(|f| tag.with_value(|t| f.tag.as_ref() == Some(t)));
                            view! {
                                <button
                                    type="button"
                                    class=move || chip(active())
                                    aria-pressed=move || active().to_string()
                                    on:click=move |_| {
                                        let t = tag.get_value();
                                        filter.update(|f| f.tag = if f.tag.as_ref() == Some(&t) { None } else { Some(t) });
                                    }
                                >
                                    "#"
                                    {tag.get_value()}
                                    <span class="ml-1 opacity-60">{n}</span>
                                </button>
                            }
                        }
                    </For>
                </div>

                <Show when=move || levels.with(|l| l.iter().any(|(_, n)| *n > 0))>
                    <div class="flex items-center gap-2 overflow-x-auto pb-1 -mx-4 px-4 sm:mx-0 sm:px-0 sm:flex-wrap" role="group" aria-label="JLPT level">
                        <span class="shrink-0 text-[11px] font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500">"JLPT"</span>
                        <button
                            type="button"
                            class=move || chip(filter.with(|f| f.level.is_none()))
                            on:click=move |_| filter.update(|f| f.level = None)
                        >
                            "All levels"
                        </button>
                        <For each=move || levels.get() key=|item| *item let:item>
                            {
                                let (level, n) = item;
                                let active = move || filter.with(|f| f.level == Some(level));
                                view! {
                                    <button
                                        type="button"
                                        class=move || chip(active())
                                        aria-pressed=move || active().to_string()
                                        disabled=n == 0
                                        on:click=move |_| filter.update(|f| f.level = if f.level == Some(level) { None } else { Some(level) })
                                    >
                                        {jlpt::label(level)}
                                        <span class="ml-1 opacity-60">{n}</span>
                                    </button>
                                }
                            }
                        </For>
                    </div>
                </Show>

                <Show when=move || word_lists.with(|l| !l.is_empty())>
                    <div class="space-y-2">
                        <div class="flex items-center gap-2 overflow-x-auto pb-1 -mx-4 px-4 sm:mx-0 sm:px-0 sm:flex-wrap" role="group" aria-label="Word lists">
                            <span class="shrink-0 text-[11px] font-semibold uppercase tracking-wider text-zinc-400 dark:text-dim-500">"Lists"</span>
                            <button
                                type="button"
                                class=move || chip(filter.with(|f| f.list.is_none()))
                                on:click=move |_| filter.update(|f| f.list = None)
                            >
                                "All words"
                            </button>
                            <For each=move || word_lists.get() key=|item| item.clone() let:item>
                                {
                                    let (name, n) = item;
                                    let name = StoredValue::new(name);
                                    let active = move || name.with_value(|nm| filter.with(|f| f.list.as_ref() == Some(nm)));
                                    view! {
                                        <button
                                            type="button"
                                            class=move || chip(active())
                                            aria-pressed=move || active().to_string()
                                            on:click=move |_| {
                                                let nm = name.get_value();
                                                filter.update(|f| f.list = if f.list.as_ref() == Some(&nm) { None } else { Some(nm) });
                                            }
                                        >
                                            <Icon name=IconName::Layers class="w-3 h-3 inline -mt-0.5 mr-1" />
                                            {name.get_value()}
                                            <span class="ml-1 opacity-60">{n}</span>
                                        </button>
                                    }
                                }
                            </For>
                        </div>
                        {move || {
                            filter
                                .with(|f| f.list.clone())
                                .map(|name| {
                                    let n = word_lists.with(|l| l.iter().find(|(x, _)| *x == name).map_or(0, |(_, n)| *n));
                                    let (a, b, d) = (name.clone(), name.clone(), name.clone());
                                    let name = StoredValue::new(name);
                                    let is_renaming = Memo::new(move |_| renaming.with(|r| name.with_value(|n| r.as_ref() == Some(n))));
                                    view! {
                                        <div class="flex flex-wrap items-center gap-2 rounded-2xl border border-indigoPaper-200 dark:border-indigoPaper-900/60 bg-indigoPaper-50 dark:bg-indigoPaper-900/20 px-3 py-2 text-xs">
                                            <span class="font-semibold text-indigoPaper-700 dark:text-indigoPaper-300">
                                                {format!("{} · {}", name.get_value(), words(n))}
                                            </span>
                                            <span class="ml-auto flex flex-wrap gap-2">
                                                <button
                                                    type="button"
                                                    class=BAR_BTN
                                                    on:click=move |_| review_list.run(a.clone())
                                                >
                                                    <Icon name=IconName::Layers class="w-3.5 h-3.5" />
                                                    "Review this list"
                                                </button>
                                                <button
                                                    type="button"
                                                    class=BAR_BTN
                                                    title="Saves this list's words as a file you can share; import it with Backup & sync"
                                                    on:click=move |_| export_list(b.clone())
                                                >
                                                    <Icon name=IconName::Download class="w-3.5 h-3.5" />
                                                    "Export list"
                                                </button>
                                                <button
                                                    type="button"
                                                    class=BAR_BTN
                                                    aria-expanded=move || is_renaming.get().to_string()
                                                    on:click=move |_| {
                                                        if is_renaming.get_untracked() {
                                                            renaming.set(None);
                                                        } else {
                                                            new_name.set(name.get_value());
                                                            renaming.set(Some(name.get_value()));
                                                        }
                                                    }
                                                >
                                                    <Icon name=IconName::PenLine class="w-3.5 h-3.5" />
                                                    "Rename"
                                                </button>
                                                <button
                                                    type="button"
                                                    class=BAR_BTN
                                                    title="Deletes the list; its words stay in your Vault"
                                                    on:click=move |_| delete_list(d.clone())
                                                >
                                                    <Icon name=IconName::Trash class="w-3.5 h-3.5" />
                                                    "Delete list"
                                                </button>
                                            </span>
                                            <Show when=move || is_renaming.get()>
                                                <form
                                                    class="w-full flex flex-wrap gap-2"
                                                    on:submit=move |ev: SubmitEvent| {
                                                        ev.prevent_default();
                                                        rename_list(name.get_value());
                                                    }
                                                >
                                                    <ListNameInput value=new_name id="rename-lists" label="New name for this list" placeholder="New name" />
                                                    <button type="submit" class=BAR_BTN disabled=move || new_name.with(|n| n.trim().is_empty())>
                                                        "Save name"
                                                    </button>
                                                    <button type="button" class=BAR_BTN on:click=move |_| renaming.set(None)>
                                                        "Cancel"
                                                    </button>
                                                </form>
                                            </Show>
                                            {move || export_error.get().map(|e| view! { <p class="w-full text-rose-600 dark:text-rose-400" role="alert">{e}</p> })}
                                        </div>
                                    }
                                })
                        }}
                    </div>
                </Show>

                <div class="flex flex-wrap items-center gap-2 text-xs">
                    <button
                        type="button"
                        class=BAR_BTN
                        aria-pressed=move || picking.get().to_string()
                        on:click=move |_| {
                            pick_note.set(String::new());
                            picked.update(|p| *p = if p.is_some() { None } else { Some(BTreeSet::new()) });
                        }
                    >
                        <Icon name=IconName::CircleCheck class="w-3.5 h-3.5" />
                        {move || if picking.get() { "Done selecting" } else { "Select words" }}
                    </button>
                    <button
                        type="button"
                        class=move || if by_kanji.get() { format!("{BAR_BTN} ring-2 ring-sakura-300 dark:ring-sakura-800") } else { BAR_BTN.to_owned() }
                        aria-pressed=move || by_kanji.get().to_string()
                        on:click=move |_| state.set_vault_by_kanji(!by_kanji.get_untracked())
                    >
                        <Icon name=IconName::Layers class="w-3.5 h-3.5" />
                        "Group by kanji"
                    </button>
                    <Show when=move || picking.get()>
                        <button
                            type="button"
                            class=BAR_BTN
                            disabled=move || results.with(Vec::is_empty)
                            on:click=move |_| {
                                picked.update(|p| {
                                    if let Some(p) = p {
                                        results.with_untracked(|r| p.extend(r.iter().map(|e| e.id.clone())));
                                    }
                                })
                            }
                        >
                            {move || format!("Select all {}", results.with(Vec::len))}
                        </button>
                        <button
                            type="button"
                            class=BAR_BTN
                            disabled=move || picked_count.get() == 0
                            on:click=move |_| picked.set(Some(BTreeSet::new()))
                        >
                            "Clear"
                        </button>
                        <form
                            class="w-full flex flex-wrap items-center gap-2 rounded-2xl border border-indigoPaper-200 dark:border-indigoPaper-900/60 bg-indigoPaper-50 dark:bg-indigoPaper-900/20 px-3 py-2"
                            on:submit=move |ev: SubmitEvent| {
                                ev.prevent_default();
                                put_in_list(target.get_untracked(), true);
                            }
                        >
                            <span class="font-semibold text-indigoPaper-700 dark:text-indigoPaper-300" role="status">
                                {move || format!("{} selected", words(picked_count.get()))}
                            </span>
                            <ListNameInput value=target id="select-lists" label="List for the selected words" placeholder="List name, new or existing" />
                            <button
                                type="submit"
                                class=BAR_BTN
                                disabled=move || picked_count.get() == 0 || target.with(|t| t.trim().is_empty())
                            >
                                <Icon name=IconName::Plus class="w-3.5 h-3.5" />
                                "Add to list"
                            </button>
                            {move || {
                                filter
                                    .with(|f| f.list.clone())
                                    .map(|name| {
                                        let label = format!("Take out of {name}");
                                        view! {
                                            <button
                                                type="button"
                                                class=BAR_BTN
                                                disabled=move || picked_count.get() == 0
                                                on:click=move |_| put_in_list(name.clone(), false)
                                            >
                                                <Icon name=IconName::X class="w-3.5 h-3.5" />
                                                {label}
                                            </button>
                                        }
                                    })
                            }}
                            <p class="w-full text-zinc-600 dark:text-dim-300 empty:hidden" role="status">{move || pick_note.get()}</p>
                        </form>
                    </Show>
                </div>

                <Show
                    when=move || results.with(|r| !r.is_empty())
                    fallback=|| {
                        view! {
                            <p class="py-12 text-center text-sm text-zinc-500 dark:text-dim-400">"No words match these filters."</p>
                        }
                    }
                >
                    {move || {
                        if by_kanji.get() {
                            view! { <KanjiGroups shown=results picked pick_note on_edit /> }.into_any()
                        } else {
                            view! { <WordGrid words=results picked pick_note on_edit /> }.into_any()
                        }
                    }}
                </Show>
            </div>
        </Show>
    }
}

/// The words as cards. While selecting (`picked` is some), the whole card is
/// one checkbox. The views are type-erased here and in [`KanjiGroups`]:
/// nested in the page as they are, they take the compiler many minutes.
#[component]
fn WordGrid(
    #[prop(into)] words: Signal<Vec<DailyEntry>>,
    picked: RwSignal<Option<BTreeSet<String>>>,
    pick_note: RwSignal<String>,
    on_edit: Callback<String>,
) -> impl IntoView {
    let picking = Memo::new(move |_| picked.with(Option::is_some));
    view! {
        <div class="grid sm:grid-cols-2 lg:grid-cols-3 gap-4">
            <For each=move || words.get() key=|e| (e.id.clone(), e.updated_at) let:entry>
                {
                    let id = StoredValue::new(entry.id.clone());
                    let label = format!("Select {}", entry.japanese);
                    let on = Memo::new(move |_| picked.with(|p| p.as_ref().is_some_and(|p| id.with_value(|id| p.contains(id)))));
                    view! {
                        <div class="relative grid">
                            <EntryCard entry compact=true on_edit />
                            <Show when=move || picking.get()>
                                <button
                                    type="button"
                                    role="checkbox"
                                    aria-label=label.clone()
                                    aria-checked=move || on.get().to_string()
                                    class=move || {
                                        format!(
                                            "absolute inset-0 rounded-2xl border-2 flex items-start justify-end p-3 transition-colors {}",
                                            if on.get() {
                                                "border-indigoPaper-500 bg-indigoPaper-500/10 text-indigoPaper-600 dark:text-indigoPaper-300"
                                            } else {
                                                "border-dashed border-zinc-300 dark:border-dim-600 text-zinc-300 dark:text-dim-600"
                                            },
                                        )
                                    }
                                    on:click=move |_| {
                                        pick_note.set(String::new());
                                        picked.update(|p| {
                                            if let Some(p) = p {
                                                let id = id.get_value();
                                                if !p.remove(&id) {
                                                    p.insert(id);
                                                }
                                            }
                                        })
                                    }
                                >
                                    <Icon name=IconName::CircleCheck class="w-6 h-6" />
                                </button>
                            </Show>
                        </div>
                    }
                        .into_any()
                }
            </For>
        </div>
    }
        .into_any()
}

/// The words grouped by the kanji they share (Phase 49). Each group shows
/// its words in a line; tap it for their cards. A kanji's words can be
/// practised, in place of the groups (Phase 50).
#[component]
fn KanjiGroups(
    shown: Memo<Vec<DailyEntry>>,
    picked: RwSignal<Option<BTreeSet<String>>>,
    pick_note: RwSignal<String>,
    on_edit: Callback<String>,
) -> impl IntoView {
    let state = use_app_state();
    let groups = Memo::new(move |_| shown.with(|w| vault::by_kanji(w)));
    let practising = RwSignal::new(None::<(char, Vec<DailyEntry>)>);
    let picking = Memo::new(move |_| picked.with(Option::is_some));
    let top = NodeRef::<Div>::new();
    // Selecting needs the groups.
    Effect::new(move |_| {
        if picking.get() && practising.with_untracked(Option::is_some) {
            practising.set(None);
        }
    });
    let practise = move |kanji: char, words: Vec<DailyEntry>| {
        practising.set(Some((kanji, words)));
        request_animation_frame(move || {
            if let Some(t) = top.try_get_untracked().flatten() {
                t.scroll_into_view();
            }
        });
    };
    // Back to the group that was practised.
    let close = Callback::new(move |_| {
        let Some((kanji, _)) = practising.get_untracked() else { return };
        practising.set(None);
        request_animation_frame(move || {
            if let Some(g) = document().get_element_by_id(&group_id(kanji)) {
                g.scroll_into_view();
            }
        });
    });
    let open = RwSignal::new(BTreeSet::<GroupKey>::new());
    // Meanings come with the dictionary; the groups don't wait for them.
    let have_kanji = RwSignal::new(dictionary::kanji().is_some());
    if !have_kanji.get_untracked() {
        spawn_local(async move {
            if dictionary::load().await.is_ok() {
                // The page may be gone by now.
                let _ = have_kanji.try_set(dictionary::kanji().is_some());
            }
        });
    }
    view! {
        <div node_ref=top class="scroll-mt-24">
        {move || {
            practising.get().map(|(kanji, words)| view! { <GroupPractice kanji words on_close=close /> })
        }}
        <div class="space-y-3" class:hidden=move || practising.with(Option::is_some)>
            <p class="text-xs text-zinc-500 dark:text-dim-400">
                "Words that share a kanji are together, so a word can be in more than one group. Tap a group to open its words."
            </p>
            <For each=move || groups.get() key=|g| (g.key, g.words.iter().map(|w| (w.id.clone(), w.updated_at)).collect::<Vec<_>>()) let:group>
                {
                    let WordGroup { key, words: list } = group;
                    let is_open = Memo::new(move |_| open.with(|o| o.contains(&key)));
                    let count = words(list.len());
                    let line = list
                        .iter()
                        .map(|w| view! { <span class="font-jp" lang="ja"><Ruby text=w.japanese.clone() reading=w.reading.clone() /></span> })
                        .collect_view();
                    let title = move || match key {
                        GroupKey::Kanji(c) => {
                            if have_kanji.get() {
                                dictionary::kanji().and_then(|l| l.get(c).map(|k| k.short_meaning())).unwrap_or_default()
                            } else {
                                String::new()
                            }
                        }
                        GroupKey::Unshared => "No shared kanji".to_owned(),
                        GroupKey::NoKanji => "Without kanji".to_owned(),
                    };
                    let mark = match key {
                        GroupKey::Kanji(c) => c.to_string(),
                        GroupKey::Unshared => "他".to_owned(),
                        GroupKey::NoKanji => "あ".to_owned(),
                    };
                    let list = StoredValue::new(list);
                    let practise_button = move || {
                        let GroupKey::Kanji(c) = key else { return None };
                        let can = !picking.get() && list.with_value(|w| state.entries.with(|all| group_practice::can_practise(w, all)));
                        can.then(|| {
                            view! {
                                <div class="px-4 pb-3 flex justify-end">
                                    <button
                                        type="button"
                                        class=format!("{BAR_BTN} text-xs")
                                        aria-label=format!("Practise the words with {c}")
                                        on:click=move |_| practise(c, list.get_value())
                                    >
                                        <Icon name=IconName::GraduationCap class="w-3.5 h-3.5" />
                                        "Practise"
                                    </button>
                                </div>
                            }
                                .into_any()
                        })
                    };
                    let id = match key {
                        GroupKey::Kanji(c) => Some(group_id(c)),
                        _ => None,
                    };
                    view! {
                        <section id=id class="scroll-mt-24 rounded-2xl border border-zinc-200/80 dark:border-dim-800 bg-white dark:bg-dim-900">
                            <button
                                type="button"
                                class="w-full flex items-start gap-4 p-4 text-left"
                                aria-expanded=move || is_open.get().to_string()
                                on:click=move |_| {
                                    open.update(|o| {
                                        if !o.remove(&key) {
                                            o.insert(key);
                                        }
                                    })
                                }
                            >
                                <span
                                    class=format!(
                                        "shrink-0 w-12 text-center font-jp text-4xl leading-tight {}",
                                        if matches!(key, GroupKey::Kanji(_)) { "text-zinc-900 dark:text-white" } else { "text-zinc-300 dark:text-dim-600" },
                                    )
                                    aria-hidden=(!matches!(key, GroupKey::Kanji(_))).to_string()
                                    lang="ja"
                                >
                                    {mark}
                                </span>
                                <span class="min-w-0 flex-1 space-y-1">
                                    <span class="flex items-baseline justify-between gap-2">
                                        <span class="text-sm font-semibold text-zinc-900 dark:text-white">{title}</span>
                                        <span class="shrink-0 text-xs text-zinc-500 dark:text-dim-400">{count}</span>
                                    </span>
                                    <span class="flex flex-wrap items-end gap-x-3 gap-y-1 text-base text-zinc-700 dark:text-dim-200">{line}</span>
                                </span>
                                <span class=move || format!("shrink-0 mt-1 text-zinc-400 transition-transform {}", if is_open.get() { "rotate-90" } else { "" })>
                                    <Icon name=IconName::ChevronRight class="w-4 h-4" />
                                </span>
                            </button>
                            {practise_button}
                            <Show when=move || is_open.get()>
                                <div class="px-4 pb-4">
                                    <WordGrid words=Signal::derive(move || list.get_value()) picked pick_note on_edit />
                                </div>
                            </Show>
                        </section>
                    }
                        .into_any()
                }
            </For>
        </div>
        </div>
    }
        .into_any()
}
