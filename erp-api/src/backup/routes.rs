//! Administrator's "Sauvegardes" page: state, history, Google Drive connection, manual run.

use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

use super::{connected, drive::Drive, missing, require_configured, seal_token};
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    journal,
    security::{client::Client, crypto::random_token},
    state::AppState,
    users::Role,
};

const SCOPE: &str = "https://www.googleapis.com/auth/drive.file";
const EXPIRED: &str = "Lien de connexion expiré, recommencez.";

fn redirect_uri(state: &AppState) -> String {
    format!("{}/sauvegardes/google", state.config.app_origin)
}

fn iso(t: Option<OffsetDateTime>) -> Value {
    t.and_then(|t| t.format(&Rfc3339).ok())
        .map_or(Value::Null, Value::String)
}

type Line = (
    Uuid,
    String,
    String,
    OffsetDateTime,
    Option<OffsetDateTime>,
    Option<i64>,
    Option<String>,
    Option<String>,
    bool,
);

pub async fn page(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    me.require(Role::Admin)?;
    let drive = connected(&state.pool)
        .await?
        .map(|(email, _, _, at, _)| json!({ "email": email, "connected_at": iso(Some(at)) }));
    let lines: Vec<Line> = sqlx::query_as(concat!(
        "SELECT id, trigger, status, started_at, finished_at, size_bytes, file_name, error, ",
        "(status = 'reussie' AND drive_file_id IS NOT NULL AND deleted_at IS NULL) ",
        "FROM backups ORDER BY started_at DESC LIMIT 30"
    ))
    .fetch_all(&state.pool)
    .await?;
    let (running, last, used): (bool, Option<(OffsetDateTime, Option<i64>)>, i64) = {
        let running: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM backups WHERE status = 'en_cours')")
                .fetch_one(&state.pool)
                .await?;
        let last: Option<(OffsetDateTime, Option<i64>)> = sqlx::query_as(
            "SELECT finished_at, size_bytes FROM backups WHERE status = 'reussie' AND finished_at IS NOT NULL ORDER BY finished_at DESC LIMIT 1",
        )
        .fetch_optional(&state.pool)
        .await?;
        let used: i64 = sqlx::query_scalar(
            "SELECT coalesce(sum(size_bytes), 0)::bigint FROM backups WHERE status = 'reussie' AND drive_file_id IS NOT NULL AND deleted_at IS NULL",
        )
        .fetch_one(&state.pool)
        .await?;
        (running, last, used)
    };
    let backups: Vec<Value> = lines
        .into_iter()
        .map(|(id, trigger, status, started, finished, size, name, error, on_drive)| {
            json!({ "id": id, "trigger": trigger, "status": status, "started_at": iso(Some(started)), "finished_at": iso(finished),
                    "size_bytes": size, "file_name": name, "error": error, "on_drive": on_drive })
        })
        .collect();
    Ok(Json(json!({
        "missing": missing(&state.config),
        "drive": drive,
        "running": running,
        "last_success": last.map(|(at, size)| json!({ "finished_at": iso(Some(at)), "size_bytes": size })),
        "drive_used_bytes": used,
        "backups": backups,
    })))
}

pub async fn google_start(
    State(state): State<AppState>,
    me: CurrentUser,
) -> AppResult<Json<Value>> {
    me.require(Role::Admin)?;
    require_configured(&state.config)?;
    sqlx::query("DELETE FROM drive_oauth_states WHERE created_at < now() - interval '10 minutes'")
        .execute(&state.pool)
        .await?;
    let token = random_token();
    sqlx::query("INSERT INTO drive_oauth_states (state, session_id) VALUES ($1, $2)")
        .bind(&token)
        .bind(me.session_id)
        .execute(&state.pool)
        .await?;
    let mut url =
        url::Url::parse(&state.config.google_auth_url).map_err(|e| AppError::Internal(e.into()))?;
    url.query_pairs_mut()
        .append_pair(
            "client_id",
            state.config.google_client_id.as_deref().unwrap_or_default(),
        )
        .append_pair("redirect_uri", &redirect_uri(&state))
        .append_pair("response_type", "code")
        .append_pair("scope", SCOPE)
        .append_pair("access_type", "offline")
        .append_pair("prompt", "consent")
        .append_pair("state", &token);
    Ok(Json(json!({ "url": url.as_str() })))
}

#[derive(Deserialize)]
pub struct GoogleReturn {
    pub code: String,
    pub state: String,
}

pub async fn google_return(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Json(b): Json<GoogleReturn>,
) -> AppResult<Json<Value>> {
    me.require(Role::Admin)?;
    require_configured(&state.config)?;
    let used: Option<String> = sqlx::query_scalar(
        "DELETE FROM drive_oauth_states WHERE state = $1 AND session_id = $2 AND created_at > now() - interval '10 minutes' RETURNING state",
    )
    .bind(&b.state)
    .bind(me.session_id)
    .fetch_optional(&state.pool)
    .await?;
    if used.is_none() {
        return Err(AppError::BadRequest(EXPIRED.into()));
    }
    let drive = Drive::new(&state.config)
        .ok_or_else(|| AppError::BadRequest("Sauvegarde non configurée.".into()))?;
    let refused = |e: anyhow::Error| {
        tracing::warn!(error = %e, "Google Drive connection refused");
        AppError::BadRequest("Google a refusé la connexion : recommencez.".into())
    };
    let refresh = drive
        .exchange_code(&b.code, &redirect_uri(&state))
        .await
        .map_err(refused)?;
    let access = drive
        .access_token(&refresh)
        .await
        .map_err(|e| refused(anyhow::anyhow!(e.to_string())))?;
    let email = drive.account_email(&access).await.map_err(refused)?;
    let sealed = seal_token(&state.config, &refresh)?;
    sqlx::query(concat!(
        "INSERT INTO drive_connection (id, account_email, refresh_sealed, folder_id, connected_by, connected_at) ",
        "VALUES (1, $1, $2, NULL, $3, now()) ",
        "ON CONFLICT (id) DO UPDATE SET account_email = $1, refresh_sealed = $2, folder_id = NULL, connected_by = $3, connected_at = now(), stale_alert_on = NULL"
    ))
    .bind(&email)
    .bind(&sealed)
    .bind(me.id)
    .execute(&state.pool)
    .await?;
    journal::trace(&state, &me, &client, "drive_connected", email.clone()).await;
    Ok(Json(json!({ "email": email })))
}

pub async fn google_disconnect(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    let email: Option<String> =
        sqlx::query_scalar("DELETE FROM drive_connection WHERE id = 1 RETURNING account_email")
            .fetch_optional(&state.pool)
            .await?;
    let Some(email) = email else {
        return Err(AppError::NotFound);
    };
    journal::trace(&state, &me, &client, "drive_disconnected", email).await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn launch(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
) -> AppResult<(StatusCode, Json<Value>)> {
    me.require(Role::Admin)?;
    let id = super::start(
        &state,
        "manuel",
        Some(me.id),
        client,
        OffsetDateTime::now_utc(),
    )
    .await?;
    Ok((StatusCode::ACCEPTED, Json(json!({ "id": id }))))
}
