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
