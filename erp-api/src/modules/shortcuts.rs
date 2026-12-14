//! Personal shortcuts: links to the applications someone uses every day.

use std::time::Duration;

use axum::{
    Json,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use uuid::Uuid;

use super::{favicon, req_text};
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
    /// Whether the site's logo was found; the interface shows the initials otherwise.
    pub has_icon: bool,
    /// Changes when the logo does (cache key of its address).
    pub icon_version: Option<i64>,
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
        sqlx::query_as("SELECT id, label, url, position, icon IS NOT NULL AS has_icon, (extract(epoch FROM icon_updated_at) * 1000)::bigint AS icon_version FROM shortcuts WHERE user_id = $1 ORDER BY position, created_at")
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
         RETURNING id, label, url, position, icon IS NOT NULL AS has_icon, (extract(epoch FROM icon_updated_at) * 1000)::bigint AS icon_version",
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(label)
    .bind(url)
    .fetch_one(&state.pool)
    .await?;
    spawn_fetch(&state, s.id, s.url.clone());
    Ok((StatusCode::CREATED, Json(s)))
}

pub async fn update(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>, Json(body): Json<Body>) -> AppResult<Json<Shortcut>> {
    let (label, url) = validate(body)?;
    // A new address means another site: its old logo goes.
    let s: Shortcut = sqlx::query_as(
        "UPDATE shortcuts SET label = $3, url = $4,
                icon = CASE WHEN url = $4 THEN icon END,
                icon_mime = CASE WHEN url = $4 THEN icon_mime END,
                icon_updated_at = CASE WHEN url = $4 THEN icon_updated_at END
         WHERE id = $1 AND user_id = $2 RETURNING id, label, url, position, icon IS NOT NULL AS has_icon, (extract(epoch FROM icon_updated_at) * 1000)::bigint AS icon_version",
    )
    .bind(id)
    .bind(user.id)
    .bind(label)
    .bind(url)
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::NotFound)?;
    if !s.has_icon {
        spawn_fetch(&state, s.id, s.url.clone());
    }
    Ok(Json(s))
}

/// Fetches the logo and stores it, unless the address changed meanwhile.
/// Returns whether a logo was found.
async fn fetch_and_store(state: &AppState, id: Uuid, url: String) -> AppResult<bool> {
    let Some(icon) = favicon::fetch(&url, state.config.allow_private_fetch).await else {
        return Ok(false);
    };
    let r = sqlx::query("UPDATE shortcuts SET icon = $3, icon_mime = $4, icon_updated_at = now() WHERE id = $1 AND url = $2")
        .bind(id)
        .bind(&url)
        .bind(icon.bytes)
        .bind(icon.mime)
        .execute(&state.pool)
        .await?;
    Ok(r.rows_affected() > 0)
}

/// Looks for the logo in the background: adding a shortcut does not wait for the site.
fn spawn_fetch(state: &AppState, id: Uuid, url: String) {
    let state = state.clone();
    tokio::spawn(async move {
        if let Err(e) = fetch_and_store(&state, id, url).await {
            tracing::warn!(error = %e, "logo d'un raccourci non enregistré");
        }
    });
}

/// « Actualiser le logo »: fetches it again now. A failure keeps the logo already known.
pub async fn refresh_icon(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let url: String = sqlx::query_scalar("SELECT url FROM shortcuts WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::NotFound)?;
    state.limiter.hit("shortcut_icon", &user.id.to_string(), 60, Duration::from_secs(15 * 60)).await?;
    fetch_and_store(&state, id, url).await?;
    let (has_icon, icon_version): (bool, Option<i64>) = sqlx::query_as(
        "SELECT icon IS NOT NULL, (extract(epoch FROM icon_updated_at) * 1000)::bigint FROM shortcuts WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(json!({ "has_icon": has_icon, "icon_version": icon_version })))
}

/// The logo itself, to its owner only. Served as an image that cannot run anything
/// (SVG included: no script, sandboxed), never sniffed into another type.
pub async fn icon(State(state): State<AppState>, user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Response> {
    let (bytes, mime): (Vec<u8>, String) =
        sqlx::query_as("SELECT icon, icon_mime FROM shortcuts WHERE id = $1 AND user_id = $2 AND icon IS NOT NULL")
            .bind(id)
            .bind(user.id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or(AppError::NotFound)?;
    Ok((
        [
            (header::CONTENT_TYPE, mime),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".into()),
            (header::CACHE_CONTROL, "private, max-age=604800".into()),
            (header::CONTENT_SECURITY_POLICY, "default-src 'none'; style-src 'unsafe-inline'; sandbox".into()),
        ],
        bytes,
    )
        .into_response())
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
