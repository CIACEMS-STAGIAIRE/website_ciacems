//! Weekly activity reports: each person writes one per week, the direction reviews them.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use time::{Date, OffsetDateTime, Weekday};
use uuid::Uuid;

use super::{is_manager, one_of, opt_text, require_manager};
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    state::AppState,
};

#[derive(Serialize, FromRow)]
pub struct Report {
    pub id: Uuid,
    pub user_id: Uuid,
    pub full_name: String,
    pub week_start: Date,
    pub summary: String,
    pub next_steps: Option<String>,
    pub blockers: Option<String>,
    pub status: String,
    #[serde(with = "time::serde::rfc3339::option")]
    pub submitted_at: Option<OffsetDateTime>,
    pub reviewer_name: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub reviewed_at: Option<OffsetDateTime>,
    pub review_comment: Option<String>,
}

macro_rules! report_select {
    ($tail:literal) => {
        concat!(
            "SELECT r.id, r.user_id, u.full_name, r.week_start, r.summary, r.next_steps, r.blockers, r.status,
                    r.submitted_at, rv.full_name AS reviewer_name, r.reviewed_at, r.review_comment
             FROM activity_reports r
             JOIN users u ON u.id = r.user_id
             LEFT JOIN users rv ON rv.id = r.reviewed_by ",
            $tail
        )
    };
}

#[derive(Serialize, FromRow)]
pub struct DoneTask {
    pub title: String,
    pub project_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub completed_at: OffsetDateTime,
}

#[derive(Serialize, FromRow)]
pub struct WeekSummary {
    pub week_start: Date,
    pub status: String,
}

async fn current_week(state: &AppState) -> AppResult<Date> {
    let (d,): (Date,) = sqlx::query_as("SELECT date_trunc('week', now() AT TIME ZONE 'Africa/Abidjan')::date")
        .fetch_one(&state.pool)
        .await?;
    Ok(d)
}

/// The requested week (any day of it is accepted), never later than the current one.
async fn week_of(state: &AppState, day: Option<Date>) -> AppResult<Date> {
    let current = current_week(state).await?;
    let Some(day) = day else { return Ok(current) };
    let monday = day - time::Duration::days(i64::from(day.weekday().number_days_from_monday()));
    if monday > current {
        return Err(AppError::BadRequest("Impossible de faire le rapport d'une semaine à venir.".into()));
    }
    debug_assert_eq!(monday.weekday(), Weekday::Monday);
    Ok(monday)
}

/// What the person did that week: finished tasks and hours recorded.
async fn context(state: &AppState, user_id: Uuid, week: Date) -> AppResult<(Vec<DoneTask>, f64, i64)> {
    let tasks: Vec<DoneTask> = sqlx::query_as(
        "SELECT t.title, p.name AS project_name, t.completed_at
         FROM tasks t JOIN projects p ON p.id = t.project_id
         WHERE t.assignee_id = $1 AND t.status = 'termine' AND t.completed_at IS NOT NULL
           AND (t.completed_at AT TIME ZONE 'Africa/Abidjan')::date BETWEEN $2 AND $2 + 6
         ORDER BY t.completed_at",
    )
    .bind(user_id)
    .bind(week)
    .fetch_all(&state.pool)
    .await?;
    let (hours, days): (f64, i64) = sqlx::query_as(
        "SELECT coalesce(sum(extract(epoch FROM check_out - check_in)) / 3600.0, 0)::float8, count(*)
         FROM attendance WHERE user_id = $1 AND day BETWEEN $2 AND $2 + 6",
    )
    .bind(user_id)
    .bind(week)
    .fetch_one(&state.pool)
    .await?;
    Ok((tasks, hours, days))
}

#[derive(Deserialize)]
pub struct WeekQuery {
    pub week: Option<Date>,
}

/// The caller's report for a week (current week by default), with its context and recent history.
pub async fn mine(State(state): State<AppState>, me: CurrentUser, Query(q): Query<WeekQuery>) -> AppResult<Json<Value>> {
    let week = week_of(&state, q.week).await?;
    let report: Option<Report> = sqlx::query_as(report_select!("WHERE r.user_id = $1 AND r.week_start = $2"))
        .bind(me.id)
        .bind(week)
        .fetch_optional(&state.pool)
        .await?;
    let (tasks_done, hours, days) = context(&state, me.id, week).await?;
    let history: Vec<WeekSummary> = sqlx::query_as(
        "SELECT week_start, status FROM activity_reports WHERE user_id = $1 ORDER BY week_start DESC LIMIT 12",
    )
    .bind(me.id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({
        "week_start": week,
        "current_week": current_week(&state).await?,
        "report": report,
        "tasks_done": tasks_done,
        "hours": hours,
        "days": days,
        "history": history,
    })))
}

#[derive(Deserialize)]
pub struct ReportInput {
    pub week_start: Date,
    pub summary: Option<String>,
    pub next_steps: Option<String>,
    pub blockers: Option<String>,
    /// true: hand the report in; false: keep it as a draft.
    #[serde(default)]
    pub submit: bool,
}

/// Saves the caller's report, as a draft or handed in. A report handed in is
/// locked until the direction sends it back.
pub async fn save_mine(State(state): State<AppState>, me: CurrentUser, Json(i): Json<ReportInput>) -> AppResult<Json<Value>> {
    let week = week_of(&state, Some(i.week_start)).await?;
    let summary = opt_text(i.summary, 8000, "Les réalisations")?.unwrap_or_default();
    let next_steps = opt_text(i.next_steps, 4000, "Les prochaines étapes")?;
    let blockers = opt_text(i.blockers, 4000, "Les difficultés")?;
    if i.submit && summary.is_empty() {
        return Err(AppError::BadRequest("Décrivez vos réalisations de la semaine avant de remettre le rapport.".into()));
    }
    let status = if i.submit { "soumis" } else { "brouillon" };
    // The WHERE clause refuses to touch a report already handed in or validated.
    let row: Option<(Uuid, String)> = sqlx::query_as(
        "INSERT INTO activity_reports (id, user_id, week_start, summary, next_steps, blockers, status, submitted_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, CASE WHEN $7 = 'soumis' THEN now() END)
         ON CONFLICT (user_id, week_start) DO UPDATE
            SET summary = EXCLUDED.summary, next_steps = EXCLUDED.next_steps, blockers = EXCLUDED.blockers,
                status = CASE WHEN EXCLUDED.status = 'soumis' THEN 'soumis'
                              WHEN activity_reports.status = 'a_revoir' THEN 'a_revoir' ELSE 'brouillon' END,
                submitted_at = CASE WHEN EXCLUDED.status = 'soumis' THEN now() ELSE activity_reports.submitted_at END,
                updated_at = now()
            WHERE activity_reports.status IN ('brouillon', 'a_revoir')
         RETURNING id, status",
    )
    .bind(Uuid::new_v4())
    .bind(me.id)
    .bind(week)
    .bind(&summary)
    .bind(&next_steps)
    .bind(&blockers)
    .bind(status)
    .fetch_optional(&state.pool)
    .await?;
    let Some((id, status)) = row else {
        return Err(AppError::Conflict("Ce rapport a déjà été remis : il ne peut plus être modifié.".into()));
    };
    Ok(Json(json!({ "id": id, "status": status })))
}

#[derive(Serialize, FromRow)]
pub struct TeamRow {
    pub user_id: Uuid,
    pub full_name: String,
    pub role: String,
    pub job_title: Option<String>,
    pub report_id: Option<Uuid>,
    pub status: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub submitted_at: Option<OffsetDateTime>,
}

/// Direction: who handed in their report for a week.
pub async fn team(State(state): State<AppState>, me: CurrentUser, Query(q): Query<WeekQuery>) -> AppResult<Json<Value>> {
    require_manager(&me)?;
    let week = week_of(&state, q.week).await?;
    let rows: Vec<TeamRow> = sqlx::query_as(
        "SELECT u.id AS user_id, u.full_name, u.role, u.job_title, r.id AS report_id, r.status, r.submitted_at
         FROM users u
         LEFT JOIN activity_reports r ON r.user_id = u.id AND r.week_start = $1
         WHERE u.is_active AND (u.role <> 'admin' OR r.id IS NOT NULL)
         ORDER BY array_position(ARRAY['soumis','a_revoir','brouillon','valide'], r.status) NULLS LAST, lower(u.full_name)",
    )
    .bind(week)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({ "week_start": week, "current_week": current_week(&state).await?, "rows": rows })))
}

/// One report, for its author or the direction.
pub async fn get(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let report: Report = sqlx::query_as(report_select!("WHERE r.id = $1"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::NotFound)?;
    if report.user_id != me.id && !is_manager(&me) {
        return Err(AppError::NotFound);
    }
    let (tasks_done, hours, days) = context(&state, report.user_id, report.week_start).await?;
    Ok(Json(json!({ "report": report, "tasks_done": tasks_done, "hours": hours, "days": days })))
}

#[derive(Deserialize)]
pub struct ReviewInput {
    /// "valide" or "a_revoir".
    pub decision: String,
    pub comment: Option<String>,
}

/// Direction: validates a report handed in, or sends it back with a comment.
pub async fn review(
    State(state): State<AppState>,
    me: CurrentUser,
    Path(id): Path<Uuid>,
    Json(i): Json<ReviewInput>,
) -> AppResult<StatusCode> {
    require_manager(&me)?;
    let decision = one_of(&i.decision, &["valide", "a_revoir"], "Décision")?;
    let comment = opt_text(i.comment, 2000, "Le commentaire")?;
    if decision == "a_revoir" && comment.is_none() {
        return Err(AppError::BadRequest("Indiquez ce qu'il faut revoir.".into()));
    }
    let r = sqlx::query(
        "UPDATE activity_reports
         SET status = $2, review_comment = $3, reviewed_by = $4, reviewed_at = now(), updated_at = now()
         WHERE id = $1 AND status = 'soumis'",
    )
    .bind(id)
    .bind(&decision)
    .bind(&comment)
    .bind(me.id)
    .execute(&state.pool)
    .await?;
    if r.rows_affected() == 0 {
        let exists: Option<(String,)> =
            sqlx::query_as("SELECT status FROM activity_reports WHERE id = $1").bind(id).fetch_optional(&state.pool).await?;
        return Err(match exists {
            None => AppError::NotFound,
            Some(_) => AppError::Conflict("Seul un rapport remis peut être validé ou renvoyé.".into()),
        });
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Reports handed in and waiting for the direction (dashboard).
pub async fn pending_count(state: &AppState) -> AppResult<i64> {
    let (n,): (i64,) = sqlx::query_as("SELECT count(*) FROM activity_reports WHERE status = 'soumis'").fetch_one(&state.pool).await?;
    Ok(n)
}
