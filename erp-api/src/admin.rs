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
    journal,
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
    let role = crate::modules::staff::role_label(body.role);
    journal::trace(&state, &me, &client, "user_created", format!("{full_name} ({email}) — rôle : {role}")).await;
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

/// The account an administrator acted on, as written in the journal.
fn concerned(user: &users::User) -> String {
    format!("{} ({})", user.full_name, user.email)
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
    journal::trace(&state, &me, &client, "invite_resent", concerned(&user)).await;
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
    journal::trace(&state, &me, &client, "user_disabled", concerned(&user)).await;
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
    journal::trace(&state, &me, &client, "user_enabled", concerned(&user)).await;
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
    journal::trace(&state, &me, &client, "user_unlocked", concerned(&user)).await;
    Ok(StatusCode::NO_CONTENT)
}

/// What an account left that must be kept: someone with any of these is disabled, not deleted.
pub(crate) async fn traces(conn: &mut sqlx::PgConnection, id: Uuid) -> AppResult<Vec<(String, i64)>> {
    let (parapheur, orders, documents, letters, sales): (i64, i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM signature_requests WHERE requested_by = $1 OR signer_id = $1),
                (SELECT count(*) FROM expense_orders WHERE created_by = $1 OR advanced_by = $1),
                (SELECT count(*) FROM documents WHERE uploaded_by = $1),
                (SELECT count(*) FROM letters WHERE created_by = $1 OR subject_user_id = $1),
                (SELECT count(*) FROM sales_documents WHERE created_by = $1 OR issued_by = $1)",
    )
    .bind(id)
    .fetch_one(conn)
    .await?;
    let kinds = [
        (parapheur, "demande au parapheur", "demandes au parapheur"),
        (orders, "ordre de dépense", "ordres de dépense"),
        (documents, "document", "documents"),
        (letters, "courrier", "courriers"),
        (sales, "pièce de vente", "pièces de vente"),
    ];
    Ok(kinds
        .into_iter()
        .filter(|(n, ..)| *n > 0)
        .map(|(n, one, many)| (format!("{n} {}", if n == 1 { one } else { many }), n))
        .collect())
}

pub async fn user_traces(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    me.require(Role::Admin)?;
    target(&state, id).await?;
    let found = traces(&mut *state.pool.acquire().await?, id).await?;
    let list: Vec<Value> = found.iter().map(|(label, count)| json!({ "label": label, "count": count })).collect();
    Ok(Json(json!({ "traces": list, "deletable": found.is_empty() })))
}

#[derive(Deserialize)]
pub struct DeleteBody {
    #[serde(default)]
    pub full_name: String,
    #[serde(default)]
    pub password: String,
}

/// Deletes an account for good: only one that left nothing to keep, confirmed by its name
/// and the administrator's own password. Its personal data goes with it.
pub async fn delete_user(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(body): Json<DeleteBody>,
) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    if id == me.id {
        return Err(AppError::BadRequest("Vous ne pouvez pas supprimer votre propre compte.".into()));
    }
    let user = target(&state, id).await?;
    if body.full_name.trim() != user.full_name.trim() {
        return Err(AppError::BadRequest("Retapez exactement le nom de la personne.".into()));
    }
    state.limiter.hit("delete_account_password", &me.id.to_string(), 5, std::time::Duration::from_secs(15 * 60)).await?;
    let account = users::find_by_id(&state.pool, me.id).await?.ok_or(AppError::Unauthorized)?;
    if !state.passwords.verify(body.password, account.password_hash).await? {
        audit(&state.pool, Some(me.id), Some(&me.email), "delete_password_failed", &client, Some(&user.email)).await?;
        return Err(AppError::BadRequest("Le mot de passe de votre compte est incorrect.".into()));
    }
    state.limiter.clear("delete_account_password", &me.id.to_string()).await?;
    // The account row stays locked until the end: a document written meanwhile by this
    // person waits, then either shows up below or fails cleanly once the account is gone.
    let mut tx = state.pool.begin().await?;
    sqlx::query("SELECT id FROM users WHERE id = $1 FOR UPDATE").bind(id).execute(&mut *tx).await?;
    let found = traces(&mut tx, id).await?;
    if !found.is_empty() {
        let labels: Vec<&str> = found.iter().map(|(l, _)| l.as_str()).collect();
        return Err(AppError::Conflict(format!(
            "Ce compte a laissé des traces à conserver : {}. Désactivez-le plutôt.",
            labels.join(", ")
        )));
    }
    // Sick notes and other leave attachments are files: they go with the requests.
    let leaves: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM leave_requests WHERE user_id = $1").bind(id).fetch_all(&mut *tx).await?;
    sqlx::query("UPDATE users SET created_by = NULL WHERE created_by = $1").bind(id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM users WHERE id = $1").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    for leave in leaves {
        let _ = tokio::fs::remove_file(state.config.documents_dir.join("conges").join(leave.to_string())).await;
    }
    let vault = state.config.documents_dir.join("vault").join(id.to_string());
    if let Err(e) = tokio::fs::remove_dir_all(&vault).await
        && e.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(error = %e, "deleted account: vault files left behind");
    }
    journal::trace(&state, &me, &client, "user_deleted", concerned(&user)).await;
    Ok(StatusCode::NO_CONTENT)
}
