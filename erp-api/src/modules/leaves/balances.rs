//! Paid-leave balance: earned (2.2 days a month) + adjustments − paid leave accepted.

use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use super::{days, today};
use crate::{config::Config, error::AppResult, users::Role};

/// Amounts in tenths of a day; serialised in days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Balance {
    pub accrued: i32,
    pub adjustments: i32,
    pub taken: i32,
    pub pending: i32,
    pub balance: i32,
    pub missing_start_date: bool,
}

#[derive(Serialize)]
pub struct BalanceJson {
    pub accrued: f64,
    pub adjustments: f64,
    pub taken: f64,
    pub pending: f64,
    pub balance: f64,
    pub missing_start_date: bool,
}

pub fn in_days(tenths: i32) -> f64 {
    f64::from(tenths) / 10.0
}

impl Balance {
    pub fn json(&self) -> BalanceJson {
        BalanceJson {
            accrued: in_days(self.accrued),
            adjustments: in_days(self.adjustments),
            taken: in_days(self.taken),
            pending: in_days(self.pending),
            balance: in_days(self.balance),
            missing_start_date: self.missing_start_date,
        }
    }
}

pub async fn balance_of(pool: &PgPool, user_id: Uuid, cfg: &Config) -> AppResult<Balance> {
    let (role, start_date): (String, Option<time::Date>) =
        sqlx::query_as("SELECT role, start_date FROM users WHERE id = $1").bind(user_id).fetch_one(pool).await?;
    let trainee = Role::parse(&role) == Some(Role::Stagiaire);
    let accrued = if trainee { 0 } else { days::accrued_tenths(start_date, cfg.leave_start_date, today(cfg)) };
    let (adjustments, taken, pending): (i32, i32, i32) = sqlx::query_as(
        "SELECT coalesce((SELECT sum(days * 10) FROM leave_adjustments WHERE user_id = $1), 0)::int,
                coalesce((SELECT sum(days * 10) FROM leave_requests WHERE user_id = $1 AND kind = 'conge_paye' AND status = 'acceptee'), 0)::int,
                coalesce((SELECT sum(days * 10) FROM leave_requests WHERE user_id = $1 AND kind = 'conge_paye' AND status = 'en_attente'), 0)::int",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(Balance {
        accrued,
        adjustments,
        taken,
        pending,
        balance: accrued + adjustments - taken,
        missing_start_date: !trainee && start_date.is_none(),
    })
}

// ---------------------------------------------------------------------------
// Routes
// ---------------------------------------------------------------------------

use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::{Value, json};
use time::OffsetDateTime;

use super::rules;
use crate::{auth::CurrentUser, error::AppError, journal, modules::req_text, security::client::Client, state::AppState};

/// My own balance.
pub async fn mine(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    Ok(Json(serde_json::to_value(balance_of(&state.pool, me.id, &state.config).await?.json()).map_err(|e| AppError::Internal(e.into()))?))
}

/// Everyone's balance that I may see (deciders), trainees excluded (they earn none).
pub async fn all(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    if !rules::is_decider(&me) {
        return Err(AppError::Forbidden);
    }
    let people: Vec<(Uuid, String, String, String, Option<time::Date>)> = sqlx::query_as(
        "SELECT id, full_name, email, role, start_date FROM users WHERE is_active AND role <> 'stagiaire' ORDER BY lower(full_name)",
    )
    .fetch_all(&state.pool)
    .await?;
    let mut out = Vec::new();
    for (id, name, email, role, start_date) in people {
        let role = Role::parse(&role).unwrap_or(Role::Employe);
        if !rules::can_see(&me, id, role) {
            continue;
        }
        let b = balance_of(&state.pool, id, &state.config).await?;
        out.push(json!({
            "user_id": id, "full_name": name, "email": email, "role": role.as_str(),
            "start_date": start_date.map(|d| d.to_string()),
            "can_adjust": can_adjust(&me, id, role),
            "balance": b.json(),
        }));
    }
    Ok(Json(json!({ "balances": out })))
}

/// Deciders adjust the balances they see, never their own.
fn can_adjust(me: &CurrentUser, user: Uuid, role: Role) -> bool {
    rules::is_decider(me) && me.id != user && rules::can_see(me, user, role)
}

async fn role_of(state: &AppState, user: Uuid) -> AppResult<Role> {
    let role: Option<String> = sqlx::query_scalar("SELECT role FROM users WHERE id = $1").bind(user).fetch_optional(&state.pool).await?;
    role.and_then(|r| Role::parse(&r)).ok_or(AppError::NotFound)
}

#[derive(Deserialize)]
pub struct AdjustQuery {
    pub user_id: Uuid,
}

pub async fn adjustments(State(state): State<AppState>, me: CurrentUser, Query(q): Query<AdjustQuery>) -> AppResult<Json<Value>> {
    let role = role_of(&state, q.user_id).await?;
    if !(rules::is_decider(&me) && rules::can_see(&me, q.user_id, role)) {
        return Err(AppError::Forbidden);
    }
    let rows: Vec<(Uuid, i32, String, Option<String>, OffsetDateTime)> = sqlx::query_as(
        "SELECT a.id, (a.days * 10)::int, a.reason, u.full_name, a.created_at
         FROM leave_adjustments a LEFT JOIN users u ON u.id = a.created_by WHERE a.user_id = $1 ORDER BY a.created_at DESC",
    )
    .bind(q.user_id)
    .fetch_all(&state.pool)
    .await?;
    let list: Vec<Value> = rows
        .into_iter()
        .map(|(id, tenths, reason, by, at)| {
            json!({ "id": id, "days": in_days(tenths), "reason": reason, "created_by_name": by,
                    "created_at": at.format(&time::format_description::well_known::Rfc3339).ok() })
        })
        .collect();
    Ok(Json(json!({ "adjustments": list })))
}

#[derive(Deserialize)]
pub struct NewAdjustment {
    pub user_id: Uuid,
    pub days: f64,
    pub reason: String,
}

pub async fn adjust(State(state): State<AppState>, me: CurrentUser, client: Client, Json(b): Json<NewAdjustment>) -> AppResult<(StatusCode, Json<Value>)> {
    let role = role_of(&state, b.user_id).await?;
    if !can_adjust(&me, b.user_id, role) {
        return Err(AppError::Forbidden);
    }
    let tenths = (b.days * 10.0).round();
    if !b.days.is_finite() || tenths == 0.0 || tenths.abs() > 600.0 || (tenths as i64) % 5 != 0 || (b.days * 10.0 - tenths).abs() > 1e-6 {
        return Err(AppError::BadRequest("Ajustement : un nombre de jours non nul, par demi-journée, 60 au plus.".into()));
    }
    let reason = req_text(b.reason, 300, "Le motif")?;
    sqlx::query("INSERT INTO leave_adjustments (id, user_id, days, reason, created_by) VALUES ($1, $2, $3::numeric / 10, $4, $5)")
        .bind(Uuid::new_v4())
        .bind(b.user_id)
        .bind(tenths as i32)
        .bind(&reason)
        .bind(me.id)
        .execute(&state.pool)
        .await?;
    let name: String = sqlx::query_scalar("SELECT full_name FROM users WHERE id = $1").bind(b.user_id).fetch_one(&state.pool).await?;
    let signed = if tenths > 0.0 { "+" } else { "" };
    journal::trace(&state, &me, &client, "leave_balance_adjusted", format!("{name} — {signed}{} — {reason}", days::format_days(tenths as i32))).await;
    let balance = balance_of(&state.pool, b.user_id, &state.config).await?;
    Ok((StatusCode::CREATED, Json(json!({ "balance": balance.json() }))))
}
