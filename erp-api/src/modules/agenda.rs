//! The DG's agenda (lot 7): kept by the DG and the assistant; the administrator sees busy slots;
//! the DG subscribes from a phone through a secret iCal link (read only).

use axum::{
    Json,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use time::{Date, Duration, OffsetDateTime, Time, format_description::well_known::Rfc3339, macros::format_description};
use uuid::Uuid;

use super::{one_of, opt_text, req_text, require_roles};
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    security::crypto::{random_token, token_hash},
    state::AppState,
    users::Role,
};

/// Who sees the agenda; the administrator only sees busy slots.
const READERS: &[Role] = &[Role::Direction, Role::Assistante, Role::Admin];
/// Who keeps it.
const WRITERS: &[Role] = &[Role::Direction, Role::Assistante];
const KINDS: &[&str] = &["rendez_vous", "reunion", "deplacement", "autre"];
const MAX_RANGE_DAYS: i64 = 92;
const MAX_EVENT_DAYS: i64 = 31;

#[derive(FromRow, Clone)]
struct Row {
    id: Uuid,
    title: String,
    kind: String,
    starts_at: OffsetDateTime,
    ends_at: OffsetDateTime,
    all_day: bool,
    location: Option<String>,
    attendees: Option<String>,
    notes: Option<String>,
    private: bool,
    created_by_name: Option<String>,
    updated_by_name: Option<String>,
    updated_at: OffsetDateTime,
}

macro_rules! select {
    ($rest:literal) => {
        concat!("SELECT e.id, e.title, e.kind, e.starts_at, e.ends_at, e.all_day, e.location, e.attendees, e.notes, e.private,
        c.full_name AS created_by_name, u.full_name AS updated_by_name, e.updated_at
 FROM agenda_events e LEFT JOIN users c ON c.id = e.created_by LEFT JOIN users u ON u.id = e.updated_by ", $rest)
    };
}

fn rfc(t: OffsetDateTime) -> String {
    t.format(&Rfc3339).unwrap_or_default()
}

#[derive(Serialize)]
struct Shown {
    id: Uuid,
    title: String,
    kind: Option<String>,
    starts_at: String,
    ends_at: String,
    all_day: bool,
    location: Option<String>,
    attendees: Option<String>,
    notes: Option<String>,
    private: bool,
    /// Only the slot is shown: no detail.
    busy_only: bool,
    created_by_name: Option<String>,
    updated_by_name: Option<String>,
}

/// What a person may see of an event.
fn shown(me: &CurrentUser, r: &Row) -> Shown {
    let role = me.role();
    let full = role == Some(Role::Direction) || (role == Some(Role::Assistante) && !r.private);
    let base = Shown {
        id: r.id,
        title: r.title.clone(),
        kind: Some(r.kind.clone()),
        starts_at: rfc(r.starts_at),
        // For a whole-day event, the last day included (as it was entered).
        ends_at: rfc(if r.all_day { r.ends_at - Duration::days(1) } else { r.ends_at }),
        all_day: r.all_day,
        location: r.location.clone(),
        attendees: r.attendees.clone(),
        notes: r.notes.clone(),
        private: r.private,
        busy_only: false,
        created_by_name: r.created_by_name.clone(),
        updated_by_name: r.updated_by_name.clone(),
    };
    if full {
        return base;
    }
    Shown {
        title: if r.private && role == Some(Role::Assistante) { "Occupé (privé)".into() } else { "Occupé".into() },
        kind: None,
        location: None,
        attendees: None,
        notes: None,
        busy_only: true,
        created_by_name: None,
        updated_by_name: None,
        ..base
    }
}

#[derive(Deserialize)]
pub struct RangeQuery {
    pub from: Date,
    pub to: Date,
}

fn midnight(d: Date) -> OffsetDateTime {
    d.with_time(Time::MIDNIGHT).assume_utc()
}

pub async fn list(State(state): State<AppState>, me: CurrentUser, Query(q): Query<RangeQuery>) -> AppResult<Json<Value>> {
    require_roles(&me, READERS)?;
    let days = (q.to - q.from).whole_days();
    if !(0..MAX_RANGE_DAYS).contains(&days) {
        return Err(AppError::BadRequest(format!("Période invalide : {MAX_RANGE_DAYS} jours au plus.")));
    }
    let rows: Vec<Row> = sqlx::query_as(select!("WHERE e.starts_at < $2 AND e.ends_at > $1 ORDER BY e.starts_at, e.ends_at"))
        .bind(midnight(q.from))
        .bind(midnight(q.to) + Duration::days(1))
        .fetch_all(&state.pool)
        .await?;
    Ok(Json(json!({ "events": rows.iter().map(|r| shown(&me, r)).collect::<Vec<_>>() })))
}

#[derive(Deserialize)]
pub struct EventInput {
    pub title: String,
    pub kind: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub starts_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub ends_at: OffsetDateTime,
    #[serde(default)]
    pub all_day: bool,
    pub location: Option<String>,
    pub attendees: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub private: bool,
}

struct Clean {
    title: String,
    kind: String,
    starts_at: OffsetDateTime,
    ends_at: OffsetDateTime,
    all_day: bool,
    location: Option<String>,
    attendees: Option<String>,
    notes: Option<String>,
    private: bool,
}

fn clean(me: &CurrentUser, i: EventInput) -> AppResult<Clean> {
    let (mut starts_at, mut ends_at) = (i.starts_at.to_offset(time::UtcOffset::UTC), i.ends_at.to_offset(time::UtcOffset::UTC));
    if i.all_day {
        // Whole days: the API speaks of the last day included, the base keeps the midnight after it.
        starts_at = midnight(starts_at.date());
        ends_at = midnight(ends_at.date().max(starts_at.date()) + Duration::days(1));
    }
    if ends_at <= starts_at {
        return Err(AppError::BadRequest("La fin doit venir après le début.".into()));
    }
    if ends_at - starts_at > Duration::days(MAX_EVENT_DAYS) {
        return Err(AppError::BadRequest(format!("{MAX_EVENT_DAYS} jours au plus pour un même rendez-vous.")));
    }
    Ok(Clean {
        title: req_text(i.title, 200, "Le titre")?,
        kind: one_of(i.kind.as_deref().unwrap_or("rendez_vous"), KINDS, "Type")?,
        starts_at,
        ends_at,
        all_day: i.all_day,
        location: opt_text(i.location, 200, "Le lieu")?,
        attendees: opt_text(i.attendees, 500, "Les participants")?,
        notes: opt_text(i.notes, 4000, "Les notes")?,
        // Only the direction keeps an appointment to itself.
        private: i.private && me.role() == Some(Role::Direction),
    })
}

async fn fetch(state: &AppState, id: Uuid) -> AppResult<Row> {
    sqlx::query_as(select!("WHERE e.id = $1")).bind(id).fetch_optional(&state.pool).await?.ok_or(AppError::NotFound)
}

/// The other events at the same time, as this person may see them.
async fn overlaps(state: &AppState, me: &CurrentUser, id: Uuid, c: &Clean) -> AppResult<Vec<Shown>> {
    let rows: Vec<Row> = sqlx::query_as(select!("WHERE e.id <> $1 AND e.starts_at < $3 AND e.ends_at > $2 ORDER BY e.starts_at"))
        .bind(id)
        .bind(c.starts_at)
        .bind(c.ends_at)
        .fetch_all(&state.pool)
        .await?;
    Ok(rows.iter().map(|r| shown(me, r)).collect())
}

pub async fn create(State(state): State<AppState>, me: CurrentUser, Json(input): Json<EventInput>) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, WRITERS)?;
    let c = clean(&me, input)?;
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO agenda_events (id, title, kind, starts_at, ends_at, all_day, location, attendees, notes, private, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11)",
    )
    .bind(id)
    .bind(&c.title)
    .bind(&c.kind)
    .bind(c.starts_at)
    .bind(c.ends_at)
    .bind(c.all_day)
    .bind(&c.location)
    .bind(&c.attendees)
    .bind(&c.notes)
    .bind(c.private)
    .bind(me.id)
    .execute(&state.pool)
    .await?;
    let event = shown(&me, &fetch(&state, id).await?);
    let overlaps = overlaps(&state, &me, id, &c).await?;
    Ok((StatusCode::CREATED, Json(json!({ "event": event, "overlaps": overlaps }))))
}

/// The assistant does not touch the DG's private appointments: for her they do not exist.
async fn editable(state: &AppState, me: &CurrentUser, id: Uuid) -> AppResult<Row> {
    let r = fetch(state, id).await?;
    if r.private && me.role() != Some(Role::Direction) {
        return Err(AppError::NotFound);
    }
    Ok(r)
}

pub async fn update(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>, Json(input): Json<EventInput>) -> AppResult<Json<Value>> {
    require_roles(&me, WRITERS)?;
    editable(&state, &me, id).await?;
    let c = clean(&me, input)?;
    sqlx::query(
        "UPDATE agenda_events SET title = $2, kind = $3, starts_at = $4, ends_at = $5, all_day = $6, location = $7, attendees = $8,
                notes = $9, private = $10, updated_by = $11, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(&c.title)
    .bind(&c.kind)
    .bind(c.starts_at)
    .bind(c.ends_at)
    .bind(c.all_day)
    .bind(&c.location)
    .bind(&c.attendees)
    .bind(&c.notes)
    .bind(c.private)
    .bind(me.id)
    .execute(&state.pool)
    .await?;
    let event = shown(&me, &fetch(&state, id).await?);
    let overlaps = overlaps(&state, &me, id, &c).await?;
    Ok(Json(json!({ "event": event, "overlaps": overlaps })))
}

pub async fn delete(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    require_roles(&me, WRITERS)?;
    editable(&state, &me, id).await?;
    sqlx::query("DELETE FROM agenda_events WHERE id = $1").bind(id).execute(&state.pool).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------- iCal subscription

/// A new secret link for the DG's phone; the previous one stops working.
pub async fn new_feed(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    require_roles(&me, &[Role::Direction])?;
    let token = random_token();
    sqlx::query(
        "INSERT INTO agenda_feeds (user_id, token_hash) VALUES ($1, $2)
         ON CONFLICT (user_id) DO UPDATE SET token_hash = EXCLUDED.token_hash, created_at = now()",
    )
    .bind(me.id)
    .bind(token_hash(&token))
    .execute(&state.pool)
    .await?;
    Ok(Json(json!({ "url": format!("{}/api/agenda/feed/{token}.ics", state.config.app_origin.trim_end_matches('/')) })))
}

/// Whether the DG already has a link (it cannot be shown again: only its hash is kept).
pub async fn feed_status(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    require_roles(&me, &[Role::Direction])?;
    let created: Option<OffsetDateTime> =
        sqlx::query_scalar("SELECT created_at FROM agenda_feeds WHERE user_id = $1").bind(me.id).fetch_optional(&state.pool).await?;
    Ok(Json(json!({ "active": created.is_some(), "created_at": created.map(rfc) })))
}

pub async fn feed(State(state): State<AppState>, Path(file): Path<String>) -> AppResult<Response> {
    let token = file.strip_suffix(".ics").ok_or(AppError::NotFound)?;
    if token.is_empty() || token.len() > 100 {
        return Err(AppError::NotFound);
    }
    let owner: Option<Uuid> = sqlx::query_scalar(
        "SELECT f.user_id FROM agenda_feeds f JOIN users u ON u.id = f.user_id
         WHERE f.token_hash = $1 AND u.is_active AND u.role = 'direction'",
    )
    .bind(token_hash(token))
    .fetch_optional(&state.pool)
    .await?;
    owner.ok_or(AppError::NotFound)?;
    let now = OffsetDateTime::now_utc();
    let rows: Vec<Row> = sqlx::query_as(select!("WHERE e.ends_at > $1 AND e.starts_at < $2 ORDER BY e.starts_at"))
        .bind(now - Duration::days(90))
        .bind(now + Duration::days(366))
        .fetch_all(&state.pool)
        .await?;
    Ok((
        [
            (header::CONTENT_TYPE, "text/calendar; charset=utf-8"),
            (header::CACHE_CONTROL, "private, max-age=300"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        ics(&rows, &state.config.app_origin),
    )
        .into_response())
}

/// Text value escaped as RFC 5545 requires.
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            c => out.push(c),
        }
    }
    out
}

/// Content line folded at 75 octets, never inside a character.
fn line(out: &mut String, s: &str) {
    let mut len = 0;
    for c in s.chars() {
        if len + c.len_utf8() > 75 {
            out.push_str("\r\n ");
            len = 1;
        }
        out.push(c);
        len += c.len_utf8();
    }
    out.push_str("\r\n");
}

fn stamp(t: OffsetDateTime) -> String {
    t.to_offset(time::UtcOffset::UTC).format(format_description!("[year][month][day]T[hour][minute][second]Z")).unwrap_or_default()
}
fn day(d: Date) -> String {
    d.format(format_description!("[year][month][day]")).unwrap_or_default()
}

fn kind_label(k: &str) -> &'static str {
    match k {
        "reunion" => "Réunion",
        "deplacement" => "Déplacement",
        "autre" => "Autre",
        _ => "Rendez-vous",
    }
}

fn ics(rows: &[Row], origin: &str) -> String {
    let host = origin.split("://").nth(1).unwrap_or("erp").split(['/', ':']).next().unwrap_or("erp");
    let mut out = String::new();
    for l in ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//CIACEMS//ERP Agenda//FR", "CALSCALE:GREGORIAN", "METHOD:PUBLISH"] {
        line(&mut out, l);
    }
    line(&mut out, "X-WR-CALNAME:Agenda DG — CIACEMS");
    line(&mut out, "X-WR-TIMEZONE:Africa/Abidjan");
    line(&mut out, "REFRESH-INTERVAL;VALUE=DURATION:PT15M");
    for r in rows {
        line(&mut out, "BEGIN:VEVENT");
        line(&mut out, &format!("UID:{}@{host}", r.id));
        line(&mut out, &format!("DTSTAMP:{}", stamp(r.updated_at)));
        line(&mut out, &format!("LAST-MODIFIED:{}", stamp(r.updated_at)));
        if r.all_day {
            line(&mut out, &format!("DTSTART;VALUE=DATE:{}", day(r.starts_at.date())));
            line(&mut out, &format!("DTEND;VALUE=DATE:{}", day(r.ends_at.date())));
        } else {
            line(&mut out, &format!("DTSTART:{}", stamp(r.starts_at)));
            line(&mut out, &format!("DTEND:{}", stamp(r.ends_at)));
        }
        line(&mut out, &format!("SUMMARY:{}", escape(&r.title)));
        if let Some(l) = &r.location {
            line(&mut out, &format!("LOCATION:{}", escape(l)));
        }
        let description: Vec<String> = [r.attendees.as_ref().map(|a| format!("Participants : {a}")), r.notes.clone()].into_iter().flatten().collect();
        if !description.is_empty() {
            line(&mut out, &format!("DESCRIPTION:{}", escape(&description.join("\n"))));
        }
        line(&mut out, &format!("CATEGORIES:{}", escape(kind_label(&r.kind))));
        if r.private {
            line(&mut out, "CLASS:PRIVATE");
        }
        line(&mut out, "END:VEVENT");
    }
    line(&mut out, "END:VCALENDAR");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines_are_folded_on_character_boundaries() {
        let mut out = String::new();
        line(&mut out, &format!("SUMMARY:{}", "é".repeat(60)));
        for l in out.split("\r\n").filter(|l| !l.is_empty()) {
            assert!(l.len() <= 75, "{l}");
        }
        assert_eq!(out.replace("\r\n ", ""), format!("SUMMARY:{}\r\n", "é".repeat(60)));
    }

    #[test]
    fn text_is_escaped() {
        assert_eq!(escape("a;b,c\\d\ne"), "a\\;b\\,c\\\\d\\ne");
    }
}
