//! Personal vault of the direction: bank, tax and other access codes, encrypted.
//!
//! Opening it takes the vault passphrase (once per sign-in session) and the PIN. While
//! the session lasts, the vault locks itself after a few minutes of inactivity and the
//! PIN alone reopens it; three wrong PINs and the passphrase is required again. Five
//! wrong passphrases lock it for 15 minutes, then longer, and the owner is told by email.
//! Nobody else can read a vault, not even the administrator.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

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

use super::{opt_text, req_text, require_manager};
use crate::{
    auth::{CurrentUser, handlers::lockout_duration},
    error::{AppError, AppResult},
    mail::Email,
    security::{
        client::Client,
        password,
        vault_crypto::{self as vc, DataKey, VaultCrypto},
    },
    state::AppState,
    users::{self, audit},
};

const MAX_PASSPHRASE_FAILURES: i32 = 5;
const MAX_PIN_FAILURES: u8 = 3;
const MAX_ITEMS: i64 = 500;

// ---------------------------------------------------------------------------------------
// Per-session state, in memory only. A restart of the server simply asks for the
// passphrase again.

struct SessionVault {
    user_id: Uuid,
    pin_salt: [u8; vc::SALT_LEN],
    /// Data key wrapped by the PIN-derived key.
    pin_wrapped: Vec<u8>,
    pin_failures: u8,
    /// Data key in clear while the vault is open.
    open: Option<DataKey>,
    last_use: Instant,
}

#[derive(Clone, Default)]
pub struct VaultSessions(Arc<Mutex<HashMap<Uuid, SessionVault>>>);

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OpenState {
    /// The passphrase is needed.
    Locked,
    /// The PIN is enough.
    Pin,
    Open,
}

impl VaultSessions {
    fn with<R>(&self, f: impl FnOnce(&mut HashMap<Uuid, SessionVault>) -> R) -> R {
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut map)
    }

    fn state(&self, session: Uuid, user: Uuid, idle: Duration) -> OpenState {
        self.with(|m| match m.get_mut(&session) {
            Some(e) if e.user_id == user => {
                if e.open.is_some() && e.last_use.elapsed() > idle {
                    e.open = None;
                }
                if e.open.is_some() { OpenState::Open } else { OpenState::Pin }
            }
            _ => OpenState::Locked,
        })
    }

    /// The data key, if the vault is open; using it counts as activity.
    fn key(&self, session: Uuid, user: Uuid, idle: Duration) -> AppResult<DataKey> {
        self.with(|m| {
            let e = m.get_mut(&session).filter(|e| e.user_id == user).ok_or(AppError::VaultLocked)?;
            if e.last_use.elapsed() > idle {
                e.open = None;
            }
            let key = e.open.as_ref().ok_or(AppError::VaultLocked)?.clone();
            e.last_use = Instant::now();
            Ok(key)
        })
    }

    fn insert(&self, session: Uuid, entry: SessionVault) {
        self.with(|m| {
            // Entries of sessions that ended long ago are dropped along the way.
            m.retain(|_, e| e.last_use.elapsed() < Duration::from_secs(13 * 3600));
            m.insert(session, entry);
        });
    }

    fn lock(&self, session: Uuid) {
        self.with(|m| {
            if let Some(e) = m.get_mut(&session) {
                e.open = None;
            }
        });
    }

    /// Called when a session ends.
    pub fn forget(&self, session: Uuid) {
        self.with(|m| m.remove(&session));
    }

    fn forget_user(&self, user: Uuid, except: Option<Uuid>) {
        self.with(|m| m.retain(|sid, e| e.user_id != user || Some(*sid) == except));
    }
}

fn open_session(state: &AppState, crypto: &VaultCrypto, session: Uuid, user: Uuid, pin: &str, key: DataKey) {
    let pin_salt = vc::random_salt();
    let kek = crypto.derive_quick(pin.as_bytes(), &pin_salt);
    let pin_wrapped = vc::wrap(&kek, &key, &vc::aad_wrap("session-pin", user));
    state.vault_sessions.insert(
        session,
        SessionVault { user_id: user, pin_salt, pin_wrapped, pin_failures: 0, open: Some(key), last_use: Instant::now() },
    );
}

// ---------------------------------------------------------------------------------------

#[derive(FromRow)]
struct VaultRow {
    pass_salt: Vec<u8>,
    pass_wrapped: Vec<u8>,
    recovery_salt: Vec<u8>,
    recovery_wrapped: Vec<u8>,
    pin_hash: String,
    failed_attempts: i32,
    lock_count: i32,
    locked_until: Option<OffsetDateTime>,
}

fn crypto(state: &AppState) -> AppResult<VaultCrypto> {
    state.vault.clone().ok_or_else(|| {
        AppError::Unavailable("Le coffre-fort n'est pas encore activé sur le serveur. Prévenez l'administrateur.".into())
    })
}

async fn load(state: &AppState, user: Uuid) -> AppResult<Option<VaultRow>> {
    Ok(sqlx::query_as::<_, VaultRow>(
        "SELECT pass_salt, pass_wrapped, recovery_salt, recovery_wrapped, pin_hash, failed_attempts, lock_count, locked_until
         FROM vaults WHERE user_id = $1",
    )
    .bind(user)
    .fetch_optional(&state.pool)
    .await?)
}

async fn require_vault(state: &AppState, user: Uuid) -> AppResult<VaultRow> {
    load(state, user).await?.ok_or_else(|| AppError::Conflict("Votre coffre-fort n'est pas encore créé.".into()))
}

fn ensure_not_locked(row: &VaultRow) -> AppResult<()> {
    if let Some(until) = row.locked_until {
        let left = (until - OffsetDateTime::now_utc()).whole_seconds();
        if left > 0 {
            return Err(AppError::TooManyRequests { retry_after_secs: left as u64 });
        }
    }
    Ok(())
}

/// Runs a slow derivation off the async runtime.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> AppResult<T> {
    tokio::task::spawn_blocking(f).await.map_err(|e| AppError::Internal(e.into()))
}

/// Counts a wrong passphrase or recovery code; locks the vault after five in a row.
async fn record_failure(state: &AppState, user: &CurrentUser, client: &Client, row: &VaultRow, kind: &str) -> AppResult<AppError> {
    audit(&state.pool, Some(user.id), Some(&user.email), kind, client, None).await?;
    let failures = row.failed_attempts + 1;
    if failures < MAX_PASSPHRASE_FAILURES {
        sqlx::query("UPDATE vaults SET failed_attempts = $2 WHERE user_id = $1").bind(user.id).bind(failures).execute(&state.pool).await?;
        let left = MAX_PASSPHRASE_FAILURES - failures;
        return Ok(AppError::BadRequest(format!(
            "Phrase secrète, code PIN ou clé de secours incorrect. Encore {left} essai(s) avant le blocage du coffre."
        )));
    }
    let level = row.lock_count + 1;
    let l = &state.config.limits;
    let duration = lockout_duration(level, l.lockout_base, l.lockout_max);
    let until = OffsetDateTime::now_utc() + time::Duration::seconds(duration.as_secs() as i64);
    sqlx::query("UPDATE vaults SET failed_attempts = 0, lock_count = $2, locked_until = $3 WHERE user_id = $1")
        .bind(user.id)
        .bind(level)
        .bind(until)
        .execute(&state.pool)
        .await?;
    state.vault_sessions.forget_user(user.id, None);
    audit(&state.pool, Some(user.id), Some(&user.email), "vault_locked", client, None).await?;
    let when = until.to_offset(time::UtcOffset::UTC);
    state.mailer.send(Email {
        to: user.email.clone(),
        subject: "Votre coffre-fort CIACEMS est bloqué".into(),
        body: format!(
            "Bonjour {},\n\nAprès plusieurs essais incorrects, votre coffre-fort est bloqué jusqu'à {:02}h{:02} (heure d'Abidjan).\nSi ce n'était pas vous, quelqu'un utilise votre session ERP : changez votre mot de passe et prévenez l'administrateur.\n\n— CIACEMS · ERP interne",
            user.full_name,
            when.hour(),
            when.minute()
        ),
    });
    Ok(AppError::TooManyRequests { retry_after_secs: duration.as_secs() })
}

async fn clear_failures(state: &AppState, user: Uuid) -> AppResult<()> {
    sqlx::query("UPDATE vaults SET failed_attempts = 0, locked_until = NULL WHERE user_id = $1").bind(user).execute(&state.pool).await?;
    Ok(())
}

fn notify(state: &AppState, user: &CurrentUser, subject: &str, what: &str) {
    state.mailer.send(Email {
        to: user.email.clone(),
        subject: subject.into(),
        body: format!(
            "Bonjour {},\n\n{what}\nSi vous n'êtes pas à l'origine de cette action, prévenez immédiatement l'administrateur.\n\n— CIACEMS · ERP interne",
            user.full_name
        ),
    });
}

async fn check_account_password(state: &AppState, user: &CurrentUser, client: &Client, given: &str) -> AppResult<()> {
    state.limiter.hit("vault_account_password", &user.id.to_string(), 5, Duration::from_secs(15 * 60)).await?;
    let account = users::find_by_id(&state.pool, user.id).await?.ok_or(AppError::Unauthorized)?;
    if !state.passwords.verify(given.to_owned(), account.password_hash).await? {
        audit(&state.pool, Some(user.id), Some(&user.email), "vault_account_password_failed", client, None).await?;
        return Err(AppError::BadRequest("Le mot de passe de votre compte est incorrect.".into()));
    }
    Ok(())
}

fn check_passphrase(passphrase: &str, user: &CurrentUser) -> AppResult<()> {
    password::validate_policy(passphrase, &user.email).map_err(|e| match e {
        AppError::BadRequest(m) => AppError::BadRequest(m.replace("Le mot de passe", "La phrase secrète")),
        other => other,
    })
}

fn check_pin(pin: &str) -> AppResult<()> {
    vc::validate_pin(pin).map_err(|m| AppError::BadRequest(m.into()))
}

struct NewWraps {
    pass_salt: [u8; vc::SALT_LEN],
    pass_wrapped: Vec<u8>,
    recovery_salt: [u8; vc::SALT_LEN],
    recovery_wrapped: Vec<u8>,
    recovery_code: zeroize::Zeroizing<String>,
}

/// Wraps the data key with a new passphrase and a new recovery code.
async fn new_wraps(crypto: &VaultCrypto, user: Uuid, key: &DataKey, passphrase: String) -> AppResult<NewWraps> {
    let crypto = crypto.clone();
    let key = key.clone();
    blocking(move || {
        let passphrase = zeroize::Zeroizing::new(passphrase);
        let pass_salt = vc::random_salt();
        let kek = crypto.derive_strong(passphrase.as_bytes(), &pass_salt);
        let pass_wrapped = vc::wrap(&kek, &key, &vc::aad_wrap("pass", user));
        let recovery_code = vc::recovery_code();
        let recovery_salt = vc::random_salt();
        let rkek = crypto.derive_strong(vc::normalize_recovery_code(&recovery_code).as_bytes(), &recovery_salt);
        let recovery_wrapped = vc::wrap(&rkek, &key, &vc::aad_wrap("recovery", user));
        NewWraps { pass_salt, pass_wrapped, recovery_salt, recovery_wrapped, recovery_code }
    })
    .await
}

// ---------------------------------------------------------------------------------------
// Status, creation, opening.

pub async fn status(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<Value>> {
    require_manager(&user)?;
    let configured = state.vault.is_some();
    let row = if configured { load(&state, user.id).await? } else { None };
    let open_state = state.vault_sessions.state(user.session_id, user.id, state.config.vault_idle);
    let count: i64 = if open_state == OpenState::Open {
        sqlx::query_scalar("SELECT count(*) FROM vault_items WHERE user_id = $1").bind(user.id).fetch_one(&state.pool).await?
    } else {
        0
    };
    let locked_until = row.as_ref().and_then(|r| r.locked_until).filter(|t| *t > OffsetDateTime::now_utc());
    Ok(Json(json!({
        "configured": configured,
        "initialized": row.is_some(),
        "state": if row.is_some() { open_state } else { OpenState::Locked },
        "locked_until": locked_until.map(|t| t.format(&time::format_description::well_known::Rfc3339).unwrap_or_default()),
        "idle_seconds": state.config.vault_idle.as_secs(),
        "item_count": count,
    })))
}

#[derive(Deserialize)]
pub struct SetupBody {
    pub account_password: String,
    pub passphrase: String,
    pub pin: String,
}

pub async fn setup(State(state): State<AppState>, user: CurrentUser, client: Client, Json(body): Json<SetupBody>) -> AppResult<Json<Value>> {
    require_manager(&user)?;
    let crypto = crypto(&state)?;
    if load(&state, user.id).await?.is_some() {
        return Err(AppError::Conflict("Votre coffre-fort existe déjà.".into()));
    }
    check_passphrase(&body.passphrase, &user)?;
    check_pin(&body.pin)?;
    if body.passphrase == body.account_password {
        return Err(AppError::BadRequest("La phrase secrète doit être différente du mot de passe de votre compte.".into()));
    }
    check_account_password(&state, &user, &client, &body.account_password).await?;

    let key = vc::random_key();
    let wraps = new_wraps(&crypto, user.id, &key, body.passphrase).await?;
    let pin = body.pin.clone();
    let c2 = crypto.clone();
    let pin_hash = blocking(move || c2.hash_pin(&pin)).await?.map_err(AppError::Internal)?;
    sqlx::query(
        "INSERT INTO vaults (user_id, pass_salt, pass_wrapped, recovery_salt, recovery_wrapped, pin_hash)
         VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(user.id)
    .bind(&wraps.pass_salt[..])
    .bind(&wraps.pass_wrapped)
    .bind(&wraps.recovery_salt[..])
    .bind(&wraps.recovery_wrapped)
    .bind(&pin_hash)
    .execute(&state.pool)
    .await?;
    let c3 = crypto.clone();
    let (st, sid, uid, pin) = (state.clone(), user.session_id, user.id, body.pin);
    blocking(move || open_session(&st, &c3, sid, uid, &pin, key)).await?;
    audit(&state.pool, Some(user.id), Some(&user.email), "vault_created", &client, None).await?;
    notify(&state, &user, "Votre coffre-fort CIACEMS a été créé", "Votre coffre-fort personnel vient d'être créé sur l'ERP.");
    Ok(Json(json!({ "recovery_code": *wraps.recovery_code })))
}

#[derive(Deserialize)]
pub struct UnlockBody {
    pub passphrase: String,
    pub pin: String,
}

pub async fn unlock(State(state): State<AppState>, user: CurrentUser, client: Client, Json(body): Json<UnlockBody>) -> AppResult<StatusCode> {
    require_manager(&user)?;
    let crypto = crypto(&state)?;
    let row = require_vault(&state, user.id).await?;
    ensure_not_locked(&row)?;
    let (c, uid, salt, wrapped, hash) = (crypto.clone(), user.id, row.pass_salt.clone(), row.pass_wrapped.clone(), row.pin_hash.clone());
    let (pass, pin) = (zeroize::Zeroizing::new(body.passphrase), body.pin.clone());
    let key = blocking(move || {
        let kek = c.derive_strong(pass.as_bytes(), &salt);
        let key = vc::unwrap(&kek, &wrapped, &vc::aad_wrap("pass", uid))?;
        // A right passphrase with a wrong PIN still counts as a failure.
        c.verify_pin(&pin, &hash).then_some(key)
    })
    .await?;
    let Some(key) = key else {
        return Err(record_failure(&state, &user, &client, &row, "vault_unlock_failed").await?);
    };
    clear_failures(&state, user.id).await?;
    let (st, sid, pin) = (state.clone(), user.session_id, body.pin);
    blocking(move || open_session(&st, &crypto, sid, uid, &pin, key)).await?;
    audit(&state.pool, Some(user.id), Some(&user.email), "vault_opened", &client, Some("phrase")).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct PinBody {
    pub pin: String,
}

pub async fn unlock_pin(State(state): State<AppState>, user: CurrentUser, client: Client, Json(body): Json<PinBody>) -> AppResult<StatusCode> {
    require_manager(&user)?;
    let crypto = crypto(&state)?;
    let row = require_vault(&state, user.id).await?;
    ensure_not_locked(&row)?;
    let (salt, wrapped) = state
        .vault_sessions
        .with(|m| m.get(&user.session_id).filter(|e| e.user_id == user.id).map(|e| (e.pin_salt, e.pin_wrapped.clone())))
        .ok_or(AppError::VaultLocked)?;
    let uid = user.id;
    let pin = zeroize::Zeroizing::new(body.pin);
    let key = blocking(move || {
        let kek = crypto.derive_quick(pin.as_bytes(), &salt);
        vc::unwrap(&kek, &wrapped, &vc::aad_wrap("session-pin", uid))
    })
    .await?;
    let sid = user.session_id;
    let outcome = state.vault_sessions.with(|m| {
        let e = m.get_mut(&sid)?;
        match key {
            Some(k) => {
                e.open = Some(k);
                e.pin_failures = 0;
                e.last_use = Instant::now();
                Some(true)
            }
            None => {
                e.pin_failures += 1;
                if e.pin_failures >= MAX_PIN_FAILURES {
                    m.remove(&sid);
                }
                Some(false)
            }
        }
    });
    match outcome {
        Some(true) => {
            audit(&state.pool, Some(user.id), Some(&user.email), "vault_opened", &client, Some("pin")).await?;
            Ok(StatusCode::NO_CONTENT)
        }
        Some(false) => {
            audit(&state.pool, Some(user.id), Some(&user.email), "vault_pin_failed", &client, None).await?;
            let still = state.vault_sessions.state(sid, user.id, state.config.vault_idle) != OpenState::Locked;
            Err(AppError::BadRequest(if still {
                "Code PIN incorrect.".into()
            } else {
                "Code PIN incorrect. Pour votre sécurité, le coffre demande maintenant votre phrase secrète.".into()
            }))
        }
        None => Err(AppError::VaultLocked),
    }
}

pub async fn lock(State(state): State<AppState>, user: CurrentUser) -> AppResult<StatusCode> {
    require_manager(&user)?;
    state.vault_sessions.lock(user.session_id);
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------------------
// Items.

#[derive(Serialize, Deserialize, Default)]
struct ItemData {
    kind: String,
    title: String,
    username: Option<String>,
    password: Option<String>,
    url: Option<String>,
    notes: Option<String>,
}

impl Drop for ItemData {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        if let Some(p) = self.password.as_mut() {
            p.zeroize();
        }
        if let Some(n) = self.notes.as_mut() {
            n.zeroize();
        }
    }
}

#[derive(FromRow)]
struct ItemRow {
    id: Uuid,
    ciphertext: Vec<u8>,
    updated_at: OffsetDateTime,
}

fn decrypt(key: &DataKey, user: Uuid, row: &ItemRow) -> AppResult<ItemData> {
    let plain = vc::open(key, &row.ciphertext, &vc::aad_item(user, row.id))
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("vault item {} does not decrypt", row.id)))?;
    serde_json::from_slice(&plain).map_err(|e| AppError::Internal(e.into()))
}

fn encrypt(key: &DataKey, user: Uuid, id: Uuid, data: &ItemData) -> AppResult<Vec<u8>> {
    let plain = zeroize::Zeroizing::new(serde_json::to_vec(data).map_err(|e| AppError::Internal(e.into()))?);
    Ok(vc::seal(key, &plain, &vc::aad_item(user, id)))
}

fn summary(id: Uuid, d: &ItemData, updated_at: OffsetDateTime) -> Value {
    json!({
        "id": id,
        "kind": d.kind,
        "title": d.title,
        "username": d.username,
        "url": d.url,
        "notes": d.notes,
        "has_password": d.password.as_deref().is_some_and(|p| !p.is_empty()),
        "updated_at": updated_at.format(&time::format_description::well_known::Rfc3339).unwrap_or_default(),
    })
}

pub async fn list_items(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<Value>> {
    require_manager(&user)?;
    let key = state.vault_sessions.key(user.session_id, user.id, state.config.vault_idle)?;
    let rows: Vec<ItemRow> = sqlx::query_as("SELECT id, ciphertext, updated_at FROM vault_items WHERE user_id = $1")
        .bind(user.id)
        .fetch_all(&state.pool)
        .await?;
    let mut items = Vec::with_capacity(rows.len());
    for r in &rows {
        let d = decrypt(&key, user.id, r)?;
        items.push((d.title.to_lowercase(), summary(r.id, &d, r.updated_at)));
    }
    items.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(Json(json!({ "items": items.into_iter().map(|(_, v)| v).collect::<Vec<_>>() })))
}

async fn fetch_item(state: &AppState, user: Uuid, id: Uuid) -> AppResult<ItemRow> {
    sqlx::query_as("SELECT id, ciphertext, updated_at FROM vault_items WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::NotFound)
}

pub async fn reveal(State(state): State<AppState>, user: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    require_manager(&user)?;
    let key = state.vault_sessions.key(user.session_id, user.id, state.config.vault_idle)?;
    let row = fetch_item(&state, user.id, id).await?;
    let d = decrypt(&key, user.id, &row)?;
    audit(&state.pool, Some(user.id), Some(&user.email), "vault_reveal", &client, Some(&id.to_string())).await?;
    Ok(Json(json!({ "password": d.password.clone().unwrap_or_default() })))
}

#[derive(Deserialize)]
pub struct ItemBody {
    pub kind: String,
    pub title: String,
    pub username: Option<String>,
    /// On update, absent means "keep the current password".
    pub password: Option<String>,
    pub url: Option<String>,
    pub notes: Option<String>,
}

fn validate_item(body: ItemBody, current: Option<&ItemData>) -> AppResult<ItemData> {
    let kind = super::one_of(&body.kind, &["acces", "note"], "Type")?;
    let url = opt_text(body.url, 500, "Adresse")?;
    if let Some(u) = &url
        && !super::shortcuts::valid_url(u)
    {
        return Err(AppError::BadRequest("L'adresse doit commencer par https:// ou http://.".into()));
    }
    let password = match body.password {
        Some(p) if p.chars().count() > 500 => return Err(AppError::BadRequest("Mot de passe : 500 caractères au plus.".into())),
        Some(p) => (!p.is_empty()).then_some(p),
        None => current.and_then(|c| c.password.clone()),
    };
    Ok(ItemData {
        kind,
        title: req_text(body.title, 150, "Le nom")?,
        username: opt_text(body.username, 200, "Identifiant")?,
        password,
        url,
        notes: opt_text(body.notes, 4000, "Notes")?,
    })
}

pub async fn create_item(State(state): State<AppState>, user: CurrentUser, client: Client, Json(body): Json<ItemBody>) -> AppResult<(StatusCode, Json<Value>)> {
    require_manager(&user)?;
    let key = state.vault_sessions.key(user.session_id, user.id, state.config.vault_idle)?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM vault_items WHERE user_id = $1").bind(user.id).fetch_one(&state.pool).await?;
    if count >= MAX_ITEMS {
        return Err(AppError::BadRequest(format!("Le coffre-fort est limité à {MAX_ITEMS} éléments.")));
    }
    let data = validate_item(body, None)?;
    let id = Uuid::new_v4();
    let sealed = encrypt(&key, user.id, id, &data)?;
    let updated_at: OffsetDateTime = sqlx::query_scalar(
        "INSERT INTO vault_items (id, user_id, ciphertext) VALUES ($1, $2, $3) RETURNING updated_at",
    )
    .bind(id)
    .bind(user.id)
    .bind(&sealed)
    .fetch_one(&state.pool)
    .await?;
    audit(&state.pool, Some(user.id), Some(&user.email), "vault_item_added", &client, Some(&id.to_string())).await?;
    Ok((StatusCode::CREATED, Json(summary(id, &data, updated_at))))
}

pub async fn update_item(
    State(state): State<AppState>,
    user: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(body): Json<ItemBody>,
) -> AppResult<Json<Value>> {
    require_manager(&user)?;
    let key = state.vault_sessions.key(user.session_id, user.id, state.config.vault_idle)?;
    let row = fetch_item(&state, user.id, id).await?;
    let current = decrypt(&key, user.id, &row)?;
    let data = validate_item(body, Some(&current))?;
    let sealed = encrypt(&key, user.id, id, &data)?;
    let updated_at: OffsetDateTime =
        sqlx::query_scalar("UPDATE vault_items SET ciphertext = $3, updated_at = now() WHERE id = $1 AND user_id = $2 RETURNING updated_at")
            .bind(id)
            .bind(user.id)
            .bind(&sealed)
            .fetch_one(&state.pool)
            .await?;
    audit(&state.pool, Some(user.id), Some(&user.email), "vault_item_changed", &client, Some(&id.to_string())).await?;
    Ok(Json(summary(id, &data, updated_at)))
}

pub async fn delete_item(State(state): State<AppState>, user: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    require_manager(&user)?;
    state.vault_sessions.key(user.session_id, user.id, state.config.vault_idle)?;
    let r = sqlx::query("DELETE FROM vault_items WHERE id = $1 AND user_id = $2").bind(id).bind(user.id).execute(&state.pool).await?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    audit(&state.pool, Some(user.id), Some(&user.email), "vault_item_deleted", &client, Some(&id.to_string())).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------------------
// Settings: PIN, passphrase, recovery, reset, journal.

#[derive(Deserialize)]
pub struct ChangePinBody {
    pub current_pin: String,
    pub new_pin: String,
}

pub async fn change_pin(State(state): State<AppState>, user: CurrentUser, client: Client, Json(body): Json<ChangePinBody>) -> AppResult<Json<Value>> {
    require_manager(&user)?;
    let crypto = crypto(&state)?;
    let key = state.vault_sessions.key(user.session_id, user.id, state.config.vault_idle)?;
    state.limiter.hit("vault_change_pin", &user.id.to_string(), 5, Duration::from_secs(15 * 60)).await?;
    let row = require_vault(&state, user.id).await?;
    check_pin(&body.new_pin)?;
    let (c, cur, hash) = (crypto.clone(), body.current_pin.clone(), row.pin_hash.clone());
    if !blocking(move || c.verify_pin(&cur, &hash)).await? {
        audit(&state.pool, Some(user.id), Some(&user.email), "vault_pin_failed", &client, None).await?;
        return Err(AppError::BadRequest("Le code PIN actuel est incorrect.".into()));
    }
    let (c, pin) = (crypto.clone(), body.new_pin.clone());
    let hash = blocking(move || c.hash_pin(&pin)).await?.map_err(AppError::Internal)?;
    sqlx::query("UPDATE vaults SET pin_hash = $2, updated_at = now() WHERE user_id = $1").bind(user.id).bind(&hash).execute(&state.pool).await?;
    // Other sessions knew the old PIN: they will ask for the passphrase again.
    state.vault_sessions.forget_user(user.id, Some(user.session_id));
    let (st, sid, uid, pin) = (state.clone(), user.session_id, user.id, body.new_pin);
    blocking(move || open_session(&st, &crypto, sid, uid, &pin, key)).await?;
    audit(&state.pool, Some(user.id), Some(&user.email), "vault_pin_changed", &client, None).await?;
    notify(&state, &user, "Code PIN du coffre-fort modifié", "Le code PIN de votre coffre-fort vient d'être modifié.");
    Ok(Json(json!({ "message": "Code PIN modifié." })))
}

#[derive(Deserialize)]
pub struct ChangePassphraseBody {
    pub current_passphrase: String,
    pub new_passphrase: String,
}

pub async fn change_passphrase(
    State(state): State<AppState>,
    user: CurrentUser,
    client: Client,
    Json(body): Json<ChangePassphraseBody>,
) -> AppResult<Json<Value>> {
    require_manager(&user)?;
    let crypto = crypto(&state)?;
    let key = state.vault_sessions.key(user.session_id, user.id, state.config.vault_idle)?;
    let row = require_vault(&state, user.id).await?;
    ensure_not_locked(&row)?;
    check_passphrase(&body.new_passphrase, &user)?;
    if body.new_passphrase == body.current_passphrase {
        return Err(AppError::BadRequest("La nouvelle phrase secrète doit être différente de l'actuelle.".into()));
    }
    let (c, uid, salt, wrapped) = (crypto.clone(), user.id, row.pass_salt.clone(), row.pass_wrapped.clone());
    let cur = zeroize::Zeroizing::new(body.current_passphrase);
    let ok = blocking(move || {
        let kek = c.derive_strong(cur.as_bytes(), &salt);
        vc::unwrap(&kek, &wrapped, &vc::aad_wrap("pass", uid)).is_some()
    })
    .await?;
    if !ok {
        return Err(record_failure(&state, &user, &client, &row, "vault_passphrase_failed").await?);
    }
    let wraps = new_wraps(&crypto, user.id, &key, body.new_passphrase).await?;
    sqlx::query(
        "UPDATE vaults SET pass_salt = $2, pass_wrapped = $3, recovery_salt = $4, recovery_wrapped = $5,
                failed_attempts = 0, updated_at = now() WHERE user_id = $1",
    )
    .bind(user.id)
    .bind(&wraps.pass_salt[..])
    .bind(&wraps.pass_wrapped)
    .bind(&wraps.recovery_salt[..])
    .bind(&wraps.recovery_wrapped)
    .execute(&state.pool)
    .await?;
    audit(&state.pool, Some(user.id), Some(&user.email), "vault_passphrase_changed", &client, None).await?;
    notify(&state, &user, "Phrase secrète du coffre-fort modifiée", "La phrase secrète de votre coffre-fort vient d'être modifiée, et une nouvelle clé de secours a été créée.");
    Ok(Json(json!({ "recovery_code": *wraps.recovery_code })))
}

#[derive(Deserialize)]
pub struct RecoverBody {
    pub recovery_code: String,
    pub new_passphrase: String,
    pub new_pin: String,
}

pub async fn recover(State(state): State<AppState>, user: CurrentUser, client: Client, Json(body): Json<RecoverBody>) -> AppResult<Json<Value>> {
    require_manager(&user)?;
    let crypto = crypto(&state)?;
    let row = require_vault(&state, user.id).await?;
    ensure_not_locked(&row)?;
    check_passphrase(&body.new_passphrase, &user)?;
    check_pin(&body.new_pin)?;
    let (c, uid, salt, wrapped) = (crypto.clone(), user.id, row.recovery_salt.clone(), row.recovery_wrapped.clone());
    let code = vc::normalize_recovery_code(&body.recovery_code);
    let key = blocking(move || {
        let kek = c.derive_strong(code.as_bytes(), &salt);
        vc::unwrap(&kek, &wrapped, &vc::aad_wrap("recovery", uid))
    })
    .await?;
    let Some(key) = key else {
        return Err(record_failure(&state, &user, &client, &row, "vault_recovery_failed").await?);
    };
    let wraps = new_wraps(&crypto, user.id, &key, body.new_passphrase).await?;
    let (c, pin) = (crypto.clone(), body.new_pin.clone());
    let pin_hash = blocking(move || c.hash_pin(&pin)).await?.map_err(AppError::Internal)?;
    sqlx::query(
        "UPDATE vaults SET pass_salt = $2, pass_wrapped = $3, recovery_salt = $4, recovery_wrapped = $5, pin_hash = $6,
                failed_attempts = 0, locked_until = NULL, updated_at = now() WHERE user_id = $1",
    )
    .bind(user.id)
    .bind(&wraps.pass_salt[..])
    .bind(&wraps.pass_wrapped)
    .bind(&wraps.recovery_salt[..])
    .bind(&wraps.recovery_wrapped)
    .bind(&pin_hash)
    .execute(&state.pool)
    .await?;
    state.vault_sessions.forget_user(user.id, None);
    let (st, sid, pin) = (state.clone(), user.session_id, body.new_pin);
    blocking(move || open_session(&st, &crypto, sid, uid, &pin, key)).await?;
    audit(&state.pool, Some(user.id), Some(&user.email), "vault_recovered", &client, None).await?;
    notify(&state, &user, "Coffre-fort rouvert avec la clé de secours", "Votre coffre-fort vient d'être rouvert avec la clé de secours : la phrase secrète, le code PIN et la clé de secours ont été remplacés.");
    Ok(Json(json!({ "recovery_code": *wraps.recovery_code })))
}

#[derive(Deserialize)]
pub struct ResetBody {
    pub account_password: String,
    pub confirm: String,
}

/// Erases the vault and everything in it, when both the passphrase and the recovery code are lost.
pub async fn reset(State(state): State<AppState>, user: CurrentUser, client: Client, Json(body): Json<ResetBody>) -> AppResult<StatusCode> {
    require_manager(&user)?;
    if body.confirm.trim() != "EFFACER" {
        return Err(AppError::BadRequest("Tapez EFFACER pour confirmer.".into()));
    }
    check_account_password(&state, &user, &client, &body.account_password).await?;
    let r = sqlx::query("DELETE FROM vaults WHERE user_id = $1").bind(user.id).execute(&state.pool).await?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    state.vault_sessions.forget_user(user.id, None);
    audit(&state.pool, Some(user.id), Some(&user.email), "vault_erased", &client, None).await?;
    notify(&state, &user, "Votre coffre-fort CIACEMS a été effacé", "Votre coffre-fort et tout son contenu viennent d'être effacés définitivement.");
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize, FromRow)]
pub struct Event {
    pub kind: String,
    pub ip: String,
    pub user_agent: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

pub async fn events(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<Value>> {
    require_manager(&user)?;
    state.vault_sessions.key(user.session_id, user.id, state.config.vault_idle)?;
    let events: Vec<Event> = sqlx::query_as(
        "SELECT kind, ip, user_agent, created_at FROM auth_events
         WHERE user_id = $1 AND kind LIKE 'vault%' ORDER BY created_at DESC LIMIT 40",
    )
    .bind(user.id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({ "events": events })))
}
