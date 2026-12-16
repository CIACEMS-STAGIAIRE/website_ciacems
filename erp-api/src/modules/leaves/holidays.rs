//! Public holidays: listed for everyone, managed by the administrator.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::{Value, json};
use time::Date;

use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    journal,
    modules::req_text,
    security::client::Client,
    state::AppState,
    users::Role,
};

#[derive(Deserialize)]
pub struct YearQuery {
    pub year: Option<i32>,
}

pub async fn list(State(state): State<AppState>, _me: CurrentUser, Query(q): Query<YearQuery>) -> AppResult<Json<Value>> {
    let year = q.year.unwrap_or_else(|| super::today(&state.config).year());
    let rows: Vec<(Date, String)> =
        sqlx::query_as("SELECT day, label FROM public_holidays WHERE extract(year FROM day) = $1 ORDER BY day").bind(year).fetch_all(&state.pool).await?;
    let list: Vec<Value> = rows.into_iter().map(|(day, label)| json!({ "day": day.to_string(), "label": label })).collect();
    Ok(Json(json!({ "holidays": list })))
}

#[derive(Deserialize)]
pub struct NewHoliday {
    pub day: Date,
    pub label: String,
}

pub async fn create(State(state): State<AppState>, me: CurrentUser, client: Client, Json(b): Json<NewHoliday>) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    let label = req_text(b.label, 100, "Le nom du jour férié")?;
    let done = sqlx::query("INSERT INTO public_holidays (day, label) VALUES ($1, $2) ON CONFLICT (day) DO NOTHING")
        .bind(b.day)
        .bind(&label)
        .execute(&state.pool)
        .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict("Ce jour est déjà férié.".into()));
    }
    journal::trace(&state, &me, &client, "holiday_added", format!("{} — {label}", b.day)).await;
    Ok(StatusCode::CREATED)
}

pub async fn delete(State(state): State<AppState>, me: CurrentUser, client: Client, Path(day): Path<Date>) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    let label: Option<String> = sqlx::query_scalar("DELETE FROM public_holidays WHERE day = $1 RETURNING label").bind(day).fetch_optional(&state.pool).await?;
    let Some(label) = label else {
        return Err(AppError::NotFound);
    };
    journal::trace(&state, &me, &client, "holiday_removed", format!("{day} — {label}")).await;
    Ok(StatusCode::NO_CONTENT)
}
