//! Projects and their tasks. A task can be broken down into sub-tasks.
//!
//! Direction and administrator manage everything. The project lead (manager_id)
//! manages the tasks of their project. Others see the projects where they have a
//! task and change the status of their own tasks.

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

use super::{is_manager, one_of, opt_text, req_text, require_manager};
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    journal,
    security::client::Client,
    state::AppState,
    users::Role,
};

const PROJECT_STATUSES: &[&str] = &["prospect", "en_cours", "en_pause", "termine", "annule"];
const TASK_STATUSES: &[&str] = &["a_faire", "en_cours", "en_revue", "termine"];
const PRIORITIES: &[&str] = &["basse", "normale", "haute", "urgente"];

#[derive(Serialize, FromRow)]
pub struct ProjectRow {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub client_id: Option<Uuid>,
    pub client_name: Option<String>,
    pub manager_id: Option<Uuid>,
    pub manager_name: Option<String>,
    pub start_date: Option<Date>,
    pub due_date: Option<Date>,
    pub task_count: i64,
    pub done_count: i64,
    pub overdue_count: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

macro_rules! project_select {
    ($tail:literal) => {
        concat!(
            "SELECT p.id, p.name, p.description, p.status, p.client_id, c.name AS client_name, p.manager_id,
                    m.full_name AS manager_name, p.start_date, p.due_date,
                    (SELECT count(*) FROM tasks t WHERE t.project_id = p.id) AS task_count,
                    (SELECT count(*) FROM tasks t WHERE t.project_id = p.id AND t.status = 'termine') AS done_count,
                    (SELECT count(*) FROM tasks t WHERE t.project_id = p.id AND t.status <> 'termine'
                        AND t.due_date < (now() AT TIME ZONE 'Africa/Abidjan')::date) AS overdue_count,
                    p.updated_at
             FROM projects p
             LEFT JOIN clients c ON c.id = p.client_id
             LEFT JOIN users m ON m.id = p.manager_id ",
            $tail
        )
    };
}

pub async fn list(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    let rows: Vec<ProjectRow> = if is_manager(&me) {
        sqlx::query_as(project_select!(
            "ORDER BY (p.status = 'en_cours') DESC, p.due_date NULLS LAST, lower(p.name)"
        ))
        .fetch_all(&state.pool)
        .await?
    } else {
        sqlx::query_as(project_select!(
            "WHERE p.manager_id = $1 OR EXISTS (SELECT 1 FROM tasks t WHERE t.project_id = p.id AND t.assignee_id = $1)
             ORDER BY (p.status = 'en_cours') DESC, p.due_date NULLS LAST, lower(p.name)"
        ))
        .bind(me.id)
        .fetch_all(&state.pool)
        .await?
    };
    Ok(Json(json!({ "projects": rows })))
}

pub async fn list_for_client(state: &AppState, client_id: Uuid) -> AppResult<Vec<ProjectRow>> {
    Ok(sqlx::query_as(project_select!("WHERE p.client_id = $1 ORDER BY p.created_at DESC"))
        .bind(client_id)
        .fetch_all(&state.pool)
        .await?)
}

#[derive(Deserialize)]
pub struct ProjectInput {
    pub name: String,
    pub description: Option<String>,
    pub status: Option<String>,
    pub client_id: Option<Uuid>,
    pub manager_id: Option<Uuid>,
    pub start_date: Option<Date>,
    pub due_date: Option<Date>,
}

struct CleanProject {
    name: String,
    description: Option<String>,
    status: String,
    client_id: Option<Uuid>,
    manager_id: Option<Uuid>,
    start_date: Option<Date>,
    due_date: Option<Date>,
}

async fn clean_project(state: &AppState, i: ProjectInput) -> AppResult<CleanProject> {
    if let (Some(s), Some(d)) = (i.start_date, i.due_date)
        && d < s {
            return Err(AppError::BadRequest("L'échéance doit être après la date de début.".into()));
        }
    if let Some(c) = i.client_id {
        let exists: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM clients WHERE id = $1").bind(c).fetch_optional(&state.pool).await?;
        exists.ok_or_else(|| AppError::BadRequest("Client introuvable.".into()))?;
    }
    if let Some(m) = i.manager_id {
        ensure_active_user(state, m).await?;
    }
    Ok(CleanProject {
        name: req_text(i.name, 160, "Le nom du projet")?,
        description: opt_text(i.description, 4000, "La description")?,
        status: one_of(i.status.as_deref().unwrap_or("en_cours"), PROJECT_STATUSES, "Statut du projet")?,
        client_id: i.client_id,
        manager_id: i.manager_id,
        start_date: i.start_date,
        due_date: i.due_date,
    })
}

async fn ensure_active_user(state: &AppState, id: Uuid) -> AppResult<()> {
    let found: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM users WHERE id = $1 AND is_active").bind(id).fetch_optional(&state.pool).await?;
    found.map(|_| ()).ok_or_else(|| AppError::BadRequest("Personne introuvable ou compte désactivé.".into()))
}

pub async fn create(State(state): State<AppState>, me: CurrentUser, Json(input): Json<ProjectInput>) -> AppResult<(StatusCode, Json<Value>)> {
    require_manager(&me)?;
    let p = clean_project(&state, input).await?;
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO projects (id, name, description, status, client_id, manager_id, start_date, due_date, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(id)
    .bind(&p.name)
    .bind(&p.description)
    .bind(&p.status)
    .bind(p.client_id)
    .bind(p.manager_id)
    .bind(p.start_date)
    .bind(p.due_date)
    .bind(me.id)
    .execute(&state.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

pub async fn update(
    State(state): State<AppState>,
    me: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ProjectInput>,
) -> AppResult<StatusCode> {
    require_manager(&me)?;
    let p = clean_project(&state, input).await?;
    let r = sqlx::query(
        "UPDATE projects SET name = $2, description = $3, status = $4, client_id = $5, manager_id = $6,
                start_date = $7, due_date = $8, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(&p.name)
    .bind(&p.description)
    .bind(&p.status)
    .bind(p.client_id)
    .bind(p.manager_id)
    .bind(p.start_date)
    .bind(p.due_date)
    .execute(&state.pool)
    .await?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    let name: Option<String> = sqlx::query_scalar("DELETE FROM projects WHERE id = $1 RETURNING name").bind(id).fetch_optional(&state.pool).await?;
    let name = name.ok_or(AppError::NotFound)?;
    journal::trace(&state, &me, &client, "project_deleted", name).await;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize, FromRow)]
pub struct TaskRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    pub priority: String,
    pub assignee_id: Option<Uuid>,
    pub assignee_name: Option<String>,
    pub due_date: Option<Date>,
    pub overdue: bool,
}

macro_rules! task_select {
    ($tail:literal) => {
        concat!(
            "SELECT t.id, t.project_id, t.parent_id, t.title, t.description, t.status, t.priority, t.assignee_id,
                    u.full_name AS assignee_name, t.due_date,
                    coalesce(t.status <> 'termine' AND t.due_date < (now() AT TIME ZONE 'Africa/Abidjan')::date, false) AS overdue
             FROM tasks t LEFT JOIN users u ON u.id = t.assignee_id ",
            $tail
        )
    };
}

/// What the caller may do on a project.
struct Access {
    manage: bool,
}

async fn access(state: &AppState, me: &CurrentUser, project_id: Uuid) -> AppResult<Access> {
    let row: Option<(Option<Uuid>, bool)> = sqlx::query_as(
        "SELECT p.manager_id, EXISTS (SELECT 1 FROM tasks t WHERE t.project_id = p.id AND t.assignee_id = $2)
         FROM projects p WHERE p.id = $1",
    )
    .bind(project_id)
    .bind(me.id)
    .fetch_optional(&state.pool)
    .await?;
    let (manager, assigned) = row.ok_or(AppError::NotFound)?;
    let manage = is_manager(me) || manager == Some(me.id);
    if !manage && !assigned {
        // Same answer as a missing project: no hint that it exists.
        return Err(AppError::NotFound);
    }
    Ok(Access { manage })
}

pub async fn get(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let a = access(&state, &me, id).await?;
    let project: ProjectRow = sqlx::query_as(project_select!("WHERE p.id = $1"))
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    let tasks: Vec<TaskRow> = sqlx::query_as(task_select!(
        "WHERE t.project_id = $1
         ORDER BY (t.status = 'termine'), array_position(ARRAY['urgente','haute','normale','basse'], t.priority),
                  t.due_date NULLS LAST, t.created_at"
    ))
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({ "project": project, "tasks": tasks, "can_manage": a.manage })))
}

#[derive(Deserialize)]
pub struct TaskInput {
    pub title: String,
    pub description: Option<String>,
    pub status: Option<String>,
    pub priority: Option<String>,
    pub assignee_id: Option<Uuid>,
    pub due_date: Option<Date>,
    pub parent_id: Option<Uuid>,
}

pub async fn create_task(
    State(state): State<AppState>,
    me: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(i): Json<TaskInput>,
) -> AppResult<(StatusCode, Json<Value>)> {
    if !access(&state, &me, project_id).await?.manage {
        return Err(AppError::Forbidden);
    }
    if let Some(parent) = i.parent_id {
        let ok: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM tasks WHERE id = $1 AND project_id = $2")
            .bind(parent)
            .bind(project_id)
            .fetch_optional(&state.pool)
            .await?;
        ok.ok_or_else(|| AppError::BadRequest("Tâche parente introuvable dans ce projet.".into()))?;
    }
    if let Some(a) = i.assignee_id {
        ensure_active_user(&state, a).await?;
    }
    let id = Uuid::new_v4();
    let status = one_of(i.status.as_deref().unwrap_or("a_faire"), TASK_STATUSES, "Statut")?;
    sqlx::query(
        "INSERT INTO tasks (id, project_id, parent_id, title, description, status, priority, assignee_id, due_date,
                            completed_at, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, CASE WHEN $6 = 'termine' THEN now() END, $10)",
    )
    .bind(id)
    .bind(project_id)
    .bind(i.parent_id)
    .bind(req_text(i.title, 200, "Le titre de la tâche")?)
    .bind(opt_text(i.description, 4000, "La description")?)
    .bind(&status)
    .bind(one_of(i.priority.as_deref().unwrap_or("normale"), PRIORITIES, "Priorité")?)
    .bind(i.assignee_id)
    .bind(i.due_date)
    .bind(me.id)
    .execute(&state.pool)
    .await?;
    touch_project(&state, project_id).await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

async fn task_project(state: &AppState, task_id: Uuid) -> AppResult<(Uuid, Option<Uuid>)> {
    sqlx::query_as("SELECT project_id, assignee_id FROM tasks WHERE id = $1")
        .bind(task_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::NotFound)
}

async fn touch_project(state: &AppState, project_id: Uuid) -> AppResult<()> {
    sqlx::query("UPDATE projects SET updated_at = now() WHERE id = $1").bind(project_id).execute(&state.pool).await?;
    Ok(())
}

/// Full edit of a task (managers and project lead).
pub async fn update_task(
    State(state): State<AppState>,
    me: CurrentUser,
    Path(id): Path<Uuid>,
    Json(i): Json<TaskInput>,
) -> AppResult<StatusCode> {
    let (project_id, _) = task_project(&state, id).await?;
    if !access(&state, &me, project_id).await?.manage {
        return Err(AppError::Forbidden);
    }
    if let Some(a) = i.assignee_id {
        ensure_active_user(&state, a).await?;
    }
    let status = one_of(i.status.as_deref().unwrap_or("a_faire"), TASK_STATUSES, "Statut")?;
    sqlx::query(
        "UPDATE tasks SET title = $2, description = $3, status = $4, priority = $5, assignee_id = $6, due_date = $7,
                completed_at = CASE WHEN $4 = 'termine' THEN coalesce(completed_at, now()) END, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(req_text(i.title, 200, "Le titre de la tâche")?)
    .bind(opt_text(i.description, 4000, "La description")?)
    .bind(&status)
    .bind(one_of(i.priority.as_deref().unwrap_or("normale"), PRIORITIES, "Priorité")?)
    .bind(i.assignee_id)
    .bind(i.due_date)
    .execute(&state.pool)
    .await?;
    touch_project(&state, project_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct StatusInput {
    pub status: String,
}

/// Status change: also allowed to the person the task is assigned to.
pub async fn set_task_status(
    State(state): State<AppState>,
    me: CurrentUser,
    Path(id): Path<Uuid>,
    Json(i): Json<StatusInput>,
) -> AppResult<StatusCode> {
    let (project_id, assignee) = task_project(&state, id).await?;
    let a = access(&state, &me, project_id).await?;
    if !a.manage && assignee != Some(me.id) {
        return Err(AppError::Forbidden);
    }
    let status = one_of(&i.status, TASK_STATUSES, "Statut")?;
    sqlx::query(
        "UPDATE tasks SET status = $2, completed_at = CASE WHEN $2 = 'termine' THEN coalesce(completed_at, now()) END,
                updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(&status)
    .execute(&state.pool)
    .await?;
    touch_project(&state, project_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_task(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    let (project_id, _) = task_project(&state, id).await?;
    if !access(&state, &me, project_id).await?.manage {
        return Err(AppError::Forbidden);
    }
    sqlx::query("DELETE FROM tasks WHERE id = $1").bind(id).execute(&state.pool).await?;
    touch_project(&state, project_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize, FromRow)]
pub struct MyTask {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub due_date: Option<Date>,
    pub overdue: bool,
}

pub async fn my_tasks_rows(state: &AppState, user_id: Uuid, limit: i64) -> AppResult<Vec<MyTask>> {
    Ok(sqlx::query_as(
        "SELECT t.id, t.project_id, p.name AS project_name, t.title, t.status, t.priority, t.due_date,
                coalesce(t.due_date < (now() AT TIME ZONE 'Africa/Abidjan')::date, false) AS overdue
         FROM tasks t JOIN projects p ON p.id = t.project_id
         WHERE t.assignee_id = $1 AND t.status <> 'termine'
         ORDER BY t.due_date NULLS LAST, array_position(ARRAY['urgente','haute','normale','basse'], t.priority)
         LIMIT $2",
    )
    .bind(user_id)
    .bind(limit)
    .fetch_all(&state.pool)
    .await?)
}

pub async fn my_tasks(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    Ok(Json(json!({ "tasks": my_tasks_rows(&state, me.id, 200).await? })))
}
