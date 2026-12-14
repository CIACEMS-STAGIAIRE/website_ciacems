//! `erp-api remise-a-zero`: clears the trial data before the real start.
//!
//! Every table is either kept or wiped (a test checks that a new table is classified).
//! A backup of the database and of the documents is written first; if it fails, nothing
//! is wiped.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{security::client::Client, state::AppState, users};

/// Accounts, settings and the vaults (real secrets, not trials).
pub const KEPT: &[&str] = &[
    "_sqlx_migrations",
    "users",
    "billing_settings",
    "expense_structures",
    "expense_categories",
    "public_holidays",
    "shortcuts",
    "vaults",
    "vault_items",
    "vault_attachments",
];

/// The trial data, its numbering counters, sessions and the sign-in log.
pub const WIPED: &[&str] = &[
    "activity_reports",
    "agenda_events",
    "agenda_feeds",
    "attendance",
    "auth_events",
    "clients",
    "documents",
    "expense_attachments",
    "expense_counters",
    "expense_lines",
    "expense_orders",
    "leave_adjustments",
    "leave_events",
    "leave_requests",
    "letter_counters",
    "letters",
    "login_challenges",
    "password_tokens",
    "projects",
    "rate_events",
    "reference_counters",
    "sales_counters",
    "sales_documents",
    "sales_events",
    "sales_lines",
    "sales_payments",
    "sessions",
    "signature_events",
    "signature_requests",
    "tasks",
];

/// With `--comptes`: the accounts that go (neither administrator nor vault owner).
const ACCOUNTS_THAT_GO: &str =
    "SELECT id FROM users u WHERE role <> 'admin' AND NOT EXISTS (SELECT 1 FROM vaults v WHERE v.user_id = u.id)";

/// Folders of the documents directory that survive: backups and vault files.
const BACKUPS: &str = ".sauvegardes";
const VAULT: &str = "vault";

pub struct Report {
    pub accounts_deleted: u64,
    pub files_deleted: u64,
}

/// Writes `base.dump` and `documents.tar.gz` into `<documents_dir>/.sauvegardes/<date>/`.
pub async fn backup(state: &AppState, database_url: &str) -> Result<PathBuf> {
    let docs = &state.config.documents_dir;
    let now = OffsetDateTime::now_utc();
    let stamp = format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        now.year(),
        now.month() as u8,
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    );
    let dir = docs.join(BACKUPS).join(stamp);
    tokio::fs::create_dir_all(&dir).await.context("création du dossier de sauvegarde")?;
    let done = async {
        let dump = tokio::process::Command::new("pg_dump")
            .arg("--format=custom")
            .arg("--file")
            .arg(dir.join("base.dump"))
            .arg("--dbname")
            .arg(database_url)
            .output()
            .await
            .context("pg_dump introuvable")?;
        if !dump.status.success() {
            bail!("pg_dump a échoué : {}", String::from_utf8_lossy(&dump.stderr).trim());
        }
        let tar = tokio::process::Command::new("tar")
            .arg("czf")
            .arg(dir.join("documents.tar.gz"))
            .arg(format!("--exclude=./{BACKUPS}"))
            .arg("-C")
            .arg(docs)
            .arg(".")
            .output()
            .await
            .context("tar introuvable")?;
        if !tar.status.success() {
            bail!("l'archive des documents a échoué : {}", String::from_utf8_lossy(&tar.stderr).trim());
        }
        Ok(())
    }
    .await;
    if let Err(e) = done {
        let _ = tokio::fs::remove_dir_all(&dir).await;
        return Err(e);
    }
    Ok(dir)
}

/// Empties the trial tables and files. With `accounts`, only administrators remain.
pub async fn wipe(state: &AppState, accounts: bool) -> Result<Report> {
    let mut tx = state.pool.begin().await?;
    // Table names are this module's constants. No CASCADE: a kept table that depended on
    // a wiped one would make this fail rather than lose data silently.
    sqlx::query(sqlx::AssertSqlSafe(format!("TRUNCATE {}", WIPED.join(", "))))
        .execute(&mut *tx)
        .await
        .context("vidage des tables")?;
    let mut gone: Vec<Uuid> = Vec::new();
    if accounts {
        // A vault holds real secrets: its owner stays, administrator or not.
        gone = sqlx::query_scalar(ACCOUNTS_THAT_GO).fetch_all(&mut *tx).await?;
        sqlx::query("UPDATE users SET created_by = NULL").execute(&mut *tx).await?;
        sqlx::query("DELETE FROM users WHERE id = ANY($1)").bind(&gone).execute(&mut *tx).await?;
    }
    tx.commit().await?;

    let docs = &state.config.documents_dir;
    for id in &gone {
        let _ = tokio::fs::remove_dir_all(docs.join(VAULT).join(id.to_string())).await;
    }
    let mut files_deleted = 0;
    if let Ok(mut entries) = tokio::fs::read_dir(docs).await {
        while let Some(entry) = entries.next_entry().await? {
            let name = entry.file_name();
            if name == BACKUPS || name == VAULT {
                continue;
            }
            files_deleted += count_files(&entry.path());
            if entry.file_type().await?.is_dir() {
                tokio::fs::remove_dir_all(entry.path()).await?;
            } else {
                tokio::fs::remove_file(entry.path()).await?;
            }
        }
    }

    let client = Client { ip: [127, 0, 0, 1].into(), user_agent: "erp-api remise-a-zero".into() };
    let detail = format!("comptes effacés : {}", if accounts { "oui" } else { "non" });
    users::audit(&state.pool, None, None, "remise_a_zero", &client, Some(&detail)).await?;
    Ok(Report { accounts_deleted: gone.len() as u64, files_deleted })
}

/// Backup first; nothing is wiped if it fails.
pub async fn run(state: &AppState, database_url: &str, accounts: bool) -> Result<(PathBuf, Report)> {
    let saved = backup(state, database_url).await?;
    let report = wipe(state, accounts).await?;
    Ok((saved, report))
}

fn count_files(path: &Path) -> u64 {
    match std::fs::read_dir(path) {
        Ok(entries) => entries.flatten().map(|e| count_files(&e.path())).sum(),
        Err(_) => 1,
    }
}
