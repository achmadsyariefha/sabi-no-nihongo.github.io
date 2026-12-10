//! Register, log in, the signed-in user's profile, and account controls:
//! change password, sign out everywhere, delete account.

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::auth::{self, AuthUser};
use crate::db::{self, USER_COLUMNS, User};
use crate::error::{AppError, ApiResult, Body};
use crate::AppState;

#[derive(Deserialize)]
pub struct Credentials {
    email: String,
    password: String,
    name: Option<String>,
}

fn clean_email(email: &str) -> ApiResult<String> {
    let email = email.trim().to_lowercase();
    let valid = email.len() <= 254
        && email.split_once('@').is_some_and(|(user, domain)| !user.is_empty() && domain.contains('.') && !domain.starts_with('.'));
    if valid { Ok(email) } else { Err(AppError::bad_request("Invalid email address")) }
}

fn check_password(password: &str) -> ApiResult<()> {
    match password.chars().count() {
        0..8 => Err(AppError::bad_request("Password must be at least 8 characters long")),
        8..=128 => Ok(()),
        _ => Err(AppError::bad_request("Password must be at most 128 characters long")),
    }
}

fn clean_name(name: Option<String>) -> ApiResult<Option<String>> {
    let name = name.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
    if name.as_ref().is_some_and(|n| n.chars().count() > 100) {
        return Err(AppError::bad_request("Name must be at most 100 characters long"));
    }
    Ok(name)
}

pub async fn register(State(state): State<AppState>, Body(input): Body<Credentials>) -> ApiResult<(StatusCode, Json<Value>)> {
    let email = clean_email(&input.email)?;
    check_password(&input.password)?;
    let name = clean_name(input.name)?;
    let hash = auth::hash_password(input.password).await?;

    let sql = format!(
        "INSERT INTO users (id, email, password_hash, name) VALUES ($1, $2, $3, $4)
         ON CONFLICT (email) DO NOTHING RETURNING {USER_COLUMNS}"
    );
    let user = sqlx::query_as::<_, User>(&sql)
        .bind(Uuid::new_v4())
        .bind(&email)
        .bind(hash)
        .bind(name)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::conflict("Email already exists"))?;
    let token = auth::sign_token(&state.keys, user.id, 0)?;
    Ok((StatusCode::CREATED, Json(json!({ "user": user, "token": token }))))
}

pub async fn login(State(state): State<AppState>, Body(input): Body<Credentials>) -> ApiResult<Json<Value>> {
    let email = input.email.trim().to_lowercase();
    let found: Option<(Uuid, String, i32)> =
        sqlx::query_as("SELECT id, password_hash, token_version FROM users WHERE email = $1")
            .bind(&email)
            .fetch_optional(&state.pool)
            .await?;
    let (id, hash, version) = found.map_or((None, None, 0), |(id, hash, version)| (Some(id), Some(hash), version));
    if !auth::verify_password(input.password, hash).await {
        return Err(AppError::unauthorized("Invalid email or password"));
    }
    let id = id.ok_or_else(AppError::internal)?;
    let user = db::find_user(&mut *state.pool.acquire().await?, id).await?;
    let token = auth::sign_token(&state.keys, user.id, version)?;
    Ok(Json(json!({ "user": user, "token": token })))
}

pub async fn me(State(state): State<AppState>, AuthUser(id): AuthUser) -> ApiResult<Json<User>> {
    Ok(Json(db::find_user(&mut *state.pool.acquire().await?, id).await?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileUpdate {
    name: Option<String>,
    /// Daily goal; 0 means no goal.
    daily_target_limit: Option<i32>,
}

pub async fn update_me(
    State(state): State<AppState>,
    AuthUser(id): AuthUser,
    Body(input): Body<ProfileUpdate>,
) -> ApiResult<Json<User>> {
    if input.daily_target_limit.is_some_and(|n| !(0..=100).contains(&n)) {
        return Err(AppError::bad_request("dailyTargetLimit must be between 0 and 100"));
    }
    let name = clean_name(input.name.clone())?;
    let sql = format!(
        "UPDATE users SET
             name = CASE WHEN $2 THEN $3 ELSE name END,
             daily_limit = COALESCE($4, daily_limit),
             updated_at = now()
         WHERE id = $1 RETURNING {USER_COLUMNS}"
    );
    let user = sqlx::query_as::<_, User>(&sql)
        .bind(id)
        .bind(input.name.is_some())
        .bind(name)
        .bind(input.daily_target_limit)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::not_found("User not found"))?;
    Ok(Json(user))
}

/// Checks the signed-in user's password before an account change.
async fn confirm_password(state: &AppState, id: Uuid, password: String) -> ApiResult<()> {
    let hash: Option<String> =
        sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1").bind(id).fetch_optional(&state.pool).await?;
    if hash.is_none() {
        return Err(AppError::unauthorized("Invalid or expired token"));
    }
    if auth::verify_password(password, hash).await {
        Ok(())
    } else {
        Err(AppError::forbidden("That password isn't right"))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PasswordChange {
    current_password: String,
    new_password: String,
}

/// Sets a new password and ends every other session. Answers with a fresh
/// token so the device that asked stays signed in.
pub async fn change_password(
    State(state): State<AppState>,
    AuthUser(id): AuthUser,
    Body(input): Body<PasswordChange>,
) -> ApiResult<Json<Value>> {
    check_password(&input.new_password)?;
    confirm_password(&state, id, input.current_password).await?;
    let hash = auth::hash_password(input.new_password).await?;
    let version: i32 = sqlx::query_scalar(
        "UPDATE users SET password_hash = $2, token_version = token_version + 1, updated_at = now()
         WHERE id = $1 RETURNING token_version",
    )
    .bind(id)
    .bind(hash)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::unauthorized("Invalid or expired token"))?;
    let user = db::find_user(&mut *state.pool.acquire().await?, id).await?;
    let token = auth::sign_token(&state.keys, id, version)?;
    Ok(Json(json!({ "user": user, "token": token })))
}

/// Ends every session of this user, including the one that asked.
pub async fn sign_out_everywhere(State(state): State<AppState>, AuthUser(id): AuthUser) -> ApiResult<StatusCode> {
    sqlx::query("UPDATE users SET token_version = token_version + 1, updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct DeleteAccount {
    password: String,
}

/// Deletes the account and, through `ON DELETE CASCADE`, every word, SM-2
/// card, review session and review log stored for it.
pub async fn delete_account(
    State(state): State<AppState>,
    AuthUser(id): AuthUser,
    Body(input): Body<DeleteAccount>,
) -> ApiResult<StatusCode> {
    confirm_password(&state, id, input.password).await?;
    sqlx::query("DELETE FROM users WHERE id = $1").bind(id).execute(&state.pool).await?;
    tracing::info!("deleted account {id}");
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_email_and_password() {
        assert_eq!(clean_email("  Me@Example.COM ").unwrap(), "me@example.com");
        for bad in ["", "me", "@example.com", "me@example", "me@.com"] {
            assert!(clean_email(bad).is_err(), "{bad}");
        }
        assert!(check_password("short").is_err());
        assert!(check_password("long enough").is_ok());
        assert!(check_password(&"x".repeat(129)).is_err());
    }
}
