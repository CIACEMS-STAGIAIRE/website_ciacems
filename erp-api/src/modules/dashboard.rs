//! Figures of the direction's dashboard, all computed from real data.

use axum::{Json, extract::State};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::FromRow;
use time::Date;

use super::{projects::my_tasks_rows, require_manager};
use crate::{auth::CurrentUser, error::AppResult, state::AppState};

#[derive(FromRow)]
struct Counts {
    staff_total: i64,
    present_today: i64,
    late_today: i64,
    projects_active: i64,
    tasks_open: i64,
    tasks_overdue: i64,
    clients_active: i64,
    projects_at_risk: i64,
    clients_with_projects: i64,
}

#[derive(Serialize, FromRow)]
struct DayHours {
    day: Date,
    hours: f64,
    people: i64,
}

pub async fn direction(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    require_manager(&me)?;
    let c: Counts = sqlx::query_as(
        "WITH today AS (SELECT (now() AT TIME ZONE 'Africa/Abidjan')::date AS d)
         SELECT
           (SELECT count(*) FROM users WHERE is_active) AS staff_total,
           (SELECT count(*) FROM attendance, today WHERE day = today.d) AS present_today,
           (SELECT count(*) FROM attendance, today WHERE day = today.d
               AND (check_in AT TIME ZONE 'Africa/Abidjan')::time > $1::time) AS late_today,
           (SELECT count(*) FROM projects WHERE status = 'en_cours') AS projects_active,
           (SELECT count(*) FROM tasks WHERE status <> 'termine') AS tasks_open,
           (SELECT count(*) FROM tasks, today WHERE status <> 'termine' AND due_date < today.d) AS tasks_overdue,
           (SELECT count(*) FROM clients WHERE NOT is_archived) AS clients_active,
           (SELECT count(*) FROM projects p, today WHERE p.status = 'en_cours' AND (p.due_date < today.d OR EXISTS (
               SELECT 1 FROM tasks t WHERE t.project_id = p.id AND t.status <> 'termine' AND t.due_date < today.d))) AS projects_at_risk,
           (SELECT count(DISTINCT client_id) FROM projects WHERE status = 'en_cours' AND client_id IS NOT NULL) AS clients_with_projects",
    )
    .bind(&state.config.workday_start)
    .fetch_one(&state.pool)
    .await?;
    // Hours recorded per day over the last 14 days (completed days only).
    let hours: Vec<DayHours> = sqlx::query_as(
        "SELECT g.day::date AS day,
                coalesce(sum(extract(epoch FROM a.check_out - a.check_in)) / 3600.0, 0)::float8 AS hours,
                count(a.id) AS people
         FROM generate_series((now() AT TIME ZONE 'Africa/Abidjan')::date - 13, (now() AT TIME ZONE 'Africa/Abidjan')::date, interval '1 day') AS g(day)
         LEFT JOIN attendance a ON a.day = g.day::date
         GROUP BY g.day ORDER BY g.day",
    )
    .fetch_all(&state.pool)
    .await?;
    let on_leave: i64 = sqlx::query_scalar(
        "SELECT count(DISTINCT l.user_id) FROM leave_requests l JOIN users u ON u.id = l.user_id
         WHERE u.is_active AND l.status = 'acceptee' AND $1 BETWEEN l.start_date AND l.end_date",
    )
    .bind(super::leaves::today(&state.config))
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(json!({
        "staff_total": c.staff_total,
        "present_today": c.present_today,
        "late_today": c.late_today,
        "projects_active": c.projects_active,
        "tasks_open": c.tasks_open,
        "tasks_overdue": c.tasks_overdue,
        "clients_active": c.clients_active,
        "projects_at_risk": c.projects_at_risk,
        "clients_with_projects": c.clients_with_projects,
        "to_sign": super::signatures::waiting_for(&state, me.id).await?,
        "leaves_to_decide": super::leaves::requests::to_decide(&state, &me).await?,
        "on_leave_today": on_leave,
        "hours": hours,
        "my_tasks": my_tasks_rows(&state, me.id, 5).await?,
        "reports_pending": super::reports::pending_count(&state).await?,
        "documents_recent": super::documents::recent_count(&state).await?,
    })))
}
