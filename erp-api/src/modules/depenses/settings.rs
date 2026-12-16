//! Structures (CIACEMS, CPDK, CPMT, Tingrela…), expense categories and the number the next
//! OD of the year will take. Written by the administrator.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use uuid::Uuid;

use super::ROLES_SETTINGS;
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    journal,
    modules::{leaves, req_text, require_roles},
    security::client::Client,
    state::AppState,
    users::Role,
};

#[derive(Serialize, FromRow)]
pub struct Choice {
    pub id: Uuid,
    pub name: String,
    pub active: bool,
}

/// The two editable lists (fixed queries: the table is never taken from the request).
#[derive(Clone, Copy)]
pub enum List {
    Structures,
    Categories,
}

impl List {
    /// The word the journal uses.
    fn noun(self) -> &'static str {
        match self {
            List::Structures => "structure",
            List::Categories => "catégorie",
        }
    }

    fn select(self) -> &'static str {
        match self {
            List::Structures => {
                "SELECT id, name, active FROM expense_structures ORDER BY position, lower(name)"
            }
            List::Categories => {
                "SELECT id, name, active FROM expense_categories ORDER BY position, lower(name)"
            }
        }
    }
    fn insert(self) -> &'static str {
        match self {
            List::Structures => {
                "INSERT INTO expense_structures (id, name, position) VALUES ($1, $2, (SELECT coalesce(max(position), 0) + 1 FROM expense_structures))"
            }
            List::Categories => {
                "INSERT INTO expense_categories (id, name, position) VALUES ($1, $2, (SELECT coalesce(max(position), 0) + 1 FROM expense_categories))"
            }
        }
    }
    fn update(self) -> &'static str {
        match self {
            List::Structures => {
                "UPDATE expense_structures SET name = $2, active = $3 WHERE id = $1"
            }
            List::Categories => {
                "UPDATE expense_categories SET name = $2, active = $3 WHERE id = $1"
            }
        }
    }
    fn key(self) -> &'static str {
        match self {
            List::Structures => "structure",
            List::Categories => "category",
        }
    }
    fn taken(self) -> &'static str {
        match self {
            List::Structures => "Une structure porte déjà ce nom.",
            List::Categories => "Une catégorie porte déjà ce nom.",
        }
    }
}

async fn choices(state: &AppState, list: List) -> AppResult<Vec<Choice>> {
    Ok(sqlx::query_as(list.select()).fetch_all(&state.pool).await?)
}

/// Number the next OD of this year will take.
pub(crate) async fn next_number(state: &AppState, year: i32) -> AppResult<i32> {
    let n: Option<i32> = sqlx::query_scalar("SELECT n FROM expense_counters WHERE year = $1")
        .bind(year)
        .fetch_optional(&state.pool)
        .await?;
    Ok(n.map_or(1, |n| n + 1))
}

pub async fn get(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES_SETTINGS)?;
    let year = leaves::today(&state.config).year();
    Ok(Json(json!({
        "structures": choices(&state, List::Structures).await?,
        "categories": choices(&state, List::Categories).await?,
        "next_number": { "year": year, "n": next_number(&state, year).await? },
    })))
}

#[derive(Deserialize)]
pub struct NewChoice {
    pub name: String,
}

#[derive(Deserialize)]
pub struct ChoiceInput {
    pub name: String,
    pub active: bool,
}

fn unique(list: List) -> impl Fn(sqlx::Error) -> AppError {
    move |e| match e {
        sqlx::Error::Database(d) if d.is_unique_violation() => {
            AppError::Conflict(list.taken().into())
        }
        e => e.into(),
    }
}

async fn add(
    state: AppState,
    me: CurrentUser,
    client: Client,
    list: List,
    body: NewChoice,
) -> AppResult<(StatusCode, Json<Value>)> {
    me.require(Role::Admin)?;
    let name = req_text(body.name, 80, "Le nom")?;
    let id = Uuid::new_v4();
    sqlx::query(list.insert())
        .bind(id)
        .bind(&name)
        .execute(&state.pool)
        .await
        .map_err(unique(list))?;
    journal::trace(&state, &me, &client, "expense_settings_changed", format!("{} ajoutée : {name}", list.noun())).await;
    Ok((
        StatusCode::CREATED,
        Json(json!({ list.key(): { "id": id, "name": name, "active": true } })),
    ))
}

async fn edit(
    state: AppState,
    me: CurrentUser,
    client: Client,
    list: List,
    id: Uuid,
    body: ChoiceInput,
) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    let name = req_text(body.name, 80, "Le nom")?;
    let done = sqlx::query(list.update())
        .bind(id)
        .bind(&name)
        .bind(body.active)
        .execute(&state.pool)
        .await
        .map_err(unique(list))?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    let state_word = if body.active { "" } else { " (désactivée)" };
    journal::trace(&state, &me, &client, "expense_settings_changed", format!("{} modifiée : {name}{state_word}", list.noun())).await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn add_structure(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Json(b): Json<NewChoice>,
) -> AppResult<(StatusCode, Json<Value>)> {
    add(state, me, client, List::Structures, b).await
}
pub async fn edit_structure(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(b): Json<ChoiceInput>,
) -> AppResult<StatusCode> {
    edit(state, me, client, List::Structures, id, b).await
}
pub async fn add_category(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Json(b): Json<NewChoice>,
) -> AppResult<(StatusCode, Json<Value>)> {
    add(state, me, client, List::Categories, b).await
}
pub async fn edit_category(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(b): Json<ChoiceInput>,
) -> AppResult<StatusCode> {
    edit(state, me, client, List::Categories, id, b).await
}

#[derive(Deserialize)]
pub struct NextNumber {
    pub next: i32,
}

/// Starting number of the year's series (to follow the Word series), set once.
pub async fn set_next_number(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Json(b): Json<NextNumber>,
) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    if !(1..=999_999).contains(&b.next) {
        return Err(AppError::BadRequest(
            "Le prochain numéro doit être un nombre positif.".into(),
        ));
    }
    let year = leaves::today(&state.config).year();
    let mut tx = state.pool.begin().await?;
    // Serialises with the numbering of an OD (same row lock).
    sqlx::query(
        "INSERT INTO expense_counters (year, n) VALUES ($1, 0) ON CONFLICT (year) DO NOTHING",
    )
    .bind(year)
    .execute(&mut *tx)
    .await?;
    sqlx::query("SELECT n FROM expense_counters WHERE year = $1 FOR UPDATE")
        .bind(year)
        .execute(&mut *tx)
        .await?;
    let used: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM expense_orders WHERE number IS NOT NULL AND extract(year FROM numbered_on)::int = $1)")
        .bind(year)
        .fetch_one(&mut *tx)
        .await?;
    if used {
        return Err(AppError::Conflict(
            "Des ordres de dépense sont déjà numérotés cette année : le numéro suit leur série."
                .into(),
        ));
    }
    sqlx::query("UPDATE expense_counters SET n = $2 WHERE year = $1")
        .bind(year)
        .bind(b.next - 1)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    journal::trace(&state, &me, &client, "expense_settings_changed", format!("prochain numéro : {}", b.next)).await;
    Ok(StatusCode::NO_CONTENT)
}
