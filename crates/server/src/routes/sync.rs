//! Two-way sync for the web app (see `sabi_core::sync`).
//!
//! Applies the client's changes (newest wins), then returns everything that
//! changed since the client's cursor plus the current server copy of every
//! word and card the client sent, so the client always ends up agreeing.
//! Review answers are only added; the client gets the ones it didn't send.
//! Kanji cards (Phase 21) work like word cards, keyed by the kanji, and so
//! do word form cards (Phase 42), keyed by word id and form.
//! Shared settings (Phase 39) are one copy per user; the later change wins.

use std::collections::{BTreeMap, BTreeSet};

use axum::extract::State;
use axum::Json;
use sabi_core::sync::{SyncRequest, SyncResponse};
use serde_json::Value;

use crate::auth::AuthUser;
use crate::db::{self, CARD_COLUMNS, CardRow, ENTRY_COLUMNS, EntryRow, FORM_COLUMNS, HISTORY_COLUMNS, HistoryRow, KANJI_COLUMNS, now_ms};
use crate::error::{AppError, ApiResult, Body};
use crate::AppState;

const MAX_ITEMS: usize = 10_000;
/// Longest word id accepted in an answer.
const MAX_ID: usize = 200;
/// Largest settings copy accepted, as JSON.
const MAX_SETTINGS: usize = 8 * 1024;

/// The request with each word checked by the import rules, so one bad word
/// can't be stored.
struct Incoming {
    req: SyncRequest,
}

fn parse(raw: Value) -> ApiResult<Incoming> {
    let mut raw = raw;
    let entries = raw.as_object_mut().and_then(|o| o.remove("entries")).unwrap_or(Value::Array(Vec::new()));
    let mut req: SyncRequest = serde_json::from_value(raw).map_err(|e| AppError::bad_request(format!("Invalid sync request: {e}")))?;
    let Value::Array(items) = entries else {
        return Err(AppError::bad_request("entries must be a list"));
    };
    if items.len() > MAX_ITEMS
        || req.deleted.len() > MAX_ITEMS
        || req.srs.len() > MAX_ITEMS
        || req.history.len() > MAX_ITEMS
        || req.kanji_srs.len() > MAX_ITEMS
        || req.form_srs.len() > MAX_ITEMS
    {
        return Err(AppError::bad_request("Too many changes in one sync"));
    }
    if req.history.iter().any(|e| e.at <= 0 || e.id.is_empty() || e.id.len() > MAX_ID) {
        return Err(AppError::bad_request("Invalid review answer"));
    }
    let one_kanji = |k: &str| {
        let mut chars = k.chars();
        chars.next().is_some_and(sabi_core::kanji::is_kanji) && chars.next().is_none()
    };
    if req.kanji_srs.keys().any(|k| !one_kanji(k)) || req.kanji_srs.values().any(|c| !c.ease.is_finite()) {
        return Err(AppError::bad_request("Invalid kanji card"));
    }
    if req.form_srs.keys().any(|k| sabi_core::form_cards::parse_key(k).is_none()) || req.form_srs.values().any(|c| !c.ease.is_finite()) {
        return Err(AppError::bad_request("Invalid word form card"));
    }
    if let Some(copy) = &req.settings
        && (copy.updated_at <= 0 || !copy.settings.is_object() || copy.settings.to_string().len() > MAX_SETTINGS)
    {
        return Err(AppError::bad_request("Invalid settings"));
    }
    let now = now_ms();
    req.entries = items.into_iter().map(|v| db::clean_entry(v, now)).collect::<ApiResult<_>>()?;
    Ok(Incoming { req })
}

pub async fn sync(State(state): State<AppState>, AuthUser(user): AuthUser, Body(raw): Body<Value>) -> ApiResult<Json<SyncResponse>> {
    let Incoming { req } = parse(raw)?;
    let mut tx = state.pool.begin().await?;

    for e in &req.entries {
        db::upsert_entry(&mut tx, user, e).await?;
    }
    for d in &req.deleted {
        db::delete_entry(&mut tx, user, &d.id, d.deleted_at).await?;
    }
    for (id, card) in &req.srs {
        db::upsert_card(&mut tx, user, id, card).await?;
    }
    db::add_history(&mut tx, user, &req.history).await?;
    for (k, card) in &req.kanji_srs {
        db::upsert_kanji_card(&mut tx, user, k, card).await?;
    }
    for (k, card) in &req.form_srs {
        db::upsert_form_card(&mut tx, user, k, card).await?;
    }
    if let Some(copy) = &req.settings {
        db::upsert_settings(&mut tx, user, copy).await?;
    }

    let touched: Vec<String> = req.entries.iter().map(|e| e.id.clone()).chain(req.deleted.iter().map(|d| d.id.clone())).collect();
    let sql = format!("SELECT {ENTRY_COLUMNS} FROM daily_entries WHERE user_id = $1 AND (change_seq > $2 OR id = ANY($3))");
    let rows = sqlx::query_as::<_, EntryRow>(&sql).bind(user).bind(req.cursor).bind(&touched).fetch_all(&mut *tx).await?;
    let deleted = rows.iter().filter(|r| r.deleted).map(EntryRow::tombstone).collect();
    let entries = db::live(rows)?;

    let sent_cards: Vec<String> = req.srs.keys().cloned().collect();
    let sql = format!("SELECT {CARD_COLUMNS} FROM card_reviews WHERE user_id = $1 AND (change_seq > $2 OR entry_id = ANY($3))");
    let cards = sqlx::query_as::<_, CardRow>(&sql).bind(user).bind(req.cursor).bind(&sent_cards).fetch_all(&mut *tx).await?;
    let srs: BTreeMap<_, _> = cards.into_iter().map(CardRow::into_card).collect();

    let sent: BTreeSet<(i64, &str)> = req.history.iter().map(|e| (e.at, e.id.as_str())).collect();
    let sql = format!("SELECT {HISTORY_COLUMNS} FROM review_history WHERE user_id = $1 AND change_seq > $2 ORDER BY at");
    let rows = sqlx::query_as::<_, HistoryRow>(&sql).bind(user).bind(req.cursor).fetch_all(&mut *tx).await?;
    let history = rows.into_iter().filter(|r| !sent.contains(&(r.at, r.entry_id.as_str()))).map(HistoryRow::into_event).collect();

    let sent_kanji: Vec<String> = req.kanji_srs.keys().cloned().collect();
    let sql = format!("SELECT {KANJI_COLUMNS} FROM kanji_reviews WHERE user_id = $1 AND (change_seq > $2 OR kanji = ANY($3))");
    let rows = sqlx::query_as::<_, CardRow>(&sql).bind(user).bind(req.cursor).bind(&sent_kanji).fetch_all(&mut *tx).await?;
    let kanji_srs: BTreeMap<_, _> = rows.into_iter().map(CardRow::into_card).collect();

    let sent_forms: Vec<String> = req.form_srs.keys().cloned().collect();
    let sql = format!("SELECT {FORM_COLUMNS} FROM form_reviews WHERE user_id = $1 AND (change_seq > $2 OR card = ANY($3))");
    let rows = sqlx::query_as::<_, CardRow>(&sql).bind(user).bind(req.cursor).bind(&sent_forms).fetch_all(&mut *tx).await?;
    let form_srs: BTreeMap<_, _> = rows.into_iter().map(CardRow::into_card).collect();

    let settings = db::settings_since(&mut tx, user, req.cursor, req.settings.is_some()).await?;

    let cursor = db::cursor(&mut tx, user).await?;
    tx.commit().await?;
    Ok(Json(SyncResponse { cursor, entries, deleted, srs, history, kanji_srs, form_srs, settings }))
}
