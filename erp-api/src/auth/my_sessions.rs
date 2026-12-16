//! « Mes sessions »: each account sees its open sessions and closes the ones it does not want.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    journal,
    security::client::Client,
    state::AppState,
};

#[derive(Serialize, FromRow)]
pub struct OpenSession {
    pub id: Uuid,
    pub ip: String,
    pub user_agent: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub last_seen_at: OffsetDateTime,
    #[sqlx(skip)]
    pub is_current: bool,
    #[sqlx(skip)]
    pub office_network: bool,
}

/// The caller's sessions that are still open, most recently used first.
pub async fn list(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    let mut rows: Vec<OpenSession> = sqlx::query_as(
        "SELECT id, ip, user_agent, created_at, last_seen_at FROM sessions
         WHERE user_id = $1 AND revoked_at IS NULL AND expires_at > now()
         ORDER BY last_seen_at DESC",
    )
    .bind(me.id)
    .fetch_all(&state.pool)
    .await?;
    for s in &mut rows {
        s.is_current = s.id == me.session_id;
        s.office_network =
            s.ip.parse()
                .is_ok_and(|ip| state.config.office_ips.contains(&ip));
    }
    Ok(Json(json!({ "sessions": rows })))
}

/// Closes one of the caller's other sessions; whoever used it is signed out at their next action.
pub async fn close(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    if id == me.session_id {
        return Err(AppError::BadRequest(
            "Pour fermer cet appareil, déconnectez-vous.".into(),
        ));
    }
    let closed: Option<(String, String)> = sqlx::query_as(
        "UPDATE sessions SET revoked_at = now()
         WHERE id = $1 AND user_id = $2 AND revoked_at IS NULL AND expires_at > now()
         RETURNING ip, user_agent",
    )
    .bind(id)
    .bind(me.id)
    .fetch_optional(&state.pool)
    .await?;
    let (ip, agent) = closed.ok_or(AppError::NotFound)?;
    let agent: String = agent.chars().take(160).collect();
    journal::trace(
        &state,
        &me,
        &client,
        "session_revoked",
        format!("{ip} — {agent}"),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

/// Closes every session of the caller except the one making the request.
pub async fn close_others(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
) -> AppResult<Json<Value>> {
    let r = sqlx::query(
        "UPDATE sessions SET revoked_at = now()
         WHERE user_id = $1 AND id <> $2 AND revoked_at IS NULL AND expires_at > now()",
    )
    .bind(me.id)
    .bind(me.session_id)
    .execute(&state.pool)
    .await?;
    let n = r.rows_affected();
    if n > 0 {
        journal::trace(
            &state,
            &me,
            &client,
            "sessions_revoked_others",
            format!("{n} session{}", if n > 1 { "s" } else { "" }),
        )
        .await;
    }
    Ok(Json(json!({ "closed": n })))
}
