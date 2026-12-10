//! Personal shortcuts: links to the applications someone uses every day.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use uuid::Uuid;

use super::req_text;
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    state::AppState,
};

const MAX_SHORTCUTS: i64 = 40;

#[derive(Serialize, FromRow)]
pub struct Shortcut {
    pub id: Uuid,
    pub label: String,
    pub url: String,
    pub position: i32,
}

/// An http(s) address with a host, without spaces or characters browsers reinterpret.
/// `javascript:` and other schemes are refused.
pub fn valid_url(url: &str) -> bool {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"));
    let Some(rest) = rest else { return false };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty()
        && !host.contains('@')
        && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'))
        && url.len() <= 500
        && !url.chars().any(|c| c.is_whitespace() || c.is_control() || c == '\\' || c == '"' || c == '<' || c == '>')
}

pub async fn list(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<Value>> {
    let items: Vec<Shortcut> =
        sqlx::query_as("SELECT id, label, url, position FROM shortcuts WHERE user_id = $1 ORDER BY position, created_at")
            .bind(user.id)
            .fetch_all(&state.pool)
            .await?;
    Ok(Json(json!({ "shortcuts": items })))
}

#[derive(Deserialize)]
pub struct Body {
    pub label: String,
    pub url: String,
}

fn validate(body: Body) -> AppResult<(String, String)> {
    let label = req_text(body.label, 60, "Le nom")?;
    let mut url = req_text(body.url, 500, "L'adresse")?;
    if !url.contains("://") {
        url = format!("https://{url}");
    }
    if !valid_url(&url) {
        return Err(AppError::BadRequest("Adresse invalide : elle doit commencer par https:// (ex. https://www.e-impots.gouv.ci).".into()));
    }
    Ok((label, url))
}

pub async fn create(State(state): State<AppState>, user: CurrentUser, Json(body): Json<Body>) -> AppResult<(StatusCode, Json<Shortcut>)> {
    let (label, url) = validate(body)?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM shortcuts WHERE user_id = $1").bind(user.id).fetch_one(&state.pool).await?;
    if count >= MAX_SHORTCUTS {
        return Err(AppError::BadRequest(format!("{MAX_SHORTCUTS} raccourcis au plus.")));
    }
    let s: Shortcut = sqlx::query_as(
        "INSERT INTO shortcuts (id, user_id, label, url, position)
         VALUES ($1, $2, $3, $4, (SELECT coalesce(max(position), -1) + 1 FROM shortcuts WHERE user_id = $2))
         RETURNING id, label, url, position",
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(label)
    .bind(url)
    .fetch_one(&state.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(s)))
}

pub async fn update(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>, Json(body): Json<Body>) -> AppResult<Json<Shortcut>> {
    let (label, url) = validate(body)?;
    sqlx::query_as("UPDATE shortcuts SET label = $3, url = $4 WHERE id = $1 AND user_id = $2 RETURNING id, label, url, position")
        .bind(id)
        .bind(user.id)
        .bind(label)
        .bind(url)
        .fetch_optional(&state.pool)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound)
}

pub async fn delete(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    let r = sqlx::query("DELETE FROM shortcuts WHERE id = $1 AND user_id = $2").bind(id).bind(user.id).execute(&state.pool).await?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct OrderBody {
    pub ids: Vec<Uuid>,
}

/// Saves the order chosen by drag and drop (or the arrows).
pub async fn reorder(State(state): State<AppState>, user: CurrentUser, Json(body): Json<OrderBody>) -> AppResult<StatusCode> {
    if body.ids.len() > MAX_SHORTCUTS as usize {
        return Err(AppError::BadRequest("Trop de raccourcis.".into()));
    }
    let mut tx = state.pool.begin().await?;
    for (i, id) in body.ids.iter().enumerate() {
        sqlx::query("UPDATE shortcuts SET position = $3 WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user.id)
            .bind(i as i32)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::valid_url;

    #[test]
    fn urls() {
        assert!(valid_url("https://www.e-impots.gouv.ci"));
        assert!(valid_url("https://mail.hostinger.com/?x=1#a"));
        assert!(valid_url("http://192.168.1.10:8080/scan"));
        for bad in [
            "javascript:alert(1)",
            "https://",
            "https://a b.com",
            "https://user@evil.com",
            "data:text/html,x",
            "https://evil.com\\@good.com",
            "ftp://x.com",
        ] {
            assert!(!valid_url(bad), "{bad}");
        }
    }
}
