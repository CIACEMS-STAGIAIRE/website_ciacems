//! Nightly encrypted backups of the ERP to the office Google Drive: the database dump
//! and the documents volume, one age-encrypted tar streamed to a Drive folder, with a
//! 7 days / 4 weeks / 6 months retention, journal lines and e-mail alerts.

pub mod archive;
pub mod drive;
pub mod retention;
pub mod routes;

use std::{net::IpAddr, path::PathBuf, time::Duration};

use anyhow::Context;
use sqlx::PgPool;
use time::{OffsetDateTime, Time};
use uuid::Uuid;
use zeroize::Zeroizing;

use self::drive::{Drive, DriveError};
use crate::{
    config::Config,
    error::{AppError, AppResult},
    mail::templates,
    security::{client::Client, crypto::sha256, vault_crypto},
    state::AppState,
    users,
};

/// Work folder inside the documents volume, never itself archived.
const WORK: &str = ".sauvegarde-en-cours";
const TOKEN_AAD: &[u8] = b"drive-refresh-token";
const NIGHT: Time = time::macros::time!(2:00);

/// The variables the backups need and are not set.
pub fn missing(config: &Config) -> Vec<&'static str> {
    let mut m = Vec::new();
    if config.google_client_id.is_none() {
        m.push("GOOGLE_CLIENT_ID");
    }
    if config.google_client_secret.is_none() {
        m.push("GOOGLE_CLIENT_SECRET");
    }
    if config.backup_age_recipient.is_none() {
        m.push("BACKUP_AGE_RECIPIENT");
    }
    if config.vault_key.is_none() {
        m.push("VAULT_KEY");
    }
    m
}

pub(crate) fn require_configured(config: &Config) -> AppResult<()> {
    let m = missing(config);
    if m.is_empty() {
        Ok(())
    } else {
        Err(AppError::BadRequest(format!(
            "Sauvegarde non configurée : {}.",
            m.join(", ")
        )))
    }
}

/// The key the Drive refresh token is sealed with, derived from VAULT_KEY.
fn token_key(config: &Config) -> AppResult<[u8; 32]> {
    let secret = config
        .vault_key
        .as_ref()
        .ok_or_else(|| AppError::BadRequest("Sauvegarde non configurée : VAULT_KEY.".into()))?;
    let mut input = b"ciacems-drive-token-v1".to_vec();
    input.extend_from_slice(secret);
    let digest = sha256(&input);
    input.fill(0);
    let mut key = [0u8; 32];
    key.copy_from_slice(&digest);
    Ok(key)
}

pub(crate) fn seal_token(config: &Config, token: &str) -> AppResult<Vec<u8>> {
    Ok(vault_crypto::seal(
        &token_key(config)?,
        token.as_bytes(),
        TOKEN_AAD,
    ))
}

fn open_token(config: &Config, sealed: &[u8]) -> anyhow::Result<Zeroizing<String>> {
    let key = token_key(config).map_err(|_| anyhow::anyhow!("VAULT_KEY absente"))?;
    let plain = vault_crypto::open(&key, sealed, TOKEN_AAD).ok_or_else(|| {
        anyhow::anyhow!(
            "Accès au Drive illisible (VAULT_KEY changée ?) : reconnectez Google Drive."
        )
    })?;
    Ok(Zeroizing::new(String::from_utf8_lossy(&plain).into_owned()))
}

/// The client written in the journal for what the server does on its own.
fn server_client() -> Client {
    Client {
        ip: IpAddr::from([127, 0, 0, 1]),
        user_agent: "ERP (sauvegarde automatique)".into(),
    }
}

async fn connected(
    pool: &PgPool,
) -> AppResult<
    Option<(
        String,
        Vec<u8>,
        Option<String>,
        OffsetDateTime,
        Option<time::Date>,
    )>,
> {
    Ok(sqlx::query_as("SELECT account_email, refresh_sealed, folder_id, connected_at, stale_alert_on FROM drive_connection WHERE id = 1")
        .fetch_optional(pool)
        .await?)
}

/// Starts a backup in the background and returns its id.
pub async fn start(
    state: &AppState,
    trigger: &str,
    by: Option<Uuid>,
    client: Client,
    now: OffsetDateTime,
) -> AppResult<Uuid> {
    require_configured(&state.config)?;
    if connected(&state.pool).await?.is_none() {
        return Err(AppError::BadRequest(
            "Connectez d'abord Google Drive.".into(),
        ));
    }
    let id = Uuid::new_v4();
    let inserted = sqlx::query("INSERT INTO backups (id, trigger, status, started_at, started_by) VALUES ($1, $2, 'en_cours', $3, $4)")
        .bind(id)
        .bind(trigger)
        .bind(now)
        .bind(by)
        .execute(&state.pool)
        .await;
    match inserted {
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            return Err(AppError::Conflict(
                "Une sauvegarde est déjà en cours.".into(),
            ));
        }
        r => r?,
    };
    let state = state.clone();
    tokio::spawn(async move { run(&state, id, by, client).await });
    Ok(id)
}

/// What a finished backup left on the Drive.
struct Done {
    file_id: String,
    name: String,
    size: u64,
}

async fn run(state: &AppState, id: Uuid, by: Option<Uuid>, client: Client) {
    let work = state.config.documents_dir.join(WORK).join(id.to_string());
    let outcome = attempt(state, &work).await;
    let _ = tokio::fs::remove_dir_all(&work).await;
    // The line is closed last: whoever waits on it sees the e-mails, journal and pruning done.
    match outcome {
        Ok(done) => {
            if let Err(e) = prune(state).await {
                tracing::warn!(error = %e, "old backups not pruned");
            }
            journal(
                state,
                by,
                &client,
                "backup_succeeded",
                &format!("{} — {}", done.name, archive::size_label(done.size)),
            )
            .await;
            let saved = sqlx::query(
                "UPDATE backups SET status = 'reussie', finished_at = now(), size_bytes = $2, file_name = $3, drive_file_id = $4 WHERE id = $1",
            )
            .bind(id)
            .bind(done.size as i64)
            .bind(&done.name)
            .bind(&done.file_id)
            .execute(&state.pool)
            .await;
            if let Err(e) = saved {
                tracing::error!(error = %e, "backup row not updated");
            }
        }
        Err(reason) => {
            tracing::warn!(reason = %reason, "backup failed");
            journal(state, by, &client, "backup_failed", &reason).await;
            alert_admins(state, |to, name| {
                templates::backup_failed(to, name, &reason)
            })
            .await;
            let saved = sqlx::query("UPDATE backups SET status = 'echouee', finished_at = now(), error = $2 WHERE id = $1")
                .bind(id)
                .bind(&reason)
                .execute(&state.pool)
                .await;
            if let Err(e) = saved {
                tracing::error!(error = %e, "backup row not updated");
            }
        }
    }
}

async fn journal(state: &AppState, by: Option<Uuid>, client: &Client, kind: &str, detail: &str) {
    if let Err(e) = users::audit(&state.pool, by, None, kind, client, Some(detail)).await {
        tracing::warn!(kind, error = %e, "journal line not written");
    }
}

async fn alert_admins(state: &AppState, email: impl Fn(&str, &str) -> crate::mail::Email) {
    let admins: Vec<(String, String)> = sqlx::query_as(
        "SELECT email, full_name FROM users WHERE role = 'admin' AND is_active ORDER BY email",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();
    for (to, name) in admins {
        state.mailer.send(email(&to, &name));
    }
}

/// Dump, then archive and upload; one more full try if the upload fails.
/// The error is the reason shown to the administrator.
async fn attempt(state: &AppState, work: &PathBuf) -> Result<Done, String> {
    let config = &state.config;
    let fail = |e: anyhow::Error| format!("{e:#}");
    let drive = Drive::new(config).ok_or("Sauvegarde non configurée.")?;
    let recipient = config
        .backup_age_recipient
        .clone()
        .ok_or("Sauvegarde non configurée : BACKUP_AGE_RECIPIENT.")?;
    let (_, sealed, folder, _, _) = connected(&state.pool)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Google Drive n'est plus connecté.")?;
    let refresh = open_token(config, &sealed).map_err(fail)?;
    tokio::fs::create_dir_all(work)
        .await
        .map_err(|e| format!("dossier de travail : {e}"))?;
    restrict(work).await;
    let dump = work.join(archive::DUMP);
    crate::reset::dump_database(&config.database_url, &dump)
        .await
        .map_err(fail)?;
    let dump_bytes = tokio::fs::metadata(&dump)
        .await
        .map(|m| m.len())
        .unwrap_or(0);
    let now = OffsetDateTime::now_utc();
    tokio::fs::write(work.join(archive::README), archive::readme(now, dump_bytes))
        .await
        .map_err(|e| format!("lisez-moi : {e}"))?;
    let name = format!(
        "erp-ciacems-{:04}-{:02}-{:02}-{:02}{:02}.tar.age",
        now.year(),
        now.month() as u8,
        now.day(),
        now.hour(),
        now.minute()
    );
    let mut last = String::new();
    for round in 0..2 {
        if round > 0 {
            tokio::time::sleep(Duration::from_millis(config.backup_retry_ms * 4)).await;
        }
        let mut access = match drive.access_token(&refresh).await {
            Ok(a) => a,
            Err(DriveError::Revoked) => return Err(DriveError::Revoked.to_string()),
            Err(e) => {
                last = e.to_string();
                continue;
            }
        };
        let folder_id = match drive.ensure_folder(&access, folder.as_deref()).await {
            Ok(f) => f,
            Err(e) => {
                last = fail(e);
                continue;
            }
        };
        let _ = sqlx::query("UPDATE drive_connection SET folder_id = $1 WHERE id = 1")
            .bind(&folder_id)
            .execute(&state.pool)
            .await;
        let (chunks, task) = archive::encrypted(
            work,
            &config.documents_dir,
            &recipient,
            config.backup_chunk_bytes,
        )
        .map_err(fail)?;
        let uploaded = drive
            .upload(
                &refresh,
                &mut access,
                &folder_id,
                &name,
                chunks,
                config.backup_retry_ms,
            )
            .await;
        let archived = task.await.map_err(|e| e.to_string())?;
        // A failed upload stops the archive too: its error is the consequence, not the cause.
        match (uploaded, archived) {
            (Ok(f), Ok(())) => {
                return Ok(Done {
                    file_id: f.id,
                    name: f.name,
                    size: f.size,
                });
            }
            (Ok(_), Err(e)) => return Err(fail(e)),
            (Err(e), _) => last = fail(e),
        }
    }
    Err(last)
}

#[cfg(unix)]
async fn restrict(dir: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = tokio::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).await;
}

#[cfg(not(unix))]
async fn restrict(_dir: &std::path::Path) {}

/// Applies the retention rule to the backup folder.
async fn prune(state: &AppState) -> anyhow::Result<()> {
    let drive = Drive::new(&state.config).context("non configuré")?;
    let (_, sealed, folder, _, _) = connected(&state.pool)
        .await?
        .context("Drive non connecté")?;
    let folder = folder.context("dossier inconnu")?;
    let refresh = open_token(&state.config, &sealed)?;
    let access = drive.access_token(&refresh).await?;
    let files = drive.list(&access, &folder).await?;
    let mut gone = Vec::new();
    for id in retention::to_delete(&files) {
        drive.delete(&access, &id).await?;
        gone.push(id);
    }
    if !gone.is_empty() {
        sqlx::query("UPDATE backups SET deleted_at = now() WHERE drive_file_id = ANY($1)")
            .bind(&gone)
            .execute(&state.pool)
            .await?;
    }
    Ok(())
}

/// At start-up: a backup still "running" was cut by the restart. Its work
/// folder holds the database dump in clear: it goes first.
pub async fn recover(state: &AppState) -> anyhow::Result<()> {
    let work = state.config.documents_dir.join(WORK);
    match tokio::fs::remove_dir_all(&work).await {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e).context("dossier de travail de la sauvegarde"),
    }
    sqlx::query("UPDATE backups SET status = 'echouee', finished_at = now(), error = 'Interrompue (redémarrage du serveur).' WHERE status = 'en_cours'")
        .execute(&state.pool)
        .await?;
    Ok(())
}

/// Called every minute: the nightly backup from 02:00, and the 48-hour alert.
pub async fn tick(state: &AppState, now: OffsetDateTime) {
    if !missing(&state.config).is_empty() {
        return;
    }
    let Ok(Some((_, _, _, connected_at, alerted_on))) = connected(&state.pool).await else {
        return;
    };
    let today = now.date();
    if now.time() >= NIGHT {
        let done_tonight: Result<bool, _> = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM backups WHERE trigger = 'nuit' AND started_at >= $1 AND started_at < $1 + interval '1 day')",
        )
        .bind(today.midnight().assume_utc())
        .fetch_one(&state.pool)
        .await;
        if matches!(done_tonight, Ok(false)) {
            match start(state, "nuit", None, server_client(), now).await {
                Ok(_) | Err(AppError::Conflict(_)) => {}
                Err(e) => tracing::warn!(error = %e, "nightly backup not started"),
            }
        }
    }
    let limit = now - time::Duration::hours(48);
    if connected_at > limit || alerted_on == Some(today) {
        return;
    }
    let last: Result<Option<OffsetDateTime>, _> =
        sqlx::query_scalar("SELECT max(finished_at) FROM backups WHERE status = 'reussie'")
            .fetch_one(&state.pool)
            .await;
    let Ok(last) = last else { return };
    if last.is_some_and(|t| t > limit) {
        return;
    }
    let since = last.unwrap_or(connected_at);
    let since = format!(
        "le {:02}/{:02}/{} à {:02}:{:02}",
        since.day(),
        since.month() as u8,
        since.year(),
        since.hour(),
        since.minute()
    );
    let _ = sqlx::query("UPDATE drive_connection SET stale_alert_on = $1 WHERE id = 1")
        .bind(today)
        .execute(&state.pool)
        .await;
    journal(
        state,
        None,
        &server_client(),
        "backup_stale",
        &format!("aucune sauvegarde réussie depuis plus de 48 h ({since})"),
    )
    .await;
    alert_admins(state, |to, name| templates::backup_stale(to, name, &since)).await;
}
