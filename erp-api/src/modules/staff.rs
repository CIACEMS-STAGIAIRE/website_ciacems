//! Staff records: every member of staff has an account; this adds the HR details.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::{one_of, opt_text, req_text, require_manager, require_roles};
use crate::{
    journal,
    auth::{CurrentUser, handlers::issue_password_token, session},
    error::{AppError, AppResult},
    mail::templates,
    security::client::Client,
    state::AppState,
    users::{self, Role, audit, looks_like_email, normalize_email},
};

const CONTRACTS: &[&str] = &["cdi", "cdd", "stage", "consultant"];

#[derive(Serialize, FromRow)]
pub struct StaffRow {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub role: String,
    pub is_active: bool,
    pub job_title: Option<String>,
    pub department: Option<String>,
    pub phone: Option<String>,
    pub contract: Option<String>,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    pub initials: Option<String>,
    pub open_tasks: i64,
    #[serde(with = "time::serde::rfc3339::option")]
    pub checked_in_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub checked_out_at: Option<OffsetDateTime>,
}

/// List with today's attendance. Visible to the direction and the assistant.
pub async fn list(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    require_roles(&me, &[Role::Admin, Role::Direction, Role::Assistante])?;
    let rows: Vec<StaffRow> = sqlx::query_as(
        "SELECT u.id, u.full_name, u.email, u.role, u.is_active, u.job_title, u.department, u.phone, u.contract,
                u.start_date, u.end_date, u.initials,
                (SELECT count(*) FROM tasks t WHERE t.assignee_id = u.id AND t.status <> 'termine') AS open_tasks,
                a.check_in AS checked_in_at, a.check_out AS checked_out_at
         FROM users u
         LEFT JOIN attendance a ON a.user_id = u.id AND a.day = (now() AT TIME ZONE 'Africa/Abidjan')::date
         ORDER BY u.is_active DESC, lower(u.full_name)",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({ "staff": rows })))
}

#[derive(Deserialize)]
pub struct StaffInput {
    pub full_name: String,
    pub role: Role,
    pub job_title: Option<String>,
    pub department: Option<String>,
    pub phone: Option<String>,
    pub contract: Option<String>,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    /// Printed in expense order numbers. Sent by the staff page with the rest.
    #[serde(default)]
    pub initials: Option<String>,
    /// Absent: unchanged. A new address closes the person's sessions.
    #[serde(default)]
    pub email: Option<String>,
}

/// 2 to 4 letters, stored in capitals; empty clears them.
fn initials(raw: Option<String>) -> AppResult<Option<String>> {
    let Some(v) = raw.map(|v| v.trim().to_uppercase()).filter(|v| !v.is_empty()) else { return Ok(None) };
    if (2..=4).contains(&v.chars().count()) && v.chars().all(|c| c.is_ascii_uppercase()) {
        Ok(Some(v))
    } else {
        Err(AppError::BadRequest("Les initiales comptent 2 à 4 lettres.".into()))
    }
}

/// HR details and role. Administrator only.
pub async fn update(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(i): Json<StaffInput>,
) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    if id == me.id && i.role != Role::Admin {
        return Err(AppError::BadRequest("Vous ne pouvez pas retirer votre propre rôle d'administrateur.".into()));
    }
    if let (Some(s), Some(e)) = (i.start_date, i.end_date)
        && e < s {
            return Err(AppError::BadRequest("La date de fin doit être après la date de début.".into()));
        }
    let contract = match i.contract.as_deref().filter(|c| !c.is_empty()) {
        Some(c) => Some(one_of(c, CONTRACTS, "Contrat")?),
        None => None,
    };
    type Before = (String, String, Option<String>, Option<String>, Option<String>, Option<String>, Option<Date>, Option<Date>, Option<String>);
    let before: Option<Before> = sqlx::query_as(
        "SELECT role, full_name, job_title, department, phone, contract, start_date, end_date, initials FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?;
    let (previous_role, old_name, old_job, old_dept, old_phone, old_contract, old_start, old_end, old_initials) =
        before.ok_or(AppError::NotFound)?;
    // Every field is checked before anything changes: a refused form changes nothing.
    let full_name = req_text(i.full_name, 120, "Le nom complet")?;
    let job_title = opt_text(i.job_title, 120, "La fonction")?;
    let department = opt_text(i.department, 80, "Le service")?;
    let phone = opt_text(i.phone, 40, "Le téléphone")?;
    let initials = initials(i.initials)?;
    if let Some(email) = i.email.as_deref() {
        change_email(&state, &me, &client, id, email).await?;
    }
    let mut changed: Vec<&str> = Vec::new();
    for (label, differs) in [
        ("nom", old_name != full_name),
        ("fonction", old_job != job_title),
        ("service", old_dept != department),
        ("téléphone", old_phone != phone),
        ("contrat", old_contract != contract),
        ("date d'entrée", old_start != i.start_date),
        ("date de fin", old_end != i.end_date),
        ("initiales", old_initials != initials),
    ] {
        if differs {
            changed.push(label);
        }
    }
    let mut detail = full_name.clone();
    if !changed.is_empty() {
        detail.push_str(&format!(" — champs modifiés : {}", changed.join(", ")));
    }
    if previous_role != i.role.as_str() {
        let old = Role::parse(&previous_role).map(role_label).unwrap_or("?");
        detail.push_str(&format!(" ; rôle : {} → {}", old, role_label(i.role)));
    }
    sqlx::query(
        "UPDATE users SET full_name = $2, role = $3, job_title = $4, department = $5, phone = $6, contract = $7,
                start_date = $8, end_date = $9, initials = $10, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(&full_name)
    .bind(i.role.as_str())
    .bind(&job_title)
    .bind(&department)
    .bind(&phone)
    .bind(&contract)
    .bind(i.start_date)
    .bind(i.end_date)
    .bind(&initials)
    .execute(&state.pool)
    .await?;
    // A role change takes effect at once: open sessions are closed.
    if previous_role != i.role.as_str() {
        session::revoke_all(&state, id, None).await?;
    }
    if !changed.is_empty() || previous_role != i.role.as_str() {
        journal::trace(&state, &me, &client, "staff_updated", detail).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// The role as people read it.
fn role_label(r: Role) -> &'static str {
    match r {
        Role::Admin => "administrateur",
        Role::Direction => "direction",
        Role::Assistante => "assistante",
        Role::Employe => "employé",
        Role::Stagiaire => "stagiaire",
    }
}

/// A new address: the old sign-in links and sessions stop working. Someone who never chose
/// a password gets a fresh invitation at the new address.
async fn change_email(state: &AppState, me: &CurrentUser, client: &Client, id: Uuid, raw: &str) -> AppResult<()> {
    let email = normalize_email(raw);
    if !looks_like_email(&email) {
        return Err(AppError::BadRequest("Adresse email invalide.".into()));
    }
    let user = users::find_by_id(&state.pool, id).await?.ok_or(AppError::NotFound)?;
    if user.email == email {
        return Ok(());
    }
    let r = sqlx::query("UPDATE users SET email = $2, updated_at = now() WHERE id = $1").bind(id).bind(&email).execute(&state.pool).await;
    match r {
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            return Err(AppError::Conflict("Un compte existe déjà avec cette adresse email.".into()));
        }
        r => r?,
    };
    sqlx::query("UPDATE password_tokens SET used_at = now() WHERE user_id = $1 AND used_at IS NULL").bind(id).execute(&state.pool).await?;
    session::revoke_all(state, id, None).await?;
    let detail = format!("{} → {} par {}", user.email, email, me.email);
    audit(&state.pool, Some(id), Some(&email), "email_changed", client, Some(&detail)).await?;
    if user.password_hash.is_none() && user.is_active {
        let link = issue_password_token(state, id, "invite").await?;
        state.mailer.send(templates::invitation(&email, &user.full_name, &link, state.config.invite_ttl.as_secs() / 3600));
    }
    Ok(())
}

#[derive(Serialize, FromRow)]
pub struct Person {
    pub id: Uuid,
    pub full_name: String,
    pub role: String,
    pub job_title: Option<String>,
}

/// Short list of active people, to assign tasks or lead a project.
pub async fn people(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    let lead: Option<(bool,)> = sqlx::query_as("SELECT EXISTS (SELECT 1 FROM projects WHERE manager_id = $1)")
        .bind(me.id)
        .fetch_optional(&state.pool)
        .await?;
    if require_manager(&me).is_err() && !lead.is_some_and(|l| l.0) {
        return Err(AppError::Forbidden);
    }
    let rows: Vec<Person> =
        sqlx::query_as("SELECT id, full_name, role, job_title FROM users WHERE is_active ORDER BY lower(full_name)")
            .fetch_all(&state.pool)
            .await?;
    Ok(Json(json!({ "people": rows })))
}
