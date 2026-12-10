//! Account management. Only an administrator creates accounts: there is no sign-up.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    auth::{CurrentUser, handlers::issue_password_token, session},
    error::{AppError, AppResult},
    mail::templates,
    security::client::Client,
    state::AppState,
    users::{self, Role, audit, looks_like_email, normalize_email},
};

#[derive(Serialize, FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    pub role: String,
    pub is_active: bool,
    pub has_password: bool,
    #[serde(with = "time::serde::rfc3339::option")]
    pub locked_until: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_login_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

pub async fn list_users(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    me.require(Role::Admin)?;
    let rows: Vec<UserRow> = sqlx::query_as(
        "SELECT id, email, full_name, role, is_active, password_hash IS NOT NULL AS has_password,
                CASE WHEN locked_until > now() THEN locked_until END AS locked_until, last_login_at, created_at
         FROM users ORDER BY full_name",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({ "users": rows })))
}

#[derive(Deserialize)]
pub struct CreateUserBody {
    pub email: String,
    pub full_name: String,
    pub role: Role,
}

/// Creates an account without a password and emails an invitation link.
pub async fn create_user(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Json(body): Json<CreateUserBody>,
) -> AppResult<(StatusCode, Json<Value>)> {
    me.require(Role::Admin)?;
    let email = normalize_email(&body.email);
    let full_name = body.full_name.trim().to_owned();
    if !looks_like_email(&email) {
        return Err(AppError::BadRequest("Adresse email invalide.".into()));
    }
    if full_name.is_empty() || full_name.chars().count() > 120 {
        return Err(AppError::BadRequest("Le nom complet est requis (120 caractères au plus).".into()));
    }
    let id = create_account(&state, &email, &full_name, body.role, Some(me.id)).await?;
    let link = issue_password_token(&state, id, "invite").await?;
    state.mailer.send(templates::invitation(&email, &full_name, &link, state.config.invite_ttl.as_secs() / 3600));
    audit(&state.pool, Some(id), Some(&email), "user_created", &client, Some(&format!("by {} as {}", me.email, body.role.as_str()))).await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

/// Inserts the account. Also used by the `create-admin` command.
pub async fn create_account(
    state: &AppState,
    email: &str,
    full_name: &str,
    role: Role,
    created_by: Option<Uuid>,
) -> AppResult<Uuid> {
    let id = Uuid::new_v4();
    let r = sqlx::query("INSERT INTO users (id, email, full_name, role, created_by) VALUES ($1, $2, $3, $4, $5)")
        .bind(id)
        .bind(email)
        .bind(full_name)
        .bind(role.as_str())
        .bind(created_by)
        .execute(&state.pool)
        .await;
    match r {
        Ok(_) => Ok(id),
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            Err(AppError::Conflict("Un compte existe déjà avec cette adresse email.".into()))
        }
        Err(e) => Err(e.into()),
    }
}

async fn target(state: &AppState, id: Uuid) -> AppResult<users::User> {
    users::find_by_id(&state.pool, id).await?.ok_or(AppError::NotFound)
}

/// Sends a new invitation (or a reset link if the person already has a password).
pub async fn resend_invite(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    let user = target(&state, id).await?;
    if !user.is_active {
        return Err(AppError::BadRequest("Ce compte est désactivé.".into()));
    }
    if user.password_hash.is_some() {
        let link = issue_password_token(&state, id, "reset").await?;
        state.mailer.send(templates::reset(&user.email, &user.full_name, &link, state.config.reset_ttl.as_secs() / 60));
    } else {
        let link = issue_password_token(&state, id, "invite").await?;
        state.mailer.send(templates::invitation(&user.email, &user.full_name, &link, state.config.invite_ttl.as_secs() / 3600));
    }
    audit(&state.pool, Some(id), Some(&user.email), "invite_resent", &client, Some(&me.email)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Disables an account and closes all its sessions immediately.
pub async fn disable_user(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    if id == me.id {
        return Err(AppError::BadRequest("Vous ne pouvez pas désactiver votre propre compte.".into()));
    }
    let user = target(&state, id).await?;
    sqlx::query("UPDATE users SET is_active = false, updated_at = now() WHERE id = $1").bind(id).execute(&state.pool).await?;
    sqlx::query("UPDATE password_tokens SET used_at = now() WHERE user_id = $1 AND used_at IS NULL").bind(id).execute(&state.pool).await?;
    session::revoke_all(&state, id, None).await?;
    audit(&state.pool, Some(id), Some(&user.email), "user_disabled", &client, Some(&me.email)).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn enable_user(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    let user = target(&state, id).await?;
    sqlx::query("UPDATE users SET is_active = true, updated_at = now() WHERE id = $1").bind(id).execute(&state.pool).await?;
    audit(&state.pool, Some(id), Some(&user.email), "user_enabled", &client, Some(&me.email)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Lifts a lockout before it expires.
pub async fn unlock_user(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    let user = target(&state, id).await?;
    sqlx::query("UPDATE users SET failed_logins = 0, lock_level = 0, locked_until = NULL, updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;
    state.limiter.clear("login_fail_account", &normalize_email(&user.email)).await?;
    audit(&state.pool, Some(id), Some(&user.email), "user_unlocked", &client, Some(&me.email)).await?;
    Ok(StatusCode::NO_CONTENT)
}
