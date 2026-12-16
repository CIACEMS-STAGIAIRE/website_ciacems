//! The journal: who did what. Lines live in `auth_events`; the administrator reads them here.
//! Nothing in the application changes or deletes a line (only the 400-day clean-up does).

use axum::{
    Json,
    extract::{Query, State},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    security::client::Client,
    state::AppState,
    users::{self, Role},
};

const PAGE: i64 = 50;

/// Types offered by the journal filter.
pub const GROUPS: &[&str] = &[
    "connexions",
    "comptes",
    "coffre",
    "parapheur",
    "documents",
    "depenses",
    "ventes",
    "conges",
    "courriers",
    "projets",
    "sauvegardes",
    "autres",
];

/// Records an action that has already succeeded. A failure to write is logged, never returned:
/// the action itself must not be undone or reported as failed because of the journal.
pub async fn trace(
    state: &AppState,
    me: &CurrentUser,
    client: &Client,
    kind: &str,
    detail: impl Into<String>,
) {
    let detail = detail.into();
    if let Err(e) = users::audit(&state.pool, Some(me.id), None, kind, client, Some(&detail)).await
    {
        tracing::warn!(kind, error = %e, "journal line not written");
    }
}

/// An amount as the journal writes it: « 1 250 000 FCFA ».
pub fn fcfa(n: i64) -> String {
    format!("{} FCFA", crate::modules::sales::money::group(n).replace('\u{202f}', " "))
}

/// The type of an action, for the filter.
pub fn group_of(kind: &str) -> &'static str {
    let starts = |p: &[&str]| p.iter().any(|x| kind.starts_with(x));
    if kind == "document_signed" || starts(&["signature_"]) {
        "parapheur"
    } else if starts(&["login_", "otp_", "reset_", "password_", "session"])
        || matches!(kind, "logout" | "account_locked")
    {
        "connexions"
    } else if starts(&["user_"])
        || matches!(
            kind,
            "email_changed"
                | "invite_resent"
                | "staff_updated"
                | "remise_a_zero"
                | "delete_password_failed"
        )
    {
        "comptes"
    } else if starts(&["vault_"]) {
        "coffre"
    } else if starts(&["document_"]) {
        "documents"
    } else if starts(&["expense_", "depense_"]) {
        "depenses"
    } else if starts(&["sale_", "payment_", "billing_"]) {
        "ventes"
    } else if starts(&["leave_", "holiday_"]) {
        "conges"
    } else if starts(&["letter_"]) {
        "courriers"
    } else if starts(&["project_"]) {
        "projets"
    } else if starts(&["backup_", "drive_"]) {
        "sauvegardes"
    } else {
        "autres"
    }
}

#[derive(Deserialize)]
pub struct JournalQuery {
    pub user_id: Option<Uuid>,
    pub group: Option<String>,
    pub from: Option<Date>,
    pub to: Option<Date>,
    pub q: Option<String>,
    pub page: Option<i64>,
}

#[derive(Serialize, FromRow)]
pub struct Event {
    pub id: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    pub user_id: Option<Uuid>,
    pub person: Option<String>,
    pub kind: String,
    #[sqlx(skip)]
    pub group: &'static str,
    pub detail: Option<String>,
    pub ip: String,
}

/// Journal lines, newest first, 50 per page.
pub async fn list(
    State(state): State<AppState>,
    me: CurrentUser,
    Query(q): Query<JournalQuery>,
) -> AppResult<Json<Value>> {
    me.require(Role::Admin)?;
    let kinds: Option<Vec<String>> = match q.group.as_deref().filter(|g| !g.is_empty()) {
        None => None,
        Some(g) if GROUPS.contains(&g) => {
            let all: Vec<String> = sqlx::query_scalar("SELECT DISTINCT kind FROM auth_events")
                .fetch_all(&state.pool)
                .await?;
            Some(all.into_iter().filter(|k| group_of(k) == g).collect())
        }
        Some(_) => return Err(AppError::BadRequest("Type inconnu.".into())),
    };
    let search =
        q.q.map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .map(|s| {
                format!(
                    "%{}%",
                    s.replace('\\', "\\\\")
                        .replace('%', "\\%")
                        .replace('_', "\\_")
                )
            });
    let page = q.page.unwrap_or(1).clamp(1, 100_000);
    let mut rows: Vec<Event> = sqlx::query_as(
        "SELECT e.id, e.created_at, e.user_id, coalesce(u.full_name, e.email) AS person, e.kind,
                CASE WHEN e.kind LIKE 'vault%' THEN NULL ELSE e.detail END AS detail, e.ip
         FROM auth_events e LEFT JOIN users u ON u.id = e.user_id
         WHERE ($1::uuid IS NULL OR e.user_id = $1)
           AND ($2::text[] IS NULL OR e.kind = ANY($2))
           AND ($3::date IS NULL OR (e.created_at AT TIME ZONE 'Africa/Abidjan')::date >= $3)
           AND ($4::date IS NULL OR (e.created_at AT TIME ZONE 'Africa/Abidjan')::date <= $4)
           AND ($5::text IS NULL OR lower(coalesce(CASE WHEN e.kind LIKE 'vault%' THEN NULL ELSE e.detail END, '') || ' '
                || coalesce(u.full_name, e.email, '')) LIKE $5)
         ORDER BY e.created_at DESC, e.id DESC
         LIMIT $6 OFFSET $7",
    )
    .bind(q.user_id)
    .bind(kinds)
    .bind(q.from)
    .bind(q.to)
    .bind(search)
    .bind(PAGE + 1)
    .bind((page - 1) * PAGE)
    .fetch_all(&state.pool)
    .await?;
    let has_more = rows.len() as i64 > PAGE;
    rows.truncate(PAGE as usize);
    for r in &mut rows {
        r.group = group_of(&r.kind);
    }
    Ok(Json(json!({ "events": rows, "has_more": has_more })))
}

#[derive(Serialize, FromRow)]
struct Person {
    id: Uuid,
    full_name: String,
}

/// Every account, active or not, for the person filter.
pub async fn people(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    me.require(Role::Admin)?;
    let people: Vec<Person> =
        sqlx::query_as("SELECT id, full_name FROM users ORDER BY lower(full_name)")
            .fetch_all(&state.pool)
            .await?;
    Ok(Json(json!({ "people": people })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups() {
        for (kind, group) in [
            ("login_success", "connexions"),
            ("logout", "connexions"),
            ("session_revoked", "connexions"),
            ("sessions_revoked_others", "connexions"),
            ("password_changed", "connexions"),
            ("user_deleted", "comptes"),
            ("staff_updated", "comptes"),
            ("vault_opened", "coffre"),
            ("document_signed", "parapheur"),
            ("signature_refused", "parapheur"),
            ("document_deleted", "documents"),
            ("depense_piece_ouverte", "depenses"),
            ("expense_sent", "depenses"),
            ("payment_added", "ventes"),
            ("billing_settings_changed", "ventes"),
            ("holiday_added", "conges"),
            ("letter_validated", "courriers"),
            ("project_deleted", "projets"),
            ("backup_failed", "sauvegardes"),
            ("drive_connected", "sauvegardes"),
            ("inconnu", "autres"),
        ] {
            assert_eq!(group_of(kind), group, "{kind}");
            assert!(GROUPS.contains(&group));
        }
    }
}
