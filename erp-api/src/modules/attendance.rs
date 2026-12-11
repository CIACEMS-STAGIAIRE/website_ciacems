//! Attendance: arrival and departure, once a day, in Abidjan time (UTC).
//! When OFFICE_IPS or the office position (OFFICE_LAT / OFFICE_LON) is set, attendance is only
//! accepted from the office network or from a position within the radius of the office.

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
    geo::{self, GeoCheck},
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

/// Position sent by the browser. An empty body (`{}`) means "no position".
#[derive(Deserialize, Default)]
pub struct Pos {
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub accuracy: Option<f64>,
}

/// Where a check-in was accepted from.
pub struct Place {
    pub method: &'static str,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub accuracy: Option<f64>,
    pub distance: Option<f64>,
}

/// Office network, or a position close enough to the office; anywhere if neither is configured.
fn place_check(state: &AppState, client: &Client, pos: Option<Pos>) -> AppResult<Place> {
    let cfg = &state.config;
    let none = |method| Place { method, lat: None, lon: None, accuracy: None, distance: None };
    if cfg.office_ips.contains(&client.ip) {
        return Ok(none("reseau"));
    }
    let Some(office) = &cfg.office_geo else {
        return if cfg.office_ips.is_empty() {
            Ok(none("libre"))
        } else {
            Err(AppError::BadRequest("Le pointage n'est possible que depuis le réseau du bureau.".into()))
        };
    };
    let p = pos.unwrap_or_default();
    let (lat, lon, accuracy) = match (p.lat, p.lon, p.accuracy) {
        (None, None, None) => {
            return Err(AppError::BadRequest("Autorisez la localisation pour pointer, ou connectez-vous au réseau du cabinet.".into()));
        }
        (Some(lat), Some(lon), Some(accuracy)) => (lat, lon, accuracy),
        _ => return Err(AppError::BadRequest("Position invalide.".into())),
    };
    match geo::check(office, lat, lon, accuracy) {
        GeoCheck::Ok { distance_m } => Ok(Place {
            method: "position",
            lat: Some(lat),
            lon: Some(lon),
            accuracy: Some(accuracy),
            distance: Some(distance_m),
        }),
        GeoCheck::TooFar { distance_m } => Err(AppError::BadRequest(format!(
            "Vous êtes à {} m du cabinet : le pointage n'est possible que sur place.",
            distance_m.round() as i64
        ))),
        GeoCheck::TooImprecise { accuracy_m } => Err(AppError::BadRequest(format!(
            "Position trop imprécise (± {} m) : activez la localisation précise ou connectez-vous au Wi-Fi du cabinet.",
            accuracy_m.round() as i64
        ))),
        GeoCheck::Invalid => Err(AppError::BadRequest("Position invalide.".into())),
    }
}

/// Today's record and the last 30 days for the signed-in person.
pub async fn mine(State(state): State<AppState>, me: CurrentUser, client: Client) -> AppResult<Json<Value>> {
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
        "office_only": !state.config.office_ips.is_empty() || state.config.office_geo.is_some(),
        "geo_required": state.config.office_geo.is_some(),
        "office_network": state.config.office_ips.contains(&client.ip),
    })))
}

pub async fn check_in(State(state): State<AppState>, me: CurrentUser, client: Client, pos: Option<Json<Pos>>) -> AppResult<Json<Value>> {
    let p = place_check(&state, &client, pos.map(|Json(p)| p))?;
    let r = sqlx::query(
        "INSERT INTO attendance (id, user_id, day, check_in, ip_in, method_in, lat_in, lon_in, accuracy_in, distance_in)
         VALUES ($1, $2, (now() AT TIME ZONE 'Africa/Abidjan')::date, now(), $3, $4, $5, $6, $7, $8)
         ON CONFLICT (user_id, day) DO NOTHING",
    )
    .bind(Uuid::new_v4())
    .bind(me.id)
    .bind(client.ip.to_string())
    .bind(p.method)
    .bind(p.lat)
    .bind(p.lon)
    .bind(p.accuracy)
    .bind(p.distance)
    .execute(&state.pool)
    .await?;
    if r.rows_affected() == 0 {
        return Err(AppError::Conflict("Votre arrivée est déjà enregistrée aujourd'hui.".into()));
    }
    Ok(Json(json!({ "message": "Arrivée enregistrée. Bonne journée !" })))
}

pub async fn check_out(State(state): State<AppState>, me: CurrentUser, client: Client, pos: Option<Json<Pos>>) -> AppResult<Json<Value>> {
    let p = place_check(&state, &client, pos.map(|Json(p)| p))?;
    let r = sqlx::query(
        "UPDATE attendance SET check_out = now(), ip_out = $2, method_out = $3, lat_out = $4, lon_out = $5,
                accuracy_out = $6, distance_out = $7
         WHERE user_id = $1 AND day = (now() AT TIME ZONE 'Africa/Abidjan')::date AND check_out IS NULL",
    )
    .bind(me.id)
    .bind(client.ip.to_string())
    .bind(p.method)
    .bind(p.lat)
    .bind(p.lon)
    .bind(p.accuracy)
    .bind(p.distance)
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
    pub method_in: Option<String>,
    pub distance_in: Option<f64>,
    pub accuracy_in: Option<f64>,
    /// Kind of accepted leave covering the day, if the viewer may see it.
    pub leave_kind: Option<String>,
}

/// Everyone's attendance for a day (direction and assistant).
pub async fn day(State(state): State<AppState>, me: CurrentUser, Query(q): Query<DayQuery>) -> AppResult<Json<Value>> {
    require_roles(&me, &[Role::Admin, Role::Direction, Role::Assistante])?;
    let mut rows: Vec<DayRow> = sqlx::query_as(
        "SELECT u.id AS user_id, u.full_name, u.role, u.job_title, a.check_in, a.check_out,
                ((a.check_in AT TIME ZONE 'Africa/Abidjan')::time > $2::time) AS late,
                (extract(epoch FROM a.check_out - a.check_in) / 60)::bigint AS minutes,
                a.method_in, a.distance_in, a.accuracy_in,
                (SELECT l.kind FROM leave_requests l WHERE l.user_id = u.id AND l.status = 'acceptee'
                   AND coalesce($1, (now() AT TIME ZONE 'Africa/Abidjan')::date) BETWEEN l.start_date AND l.end_date
                 LIMIT 1) AS leave_kind
         FROM users u
         LEFT JOIN attendance a ON a.user_id = u.id AND a.day = coalesce($1, (now() AT TIME ZONE 'Africa/Abidjan')::date)
         WHERE u.is_active
         ORDER BY a.check_in NULLS LAST, lower(u.full_name)",
    )
    .bind(q.day)
    .bind(&state.config.workday_start)
    .fetch_all(&state.pool)
    .await?;
    for r in rows.iter_mut() {
        let role = Role::parse(&r.role).unwrap_or(Role::Employe);
        if !super::leaves::rules::can_see(&me, r.user_id, role) {
            r.leave_kind = None;
        }
    }
    Ok(Json(json!({ "rows": rows, "workday_start": state.config.workday_start })))
}

/// The public IP the server sees for this request (administrator), to fill OFFICE_IPS from the office.
pub async fn my_ip(me: CurrentUser, client: Client) -> AppResult<Json<Value>> {
    me.require(Role::Admin)?;
    Ok(Json(json!({ "ip": client.ip.to_string() })))
}
