use axum::{
    extract::{FromRef, FromRequestParts},
    http::request::Parts,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::Serialize;
use sqlx::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    config::Config,
    error::{AppError, AppResult},
    security::{client::Client, crypto},
    state::AppState,
    users::Role,
};

pub fn cookie(cfg: &Config, name: &'static str, value: String, max_age_secs: i64) -> Cookie<'static> {
    Cookie::build((name, value))
        .http_only(true)
        .secure(cfg.cookie_secure)
        .same_site(SameSite::Strict)
        .path("/")
        .max_age(time::Duration::seconds(max_age_secs))
        .build()
}

pub fn removal(cfg: &Config, name: &'static str) -> Cookie<'static> {
    cookie(cfg, name, String::new(), 0)
}

/// Opens a session and returns the cookie that carries it.
pub async fn create(state: &AppState, user_id: Uuid, client: &Client) -> AppResult<Cookie<'static>> {
    let token = crypto::random_token();
    let absolute = state.config.session_absolute.as_secs();
    sqlx::query(
        "INSERT INTO sessions (id, user_id, token_hash, ip, user_agent, expires_at)
         VALUES ($1, $2, $3, $4, $5, now() + make_interval(secs => $6))",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(crypto::token_hash(&token))
    .bind(client.ip.to_string())
    .bind(&client.user_agent)
    .bind(absolute as f64)
    .execute(&state.pool)
    .await?;
    Ok(cookie(&state.config, state.config.session_cookie_name(), token, absolute as i64))
}

pub async fn revoke_all(state: &AppState, user_id: Uuid, except: Option<Uuid>) -> AppResult<()> {
    sqlx::query("UPDATE sessions SET revoked_at = now() WHERE user_id = $1 AND revoked_at IS NULL AND id IS DISTINCT FROM $2")
        .bind(user_id)
        .bind(except)
        .execute(&state.pool)
        .await?;
    Ok(())
}

/// The signed-in user, resolved from the session cookie on every request.
#[derive(Clone, Debug, Serialize, FromRow)]
pub struct CurrentUser {
    #[serde(skip)]
    pub session_id: Uuid,
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    pub role: String,
    #[serde(skip)]
    pub last_seen_at: OffsetDateTime,
}

impl CurrentUser {
    pub fn role(&self) -> Option<Role> {
        Role::parse(&self.role)
    }

    pub fn require(&self, role: Role) -> AppResult<()> {
        if self.role() == Some(role) { Ok(()) } else { Err(AppError::Forbidden) }
    }
}

impl<S> FromRequestParts<S> for CurrentUser
where
    S: Send + Sync,
    AppState: FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let state = AppState::from_ref(state);
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar
            .get(state.config.session_cookie_name())
            .map(|c| c.value().to_owned())
            .ok_or(AppError::Unauthorized)?;
        let user: Option<CurrentUser> = sqlx::query_as(
            "SELECT s.id AS session_id, u.id, u.email, u.full_name, u.role, s.last_seen_at
             FROM sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = $1 AND s.revoked_at IS NULL AND s.expires_at > now() AND u.is_active",
        )
        .bind(crypto::token_hash(&token))
        .fetch_optional(&state.pool)
        .await?;
        let user = user.ok_or(AppError::Unauthorized)?;

        let idle = time::Duration::seconds(state.config.session_idle.as_secs() as i64);
        let now = OffsetDateTime::now_utc();
        if now - user.last_seen_at > idle {
            sqlx::query("UPDATE sessions SET revoked_at = now() WHERE id = $1")
                .bind(user.session_id)
                .execute(&state.pool)
                .await?;
            return Err(AppError::Unauthorized);
        }
        // Refresh activity at most once a minute to spare the database.
        if now - user.last_seen_at > time::Duration::seconds(60) {
            sqlx::query("UPDATE sessions SET last_seen_at = now() WHERE id = $1")
                .bind(user.session_id)
                .execute(&state.pool)
                .await?;
        }
        Ok(user)
    }
}
