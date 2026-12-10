//! Account controls for a signed-in user: change password, sign out on every
//! device, delete the account. Shown folded under the sync status.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::components::sync_panel::{BTN, INPUT, LABEL};
use crate::state::use_app_state;

const SECTION: &str = "space-y-2 pt-3 border-t border-zinc-200 dark:border-dim-700";
const HEADING: &str = "text-xs font-semibold text-zinc-800 dark:text-dim-100";
const HINT: &str = "text-[11px] text-zinc-500 dark:text-dim-400";
const ERROR: &str = "text-xs text-sakura-600 dark:text-sakura-400";
const OUTLINE: &str =
    "border border-zinc-300 dark:border-dim-700 text-zinc-700 dark:text-dim-200 hover:bg-zinc-50 dark:hover:bg-dim-800";
const SOLID: &str = "bg-zinc-900 dark:bg-white text-white dark:text-dim-900 hover:opacity-90";
const DANGER: &str = "bg-rose-600 text-white hover:bg-rose-700";
const DANGER_OUTLINE: &str =
    "border border-rose-300 dark:border-rose-900 text-rose-700 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950";

/// Shortest password the server accepts.
const MIN_PASSWORD: usize = 8;

fn new_password_problem(password: &str) -> Option<&'static str> {
    match password.chars().count() {
        0 => Some("Enter a new password."),
        n if n < MIN_PASSWORD => Some("The new password must be at least 8 characters long."),
        n if n > 128 => Some("The new password must be at most 128 characters long."),
        _ => None,
    }
}

#[component]
pub fn AccountControls(email: String) -> impl IntoView {
    let state = use_app_state();
    let busy = RwSignal::new(false);

    // Change password.
    let current = RwSignal::new(String::new());
    let new = RwSignal::new(String::new());
    let pw_error = RwSignal::new(None::<String>);
    let pw_done = RwSignal::new(false);
    let change_password = move |ev: SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        pw_done.set(false);
        let (cur, next) = (current.get_untracked(), new.get_untracked());
        if cur.is_empty() {
            pw_error.set(Some("Enter your current password.".into()));
            return;
        }
        if let Some(problem) = new_password_problem(&next) {
            pw_error.set(Some(problem.into()));
            return;
        }
        busy.set(true);
        pw_error.set(None);
        spawn_local(async move {
            let result = state.change_password(&cur, &next).await;
            busy.set(false);
            match result {
                Ok(()) => {
                    current.set(String::new());
                    new.set(String::new());
                    pw_done.set(true);
                }
                Err(msg) => pw_error.set(Some(msg)),
            }
        });
    };

    // Sign out everywhere.
    let confirm_all = RwSignal::new(false);
    let all_error = RwSignal::new(None::<String>);
    let sign_out_all = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        all_error.set(None);
        spawn_local(async move {
            let result = state.sign_out_everywhere().await;
            busy.set(false);
            if let Err(msg) = result {
                all_error.set(Some(msg));
            }
        });
    };

    // Delete account.
    let delete_password = RwSignal::new(String::new());
    let confirm_delete = RwSignal::new(false);
    let delete_error = RwSignal::new(None::<String>);
    let ask_delete = move |ev: SubmitEvent| {
        ev.prevent_default();
        if delete_password.with_untracked(String::is_empty) {
            delete_error.set(Some("Enter your password to delete the account.".into()));
            return;
        }
        delete_error.set(None);
        confirm_delete.set(true);
    };
    let delete = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        delete_error.set(None);
        spawn_local(async move {
            let result = state.delete_account(&delete_password.get_untracked()).await;
            busy.set(false);
            if let Err(msg) = result {
                confirm_delete.set(false);
                delete_error.set(Some(msg));
            }
        });
    };

    view! {
        <details class="group text-left">
            <summary class="cursor-pointer select-none text-xs font-semibold text-zinc-600 dark:text-dim-300 hover:text-zinc-900 dark:hover:text-dim-100">
                "Account settings"
            </summary>
            <div class="mt-3 space-y-4">
                // A username field lets password managers file the new password
                // under the right account.
                <form class=SECTION on:submit=change_password>
                    <h3 class=HEADING>"Change password"</h3>
                    <input type="email" autocomplete="username" value=email.clone() class="hidden" tabindex="-1" aria-hidden="true" readonly />
                    <div class="grid sm:grid-cols-2 gap-3">
                        <div>
                            <label for="account-current-password" class=LABEL>"Current password"</label>
                            <input
                                id="account-current-password"
                                type="password"
                                autocomplete="current-password"
                                class=INPUT
                                prop:value=move || current.get()
                                on:input=move |ev| current.set(event_target_value(&ev))
                            />
                        </div>
                        <div>
                            <label for="account-new-password" class=LABEL>"New password"</label>
                            <input
                                id="account-new-password"
                                type="password"
                                autocomplete="new-password"
                                minlength="8"
                                maxlength="128"
                                class=INPUT
                                prop:value=move || new.get()
                                on:input=move |ev| new.set(event_target_value(&ev))
                            />
                        </div>
                    </div>
                    <p class=HINT>"At least 8 characters. Your other devices will be signed out; this one stays signed in."</p>
                    <div class="flex flex-wrap items-center justify-end gap-2">
                        <p class=format!("mr-auto {ERROR}") role="alert">{move || pw_error.get()}</p>
                        <Show when=move || pw_done.get()>
                            <p class="mr-auto text-xs text-emerald-700 dark:text-emerald-400" role="status">
                                "Password changed. Other devices have been signed out."
                            </p>
                        </Show>
                        <button type="submit" class=format!("{BTN} {SOLID}") disabled=move || busy.get()>
                            "Change password"
                        </button>
                    </div>
                </form>

                <div class=SECTION>
                    <h3 class=HEADING>"Sign out on all devices"</h3>
                    <p class=HINT>
                        "Signs out every phone and browser using this account, this one included. "
                        "Words stay on each device and on the server; sign in again to keep syncing."
                    </p>
                    <div class="flex flex-wrap items-center justify-end gap-2">
                        <p class=format!("mr-auto {ERROR}") role="alert">{move || all_error.get()}</p>
                        <Show
                            when=move || confirm_all.get()
                            fallback=move || {
                                view! {
                                    <button
                                        type="button"
                                        class=format!("{BTN} {OUTLINE}")
                                        disabled=move || busy.get()
                                        on:click=move |_| confirm_all.set(true)
                                    >
                                        "Sign out everywhere"
                                    </button>
                                }
                            }
                        >
                            <span class="text-xs text-zinc-700 dark:text-dim-200">"Sign out all devices?"</span>
                            <button
                                type="button"
                                class=format!("{BTN} {OUTLINE}")
                                disabled=move || busy.get()
                                on:click=move |_| confirm_all.set(false)
                            >
                                "Cancel"
                            </button>
                            <button type="button" class=format!("{BTN} {SOLID}") disabled=move || busy.get() on:click=sign_out_all>
                                "Yes, sign out all"
                            </button>
                        </Show>
                    </div>
                </div>

                <form class=SECTION on:submit=ask_delete>
                    <h3 class="text-xs font-semibold text-rose-700 dark:text-rose-400">"Delete account"</h3>
                    <p class=HINT>
                        "Permanently deletes this account and every word and review stored for it on the server. "
                        "Words in this browser stay, and other devices keep their copies but stop syncing. "
                        "This can't be undone."
                    </p>
                    <input type="email" autocomplete="username" value=email.clone() class="hidden" tabindex="-1" aria-hidden="true" readonly />
                    <div class="sm:w-1/2">
                        <label for="account-delete-password" class=LABEL>"Password"</label>
                        <input
                            id="account-delete-password"
                            type="password"
                            autocomplete="current-password"
                            class=INPUT
                            prop:value=move || delete_password.get()
                            on:input=move |ev| {
                                delete_password.set(event_target_value(&ev));
                                confirm_delete.set(false);
                            }
                        />
                    </div>
                    <div class="flex flex-wrap items-center justify-end gap-2">
                        <p class=format!("mr-auto {ERROR}") role="alert">{move || delete_error.get()}</p>
                        <Show
                            when=move || confirm_delete.get()
                            fallback=move || {
                                view! {
                                    <button type="submit" class=format!("{BTN} {DANGER_OUTLINE}") disabled=move || busy.get()>
                                        "Delete account…"
                                    </button>
                                }
                            }
                        >
                            <span class="text-xs text-zinc-700 dark:text-dim-200">
                                "Delete " <b>{email.clone()}</b> " for good?"
                            </span>
                            <button
                                type="button"
                                class=format!("{BTN} {OUTLINE}")
                                disabled=move || busy.get()
                                on:click=move |_| confirm_delete.set(false)
                            >
                                "Cancel"
                            </button>
                            <button type="button" class=format!("{BTN} {DANGER}") disabled=move || busy.get() on:click=delete>
                                {move || if busy.get() { "Deleting…" } else { "Yes, delete account" }}
                            </button>
                        </Show>
                    </div>
                </form>
            </div>
        </details>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_new_passwords_like_the_server() {
        assert!(new_password_problem("").is_some());
        assert!(new_password_problem("1234567").is_some());
        assert_eq!(new_password_problem("12345678"), None);
        assert_eq!(new_password_problem("ひらがなのパスワード"), None, "counts characters, not bytes");
        assert!(new_password_problem(&"x".repeat(129)).is_some());
    }
}
