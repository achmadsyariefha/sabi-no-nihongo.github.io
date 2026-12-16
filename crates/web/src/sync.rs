//! Optional sync with a Sabi no Nihongo server.
//!
//! Signed out (the default), nothing here runs and the app is local-only.
//! Signed in, changes are sent about two seconds after you make them, and the
//! app also checks for changes from other devices on start, when the window
//! gets focus, when the network comes back, and every five minutes.

use std::time::Duration;

use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use sabi_core::sync::{self, SyncResponse, SyncState};
use serde::{Deserialize, Serialize};

use crate::services::api::{self, ApiError};
use crate::services::{clock, storage};
use crate::state::AppState;

const ACCOUNT_KEY: &str = "sabi.account.v1";
const SYNC_KEY: &str = "sabi.sync.v1";
const SERVER_KEY: &str = "sabi.syncServer.v1";
const DEBOUNCE: Duration = Duration::from_millis(2000);
const POLL: Duration = Duration::from_secs(5 * 60);
const ENDED: &str = "You've been signed out on this device (the password was changed or all devices were signed out). Sign in again to keep syncing.";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub server: String,
    pub email: String,
    pub token: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SyncStatus {
    Idle,
    Syncing,
    /// Last successful sync, in ms.
    Synced(i64),
    Failed(String),
    /// Signed out on purpose, with a note on what happened.
    SignedOut(String),
}

#[derive(Clone, Copy)]
pub struct SyncSignals {
    pub account: RwSignal<Option<Account>>,
    /// Last server address used, to prefill the sign-in form.
    pub server: RwSignal<String>,
    pub status: RwSignal<SyncStatus>,
    state: RwSignal<SyncState>,
    running: RwSignal<bool>,
    again: RwSignal<bool>,
    generation: StoredValue<u64>,
}

impl SyncSignals {
    pub fn load() -> Self {
        let account = RwSignal::new(storage::load::<Option<Account>>(ACCOUNT_KEY));
        let state = RwSignal::new(storage::load::<SyncState>(SYNC_KEY));
        let saved_server = storage::load::<String>(SERVER_KEY);
        let server = RwSignal::new(if saved_server.is_empty() {
            option_env!("SABI_API_URL").unwrap_or_default().to_owned()
        } else {
            saved_server
        });
        Effect::new(move |_| account.with(|a| storage::save(ACCOUNT_KEY, a)));
        Effect::new(move |_| state.with(|s| storage::save(SYNC_KEY, s)));
        Effect::new(move |_| server.with(|s| storage::save(SERVER_KEY, s)));
        Self {
            account,
            server,
            status: RwSignal::new(SyncStatus::Idle),
            state,
            running: RwSignal::new(false),
            again: RwSignal::new(false),
            generation: StoredValue::new(0),
        }
    }
}

#[derive(Deserialize)]
struct AuthReply {
    token: String,
    user: AuthUser,
}

#[derive(Deserialize)]
struct AuthUser {
    email: String,
}

impl AppState {
    /// Starts automatic syncing. Call once at startup.
    pub fn start_sync(self) {
        let s = self.sync;
        // Send local changes shortly after they happen (debounced).
        Effect::new(move |_| {
            self.entries.track();
            self.srs.track();
            self.history.track();
            self.kanji_srs.track();
            self.form_srs.track();
            self.settings.track();
            s.account.track();
            let ticket = s.generation.get_value() + 1;
            s.generation.set_value(ticket);
            set_timeout(
                move || {
                    if s.generation.get_value() == ticket && self.has_unsent_changes() {
                        self.sync_now();
                    }
                },
                DEBOUNCE,
            );
        });
        // Pull changes from other devices.
        self.sync_now();
        set_interval(move || self.sync_now(), POLL);
        let focus = window_event_listener(ev::focus, move |_| self.sync_now());
        let online = window_event_listener(ev::online, move |_| self.sync_now());
        // The app lives as long as the page; keep the listeners.
        std::mem::forget(focus);
        std::mem::forget(online);
    }

    /// Makes the next sync send every answer from `at` on, e.g. answers
    /// restored from a backup that are older than the last one sent. The
    /// server stores each answer once, so ones it has are ignored.
    pub fn resend_answers_from(self, at: i64) {
        self.sync.state.update(|st| st.history_sent = st.history_sent.min(at - 1));
    }

    fn has_unsent_changes(self) -> bool {
        if self.sync.account.with_untracked(Option::is_none) {
            return false;
        }
        let req = self.entries.with_untracked(|list| {
            self.srs.with_untracked(|srs| self.sync.state.with_untracked(|st| sync::outgoing(list, srs, st, 0)))
        });
        let answers = self.history.with_untracked(|h| self.sync.state.with_untracked(|st| h.iter().any(|e| e.at > st.history_sent)));
        let kanji = self.kanji_srs.with_untracked(|k| self.sync.state.with_untracked(|st| !sync::outgoing_kanji(k, st).is_empty()));
        let forms = self.form_srs.with_untracked(|f| self.sync.state.with_untracked(|st| !sync::outgoing_forms(f, st).is_empty()));
        let settings = self.settings.with_untracked(|v| self.sync.state.with_untracked(|st| sync::outgoing_settings(v, st).is_some()));
        answers || kanji || forms || settings || !(req.entries.is_empty() && req.deleted.is_empty() && req.srs.is_empty())
    }

    /// Sends local changes and pulls remote ones. Does nothing when signed out.
    pub fn sync_now(self) {
        let s = self.sync;
        let Some(account) = s.account.get_untracked() else { return };
        if s.running.get_untracked() {
            s.again.set(true);
            return;
        }
        s.running.set(true);
        s.status.set(SyncStatus::Syncing);
        let mut req = self.entries.with_untracked(|list| {
            self.srs.with_untracked(|srs| s.state.with_untracked(|st| sync::outgoing(list, srs, st, clock::now_ms())))
        });
        req.history = self.history.with_untracked(|h| s.state.with_untracked(|st| sync::outgoing_history(h, st)));
        req.kanji_srs = self.kanji_srs.with_untracked(|k| s.state.with_untracked(|st| sync::outgoing_kanji(k, st)));
        req.form_srs = self.form_srs.with_untracked(|f| s.state.with_untracked(|st| sync::outgoing_forms(f, st)));
        req.settings = self.settings.with_untracked(|v| s.state.with_untracked(|st| sync::outgoing_settings(v, st)));

        spawn_local(async move {
            let result: Result<SyncResponse, ApiError> =
                api::call(&account.server, "POST", "/sync", Some(&account.token), Some(&req)).await;
            match result {
                Ok(mut res) => {
                    let mut list = self.entries.get_untracked();
                    let mut srs = self.srs.get_untracked();
                    let before = (list.clone(), srs.clone());
                    let received = std::mem::take(&mut res.history);
                    let received_kanji = std::mem::take(&mut res.kanji_srs);
                    let received_forms = std::mem::take(&mut res.form_srs);
                    let received_settings = res.settings.take();
                    let mut next = s.state.with_untracked(|st| sync::apply(&mut list, &mut srs, st, res));
                    if !received_kanji.is_empty() {
                        let mut kanji = self.kanji_srs.get_untracked();
                        let before = kanji.clone();
                        sync::apply_kanji(&mut kanji, &mut next, received_kanji);
                        if kanji != before {
                            self.kanji_srs.set(kanji);
                        }
                    }
                    if !received_forms.is_empty() {
                        let mut forms = self.form_srs.get_untracked();
                        let before = forms.clone();
                        sync::apply_forms(&mut forms, &mut next, received_forms);
                        if forms != before {
                            self.form_srs.set(forms);
                        }
                    }
                    if received_settings.is_some() {
                        let mut settings = self.settings.get_untracked();
                        let before = settings.clone();
                        sync::apply_settings(&mut settings, &mut next, received_settings);
                        if settings != before {
                            self.settings.set(settings);
                        }
                    }
                    let mut history = self.history.get_untracked();
                    let had = received.len();
                    next.history_sent =
                        s.state.with_untracked(|st| sync::apply_history(&mut history, st, &req.history, received));
                    // Only answers from other devices change the list.
                    if had > 0 {
                        self.history.set(history);
                    }
                    if list != before.0 {
                        self.entries.set(list);
                    }
                    if srs != before.1 {
                        self.srs.set(srs);
                    }
                    s.state.set(next);
                    s.status.set(SyncStatus::Synced(clock::now_ms()));
                }
                Err(e) if e.is_unauthorized() => {
                    // Only if the refused token is still ours: a password
                    // change made meanwhile gave this device a new one.
                    if s.account.with_untracked(|a| a.as_ref().is_some_and(|a| a.token == account.token)) {
                        self.session_ended();
                    } else if s.account.with_untracked(Option::is_some) {
                        s.again.set(true);
                    }
                }
                Err(e) => s.status.set(SyncStatus::Failed(e.message)),
            }
            s.running.set(false);
            if s.again.get_untracked() {
                s.again.set(false);
                self.sync_now();
            }
        });
    }

    /// Signs in (or creates an account) and starts syncing. On the first sync
    /// the words in this browser are added to the account.
    pub async fn sign_in(self, server: &str, email: &str, password: &str, create: bool) -> Result<(), String> {
        let server = api::normalize_server(server).ok_or("Enter the server address.")?;
        let path = if create { "/auth/register" } else { "/auth/login" };
        let body = serde_json::json!({ "email": email.trim(), "password": password });
        let reply: AuthReply = api::call(&server, "POST", path, None, Some(&body)).await.map_err(|e| e.message)?;
        self.sync.server.set(server.clone());
        self.sync.state.set(SyncState::default());
        self.sync.account.set(Some(Account { server, email: reply.user.email, token: reply.token }));
        self.sync_now();
        Ok(())
    }

    /// Stops syncing. Words stay in this browser and on the server.
    pub fn sign_out(self) {
        self.sync.account.set(None);
        self.sync.state.set(SyncState::default());
        self.sync.status.set(SyncStatus::Idle);
    }

    /// The server no longer accepts this device's token: sign out here and
    /// say why.
    fn session_ended(self) {
        self.sign_out();
        self.sync.status.set(SyncStatus::Failed(ENDED.into()));
    }

    /// Turns an error from an account call into a message, signing out here
    /// if the session had already ended.
    fn account_error(self, e: ApiError) -> String {
        if e.is_unauthorized() {
            self.session_ended();
        }
        e.message
    }

    /// Changes the password. This device stays signed in; every other device
    /// is signed out.
    pub async fn change_password(self, current: &str, new: &str) -> Result<(), String> {
        let Some(account) = self.sync.account.get_untracked() else { return Err("You're not signed in.".into()) };
        let body = serde_json::json!({ "currentPassword": current, "newPassword": new });
        let reply: AuthReply = api::call(&account.server, "POST", "/auth/password", Some(&account.token), Some(&body))
            .await
            .map_err(|e| self.account_error(e))?;
        self.sync.account.set(Some(Account { token: reply.token, email: reply.user.email, ..account }));
        Ok(())
    }

    /// Signs out every device, this one included. Words stay everywhere.
    pub async fn sign_out_everywhere(self) -> Result<(), String> {
        let Some(account) = self.sync.account.get_untracked() else { return Err("You're not signed in.".into()) };
        let none: Option<&()> = None;
        api::call::<_, ()>(&account.server, "POST", "/auth/logout-all", Some(&account.token), none)
            .await
            .map_err(|e| self.account_error(e))?;
        self.sign_out();
        self.sync.status.set(SyncStatus::SignedOut(
            "Signed out on every device. Your words are still here and on the server.".into(),
        ));
        Ok(())
    }

    /// Deletes the account and everything stored for it on the server, then
    /// signs out. Words in this browser stay.
    pub async fn delete_account(self, password: &str) -> Result<(), String> {
        let Some(account) = self.sync.account.get_untracked() else { return Err("You're not signed in.".into()) };
        let body = serde_json::json!({ "password": password });
        api::call::<_, ()>(&account.server, "DELETE", "/auth/me", Some(&account.token), Some(&body))
            .await
            .map_err(|e| self.account_error(e))?;
        self.sign_out();
        self.sync.status.set(SyncStatus::SignedOut(
            "Your account and everything stored for it on the server were deleted. Your words are still in this browser.".into(),
        ));
        Ok(())
    }
}
