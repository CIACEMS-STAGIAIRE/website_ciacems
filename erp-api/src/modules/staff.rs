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
    auth::{CurrentUser, session},
    error::{AppError, AppResult},
    state::AppState,
    users::Role,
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
    let previous: Option<(String,)> = sqlx::query_as("SELECT role FROM users WHERE id = $1").bind(id).fetch_optional(&state.pool).await?;
    let (previous_role,) = previous.ok_or(AppError::NotFound)?;
    sqlx::query(
        "UPDATE users SET full_name = $2, role = $3, job_title = $4, department = $5, phone = $6, contract = $7,
                start_date = $8, end_date = $9, initials = $10, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(req_text(i.full_name, 120, "Le nom complet")?)
    .bind(i.role.as_str())
    .bind(opt_text(i.job_title, 120, "La fonction")?)
    .bind(opt_text(i.department, 80, "Le service")?)
    .bind(opt_text(i.phone, 40, "Le téléphone")?)
    .bind(contract)
    .bind(i.start_date)
    .bind(i.end_date)
    .bind(initials(i.initials)?)
    .execute(&state.pool)
    .await?;
    // A role change takes effect at once: open sessions are closed.
    if previous_role != i.role.as_str() {
        session::revoke_all(&state, id, None).await?;
    }
    Ok(StatusCode::NO_CONTENT)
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
