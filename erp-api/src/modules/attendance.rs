//! Attendance: arrival and departure, once a day, in Abidjan time (UTC).
//! If OFFICE_IPS is set, attendance is only accepted from the office network.

use axum::{
    Json,
    extract::{Query, State},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::require_roles;
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    security::client::Client,
    state::AppState,
    users::Role,
};

#[derive(Serialize, FromRow)]
pub struct Record {
    pub day: Date,
    #[serde(with = "time::serde::rfc3339")]
    pub check_in: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub check_out: Option<OffsetDateTime>,
    pub late: bool,
    pub minutes: Option<i64>,
}

macro_rules! record_select {
    ($tail:literal) => {
        concat!(
            "SELECT day, check_in, check_out, ((check_in AT TIME ZONE 'Africa/Abidjan')::time > $2::time) AS late,
                    (extract(epoch FROM check_out - check_in) / 60)::bigint AS minutes
             FROM attendance ",
            $tail
        )
    };
}

fn office_check(state: &AppState, client: &Client) -> AppResult<()> {
    let ips = &state.config.office_ips;
    if ips.is_empty() || ips.contains(&client.ip) {
        Ok(())
    } else {
        Err(AppError::BadRequest("Le pointage n'est possible que depuis le réseau du bureau.".into()))
    }
}

/// Today's record and the last 30 days for the signed-in person.
pub async fn mine(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    let rows: Vec<Record> = sqlx::query_as(record_select!(
        "WHERE user_id = $1 AND day > (now() AT TIME ZONE 'Africa/Abidjan')::date - 30 ORDER BY day DESC"
    ))
    .bind(me.id)
    .bind(&state.config.workday_start)
    .fetch_all(&state.pool)
    .await?;
    let today: (Date,) = sqlx::query_as("SELECT (now() AT TIME ZONE 'Africa/Abidjan')::date").fetch_one(&state.pool).await?;
    let current = rows.iter().find(|r| r.day == today.0);
    Ok(Json(json!({
        "today": current,
        "history": rows,
        "workday_start": state.config.workday_start,
        "office_only": !state.config.office_ips.is_empty(),
    })))
}

pub async fn check_in(State(state): State<AppState>, me: CurrentUser, client: Client) -> AppResult<Json<Value>> {
    office_check(&state, &client)?;
    let r = sqlx::query(
        "INSERT INTO attendance (id, user_id, day, check_in, ip_in)
         VALUES ($1, $2, (now() AT TIME ZONE 'Africa/Abidjan')::date, now(), $3)
         ON CONFLICT (user_id, day) DO NOTHING",
    )
    .bind(Uuid::new_v4())
    .bind(me.id)
    .bind(client.ip.to_string())
    .execute(&state.pool)
    .await?;
    if r.rows_affected() == 0 {
        return Err(AppError::Conflict("Votre arrivée est déjà enregistrée aujourd'hui.".into()));
    }
    Ok(Json(json!({ "message": "Arrivée enregistrée. Bonne journée !" })))
}

pub async fn check_out(State(state): State<AppState>, me: CurrentUser, client: Client) -> AppResult<Json<Value>> {
    office_check(&state, &client)?;
    let r = sqlx::query(
        "UPDATE attendance SET check_out = now(), ip_out = $2
         WHERE user_id = $1 AND day = (now() AT TIME ZONE 'Africa/Abidjan')::date AND check_out IS NULL",
    )
    .bind(me.id)
    .bind(client.ip.to_string())
    .execute(&state.pool)
    .await?;
    if r.rows_affected() == 0 {
        return Err(AppError::Conflict("Aucune arrivée en cours aujourd'hui : pointez d'abord votre arrivée.".into()));
    }
    Ok(Json(json!({ "message": "Départ enregistré. À demain !" })))
}

#[derive(Deserialize)]
pub struct DayQuery {
    pub day: Option<Date>,
}

#[derive(Serialize, FromRow)]
pub struct DayRow {
    pub user_id: Uuid,
    pub full_name: String,
    pub role: String,
    pub job_title: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub check_in: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub check_out: Option<OffsetDateTime>,
    pub late: Option<bool>,
    pub minutes: Option<i64>,
}

/// Everyone's attendance for a day (direction and assistant).
pub async fn day(State(state): State<AppState>, me: CurrentUser, Query(q): Query<DayQuery>) -> AppResult<Json<Value>> {
    require_roles(&me, &[Role::Admin, Role::Direction, Role::Assistante])?;
    let rows: Vec<DayRow> = sqlx::query_as(
        "SELECT u.id AS user_id, u.full_name, u.role, u.job_title, a.check_in, a.check_out,
                ((a.check_in AT TIME ZONE 'Africa/Abidjan')::time > $2::time) AS late,
                (extract(epoch FROM a.check_out - a.check_in) / 60)::bigint AS minutes
         FROM users u
         LEFT JOIN attendance a ON a.user_id = u.id AND a.day = coalesce($1, (now() AT TIME ZONE 'Africa/Abidjan')::date)
         WHERE u.is_active
         ORDER BY a.check_in NULLS LAST, lower(u.full_name)",
    )
    .bind(q.day)
    .bind(&state.config.workday_start)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({ "rows": rows, "workday_start": state.config.workday_start })))
}
