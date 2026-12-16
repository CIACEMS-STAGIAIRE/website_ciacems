//! Sign-in in two steps (password, then a one-time code sent by email), sign-out,
//! forgotten password, first password (invitation) and password change.
//!
//! Protections, all stored in PostgreSQL:
//! - per account: 3 attempts per minute, then a progressive lockout after 5 failures;
//! - per IP: 3 failures per minute and 30 per hour (successes do not count, so a shared
//!   office IP does not lock colleagues out);
//! - per login challenge: 5 wrong codes, 3 resends, 60 s between resends, 10 min lifetime;
//! - identical answers and timing whether the account exists or not.

use std::time::Duration;

use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

use super::session::{self, CurrentUser};
use crate::{
    error::{AppError, AppResult},
    mail::templates,
    security::{client::Client, crypto, password},
    state::AppState,
    users::{self, User, audit, looks_like_email, normalize_email},
};

const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(3600);

#[derive(Deserialize)]
pub struct LoginBody {
    pub email: String,
    pub password: String,
}

fn mask_email(email: &str) -> String {
    match email.split_once('@') {
        Some((local, domain)) => {
            let first: String = local.chars().take(2).collect();
            format!("{first}•••@{domain}")
        }
        None => "•••".into(),
    }
}

/// Lockout duration for a given level: base, then doubled each time, up to the maximum.
pub fn lockout_duration(level: i32, base: Duration, max: Duration) -> Duration {
    let factor = 2u32.saturating_pow(level.saturating_sub(1).clamp(0, 16) as u32);
    base.saturating_mul(factor).min(max)
}

async fn new_challenge(state: &AppState, user: &User, client: &Client) -> AppResult<(String, String)> {
    // A new sign-in cancels the previous pending ones.
    sqlx::query("UPDATE login_challenges SET consumed_at = now() WHERE user_id = $1 AND consumed_at IS NULL")
        .bind(user.id)
        .execute(&state.pool)
        .await?;
    let token = crypto::random_token();
    let token_hash = crypto::token_hash(&token);
    let code = crypto::otp_code();
    sqlx::query(
        "INSERT INTO login_challenges (id, user_id, token_hash, code_hash, ip, expires_at)
         VALUES ($1, $2, $3, $4, $5, now() + make_interval(secs => $6))",
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(&token_hash)
    .bind(crypto::otp_hash(&token_hash, &code))
    .bind(client.ip.to_string())
    .bind(state.config.limits.otp_ttl.as_secs() as f64)
    .execute(&state.pool)
    .await?;
    Ok((token, code))
}

/// Step 1: email and password. On success, a code is emailed and a short-lived
/// HttpOnly cookie identifies the pending sign-in.
pub async fn login(
    State(state): State<AppState>,
    client: Client,
    jar: CookieJar,
    Json(body): Json<LoginBody>,
) -> AppResult<(CookieJar, Json<Value>)> {
    let l = &state.config.limits;
    let email = normalize_email(&body.email);
    if !looks_like_email(&email) || body.password.is_empty() || body.password.chars().count() > password::MAX_LENGTH {
        return Err(AppError::InvalidCredentials);
    }
    let ip = client.ip.to_string();

    // Limits checked before any password work.
    state.limiter.ensure_below("login_fail_ip_min", &ip, l.login_failures_per_ip_per_minute, MINUTE).await?;
    state.limiter.ensure_below("login_fail_ip_hour", &ip, l.login_failures_per_ip_per_hour, HOUR).await?;
    state.limiter.hit("login_account", &email, l.login_per_account_per_minute, MINUTE).await?;
    // Same rule for unknown emails, so a lockout does not reveal that an account exists.
    state
        .limiter
        .ensure_below("login_fail_account", &email, l.lockout_threshold as i64, l.lockout_base)
        .await?;

    let user = users::find_by_email(&state.pool, &email).await?;
    if let Some(u) = &user
        && let Some(until) = u.locked_until {
            let now = OffsetDateTime::now_utc();
            if until > now {
                audit(&state.pool, Some(u.id), Some(&email), "login_blocked_locked", &client, None).await?;
                let secs = (until - now).whole_seconds().max(1) as u64;
                return Err(AppError::TooManyRequests { retry_after_secs: secs });
            }
        }

    let usable = user.as_ref().filter(|u| u.is_active).and_then(|u| u.password_hash.clone());
    let ok = state.passwords.verify(body.password, usable).await?;

    let Some(user) = user.filter(|_| ok) else {
        state.limiter.record("login_fail_ip_min", &ip).await?;
        state.limiter.record("login_fail_ip_hour", &ip).await?;
        state.limiter.record("login_fail_account", &email).await?;
        let user = users::find_by_email(&state.pool, &email).await?;
        if let Some(u) = user {
            register_failure(&state, &u, &client).await?;
        } else {
            audit(&state.pool, None, Some(&email), "login_failed_unknown", &client, None).await?;
        }
        return Err(AppError::InvalidCredentials);
    };

    let (token, code) = new_challenge(&state, &user, &client).await?;
    let minutes = l.otp_ttl.as_secs() / 60;
    state.mailer.send(templates::login_code(&user.email, &user.full_name, &code, minutes));
    audit(&state.pool, Some(user.id), Some(&email), "login_password_ok", &client, None).await?;

    let cookie = session::cookie(&state.config, state.config.challenge_cookie_name(), token, l.otp_ttl.as_secs() as i64);
    Ok((
        jar.add(cookie),
        Json(json!({ "status": "code_required", "email": mask_email(&user.email), "expires_in": l.otp_ttl.as_secs() })),
    ))
}

async fn register_failure(state: &AppState, user: &User, client: &Client) -> AppResult<()> {
    let l = &state.config.limits;
    let failures = user.failed_logins + 1;
    if failures >= l.lockout_threshold {
        let level = user.lock_level + 1;
        let duration = lockout_duration(level, l.lockout_base, l.lockout_max);
        let until: (OffsetDateTime,) = sqlx::query_as(
            "UPDATE users SET failed_logins = 0, lock_level = $2,
                    locked_until = now() + make_interval(secs => $3), updated_at = now()
             WHERE id = $1 RETURNING locked_until",
        )
        .bind(user.id)
        .bind(level)
        .bind(duration.as_secs() as f64)
        .fetch_one(&state.pool)
        .await?;
        let when = until.0.format(&time::format_description::well_known::Rfc2822).unwrap_or_default();
        state.mailer.send(templates::account_locked(&user.email, &user.full_name, &when));
        audit(&state.pool, Some(user.id), Some(&user.email), "account_locked", client, Some(&format!("niveau {level}"))).await?;
    } else {
        sqlx::query("UPDATE users SET failed_logins = $2, updated_at = now() WHERE id = $1")
            .bind(user.id)
            .bind(failures)
            .execute(&state.pool)
            .await?;
        audit(&state.pool, Some(user.id), Some(&user.email), "login_failed", client, None).await?;
    }
    Ok(())
}

#[derive(FromRow)]
struct Challenge {
    id: Uuid,
    user_id: Uuid,
    token_hash: Vec<u8>,
    code_hash: Vec<u8>,
    attempts: i32,
    resends: i32,
    seconds_since_sent: f64,
}

async fn pending_challenge(state: &AppState, jar: &CookieJar) -> AppResult<Challenge> {
    let token = jar.get(state.config.challenge_cookie_name()).map(|c| c.value().to_owned()).ok_or(AppError::LoginExpired)?;
    sqlx::query_as::<_, Challenge>(
        "SELECT id, user_id, token_hash, code_hash, attempts, resends,
                extract(epoch FROM now() - last_sent_at)::float8 AS seconds_since_sent
         FROM login_challenges
         WHERE token_hash = $1 AND consumed_at IS NULL AND expires_at > now()",
    )
    .bind(crypto::token_hash(&token))
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::LoginExpired)
}

#[derive(Deserialize)]
pub struct CodeBody {
    pub code: String,
}

/// Step 2: the one-time code. On success the session cookie is set.
pub async fn verify_code(
    State(state): State<AppState>,
    client: Client,
    jar: CookieJar,
    Json(body): Json<CodeBody>,
) -> AppResult<(CookieJar, Json<Value>)> {
    let l = &state.config.limits;
    state.limiter.hit("otp_ip", &client.ip.to_string(), l.otp_verify_per_ip_per_minute, MINUTE).await?;
    let ch = pending_challenge(&state, &jar).await?;
    let code: String = body.code.chars().filter(|c| !c.is_whitespace()).collect();

    let valid = code.len() == 6
        && code.chars().all(|c| c.is_ascii_digit())
        && crypto::constant_time_eq(&crypto::otp_hash(&ch.token_hash, &code), &ch.code_hash);
    if !valid {
        let attempts = ch.attempts + 1;
        let exhausted = attempts >= l.otp_max_attempts;
        sqlx::query(
            "UPDATE login_challenges SET attempts = $2, consumed_at = CASE WHEN $3 THEN now() ELSE consumed_at END WHERE id = $1",
        )
        .bind(ch.id)
        .bind(attempts)
        .bind(exhausted)
        .execute(&state.pool)
        .await?;
        audit(&state.pool, Some(ch.user_id), None, "otp_failed", &client, Some(&format!("essai {attempts}"))).await?;
        if exhausted {
            return Err(AppError::LoginExpired);
        }
        let left = l.otp_max_attempts - attempts;
        return Err(AppError::BadRequest(format!("Code incorrect. Il vous reste {left} essai(s).")));
    }

    // Consume the challenge atomically: a code works only once.
    let consumed = sqlx::query("UPDATE login_challenges SET consumed_at = now() WHERE id = $1 AND consumed_at IS NULL")
        .bind(ch.id)
        .execute(&state.pool)
        .await?;
    if consumed.rows_affected() != 1 {
        return Err(AppError::LoginExpired);
    }
    let user = users::find_by_id(&state.pool, ch.user_id).await?.filter(|u| u.is_active).ok_or(AppError::LoginExpired)?;

    sqlx::query("UPDATE users SET failed_logins = 0, last_login_at = now(), updated_at = now() WHERE id = $1")
        .bind(user.id)
        .execute(&state.pool)
        .await?;
    state.limiter.clear("login_fail_account", &normalize_email(&user.email)).await?;
    let session_cookie = session::create(&state, user.id, &client).await?;
    audit(&state.pool, Some(user.id), Some(&user.email), "login_success", &client, None).await?;

    let jar = jar.add(session::removal(&state.config, state.config.challenge_cookie_name())).add(session_cookie);
    Ok((jar, Json(json!({ "user": { "id": user.id, "email": user.email, "full_name": user.full_name, "role": user.role } }))))
}

/// Sends a new code for the pending sign-in.
pub async fn resend_code(State(state): State<AppState>, client: Client, jar: CookieJar) -> AppResult<Json<Value>> {
    let l = &state.config.limits;
    let ch = pending_challenge(&state, &jar).await?;
    if ch.resends >= l.otp_max_resends {
        return Err(AppError::TooManyRequests { retry_after_secs: l.otp_ttl.as_secs() });
    }
    let wait = l.otp_resend_cooldown.as_secs_f64() - ch.seconds_since_sent;
    if wait > 0.0 {
        return Err(AppError::TooManyRequests { retry_after_secs: wait.ceil() as u64 });
    }
    let user = users::find_by_id(&state.pool, ch.user_id).await?.filter(|u| u.is_active).ok_or(AppError::LoginExpired)?;
    let code = crypto::otp_code();
    // Wrong attempts are kept: resending does not grant more guesses.
    sqlx::query(
        "UPDATE login_challenges SET code_hash = $2, resends = resends + 1, last_sent_at = now(),
                expires_at = now() + make_interval(secs => $3)
         WHERE id = $1",
    )
    .bind(ch.id)
    .bind(crypto::otp_hash(&ch.token_hash, &code))
    .bind(l.otp_ttl.as_secs() as f64)
    .execute(&state.pool)
    .await?;
    state.mailer.send(templates::login_code(&user.email, &user.full_name, &code, l.otp_ttl.as_secs() / 60));
    audit(&state.pool, Some(user.id), Some(&user.email), "otp_resent", &client, None).await?;
    Ok(Json(json!({ "status": "sent" })))
}

pub async fn logout(State(state): State<AppState>, client: Client, jar: CookieJar) -> AppResult<(CookieJar, StatusCode)> {
    if let Some(c) = jar.get(state.config.session_cookie_name()) {
        let r: Option<(Uuid, Uuid)> = sqlx::query_as(
            "UPDATE sessions SET revoked_at = now() WHERE token_hash = $1 AND revoked_at IS NULL RETURNING id, user_id",
        )
        .bind(crypto::token_hash(c.value()))
        .fetch_optional(&state.pool)
        .await?;
        if let Some((session_id, user_id)) = r {
            // Signing out also closes the vault for good in this session.
            state.vault_sessions.forget(session_id);
            audit(&state.pool, Some(user_id), None, "logout", &client, None).await?;
        }
    }
    Ok((jar.add(session::removal(&state.config, state.config.session_cookie_name())), StatusCode::NO_CONTENT))
}

pub async fn me(user: CurrentUser) -> Json<Value> {
    Json(json!({ "user": user }))
}

#[derive(Deserialize)]
pub struct ForgotBody {
    pub email: String,
}

/// Always answers the same way, whether or not the account exists.
pub async fn forgot_password(
    State(state): State<AppState>,
    client: Client,
    Json(body): Json<ForgotBody>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let l = &state.config.limits;
    let answer = (
        StatusCode::ACCEPTED,
        Json(json!({ "message": "Si un compte correspond à cette adresse, un email de réinitialisation vient d'être envoyé." })),
    );
    state.limiter.hit("forgot_ip", &client.ip.to_string(), l.forgot_per_ip_per_15min, 15 * MINUTE).await?;
    let email = normalize_email(&body.email);
    if !looks_like_email(&email) {
        return Ok(answer);
    }
    // Over the per-account limit: silently do nothing (no signal to an attacker).
    if state.limiter.hit("forgot_account", &email, l.forgot_per_account_per_hour, HOUR).await.is_err() {
        return Ok(answer);
    }
    let Some(user) = users::find_by_email(&state.pool, &email).await?.filter(|u| u.is_active) else {
        audit(&state.pool, None, Some(&email), "reset_requested_unknown", &client, None).await?;
        return Ok(answer);
    };
    // An account still waiting for its first password gets a new invitation instead.
    let purpose = if user.password_hash.is_some() { "reset" } else { "invite" };
    let link = issue_password_token(&state, user.id, purpose).await?;
    let email_msg = if purpose == "reset" {
        templates::reset(&user.email, &user.full_name, &link, state.config.reset_ttl.as_secs() / 60)
    } else {
        templates::invitation(&user.email, &user.full_name, &link, state.config.invite_ttl.as_secs() / 3600)
    };
    state.mailer.send(email_msg);
    audit(&state.pool, Some(user.id), Some(&user.email), "reset_requested", &client, Some(purpose_label(purpose))).await?;
    Ok(answer)
}

/// Creates a single-use link. The token is placed after `#` so it is never sent to a
/// server, a proxy log or a Referer header.
pub async fn issue_password_token(state: &AppState, user_id: Uuid, purpose: &str) -> AppResult<String> {
    sqlx::query("UPDATE password_tokens SET used_at = now() WHERE user_id = $1 AND used_at IS NULL")
        .bind(user_id)
        .execute(&state.pool)
        .await?;
    let ttl = if purpose == "invite" { state.config.invite_ttl } else { state.config.reset_ttl };
    let token = crypto::random_token();
    sqlx::query(
        "INSERT INTO password_tokens (id, user_id, purpose, token_hash, expires_at)
         VALUES ($1, $2, $3, $4, now() + make_interval(secs => $5))",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(purpose)
    .bind(crypto::token_hash(&token))
    .bind(ttl.as_secs() as f64)
    .execute(&state.pool)
    .await?;
    let page = if purpose == "invite" { "bienvenue" } else { "reinitialiser" };
    Ok(format!("{}/{page}#token={token}", state.config.app_origin))
}

#[derive(Deserialize)]
pub struct SetPasswordBody {
    pub token: String,
    pub password: String,
}

/// Sets the password from an invitation or reset link. Every session is closed.
#[derive(Deserialize)]
pub struct TokenBody {
    pub token: String,
}

/// Account email of a still-valid link, without using it: the page shows it and the browser
/// files the new password under it. Same rate limit as setting the password.
pub async fn token_info(State(state): State<AppState>, client: Client, Json(body): Json<TokenBody>) -> AppResult<Json<Value>> {
    state
        .limiter
        .hit("reset_ip", &client.ip.to_string(), state.config.limits.reset_per_ip_per_15min, 15 * MINUTE)
        .await?;
    let email: Option<String> = sqlx::query_scalar(
        "SELECT u.email FROM password_tokens t JOIN users u ON u.id = t.user_id
         WHERE t.token_hash = $1 AND t.used_at IS NULL AND t.expires_at > now() AND u.is_active",
    )
    .bind(crypto::token_hash(body.token.trim()))
    .fetch_optional(&state.pool)
    .await?;
    let email = email.ok_or_else(|| AppError::BadRequest("Ce lien n'est plus valable. Demandez-en un nouveau.".into()))?;
    Ok(Json(json!({ "email": email })))
}

pub async fn set_password(
    State(state): State<AppState>,
    client: Client,
    Json(body): Json<SetPasswordBody>,
) -> AppResult<Json<Value>> {
    state
        .limiter
        .hit("reset_ip", &client.ip.to_string(), state.config.limits.reset_per_ip_per_15min, 15 * MINUTE)
        .await?;
    let invalid = || AppError::BadRequest("Ce lien n'est plus valable. Demandez-en un nouveau.".into());
    let row: Option<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT id, user_id, purpose FROM password_tokens
         WHERE token_hash = $1 AND used_at IS NULL AND expires_at > now()",
    )
    .bind(crypto::token_hash(body.token.trim()))
    .fetch_optional(&state.pool)
    .await?;
    let (token_id, user_id, purpose) = row.ok_or_else(invalid)?;
    let user = users::find_by_id(&state.pool, user_id).await?.filter(|u| u.is_active).ok_or_else(invalid)?;
    password::validate_policy(&body.password, &user.email)?;
    let hash = state.passwords.hash(body.password).await?;

    let mut tx = state.pool.begin().await?;
    let used = sqlx::query("UPDATE password_tokens SET used_at = now() WHERE id = $1 AND used_at IS NULL")
        .bind(token_id)
        .execute(&mut *tx)
        .await?;
    if used.rows_affected() != 1 {
        return Err(invalid());
    }
    sqlx::query(
        "UPDATE users SET password_hash = $2, password_changed_at = now(), failed_logins = 0, lock_level = 0,
                locked_until = NULL, updated_at = now()
         WHERE id = $1",
    )
    .bind(user.id)
    .bind(&hash)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE password_tokens SET used_at = now() WHERE user_id = $1 AND used_at IS NULL")
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE sessions SET revoked_at = now() WHERE user_id = $1 AND revoked_at IS NULL")
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    if purpose == "reset" {
        state.mailer.send(templates::password_changed(&user.email, &user.full_name));
    }
    audit(&state.pool, Some(user.id), Some(&user.email), "password_set", &client, Some(purpose_label(&purpose))).await?;
    Ok(Json(json!({ "message": "Mot de passe enregistré. Vous pouvez maintenant vous connecter." })))
}

#[derive(Deserialize)]
pub struct ChangePasswordBody {
    pub current_password: String,
    pub new_password: String,
}

/// Change while signed in: the current password is required, other sessions are closed.
pub async fn change_password(
    State(state): State<AppState>,
    client: Client,
    current: CurrentUser,
    Json(body): Json<ChangePasswordBody>,
) -> AppResult<Json<Value>> {
    state
        .limiter
        .hit("change_password", &current.id.to_string(), state.config.limits.change_password_per_user_per_15min, 15 * MINUTE)
        .await?;
    let user = users::find_by_id(&state.pool, current.id).await?.ok_or(AppError::Unauthorized)?;
    let ok = state.passwords.verify(body.current_password.clone(), user.password_hash.clone()).await?;
    if !ok {
        audit(&state.pool, Some(user.id), Some(&user.email), "password_change_failed", &client, None).await?;
        return Err(AppError::BadRequest("Le mot de passe actuel est incorrect.".into()));
    }
    if body.new_password == body.current_password {
        return Err(AppError::BadRequest("Le nouveau mot de passe doit être différent de l'actuel.".into()));
    }
    password::validate_policy(&body.new_password, &user.email)?;
    let hash = state.passwords.hash(body.new_password).await?;
    sqlx::query("UPDATE users SET password_hash = $2, password_changed_at = now(), updated_at = now() WHERE id = $1")
        .bind(user.id)
        .bind(&hash)
        .execute(&state.pool)
        .await?;
    session::revoke_all(&state, user.id, Some(current.session_id)).await?;
    state.mailer.send(templates::password_changed(&user.email, &user.full_name));
    audit(&state.pool, Some(user.id), Some(&user.email), "password_changed", &client, None).await?;
    Ok(Json(json!({ "message": "Mot de passe modifié. Vos autres sessions ont été fermées." })))
}

/// How a password link reads in the journal.
fn purpose_label(purpose: &str) -> &'static str {
    if purpose == "invite" { "invitation" } else { "lien de réinitialisation" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lockout_doubles_up_to_max() {
        let base = Duration::from_secs(900);
        let max = Duration::from_secs(86400);
        assert_eq!(lockout_duration(1, base, max).as_secs(), 900);
        assert_eq!(lockout_duration(2, base, max).as_secs(), 1800);
        assert_eq!(lockout_duration(3, base, max).as_secs(), 3600);
        assert_eq!(lockout_duration(20, base, max).as_secs(), 86400);
    }

    #[test]
    fn masks_email() {
        assert_eq!(mask_email("alexandre@ciacems.net"), "al•••@ciacems.net");
    }
}
