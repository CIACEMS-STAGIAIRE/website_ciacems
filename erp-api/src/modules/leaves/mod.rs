//! Lot 6: leave requests, balances and public holidays.

pub mod balances;
pub mod days;
pub mod holidays;
pub mod requests;
pub mod rules;

use time::{Date, OffsetDateTime};

use crate::config::Config;

/// Today in Abidjan (UTC), or the date fixed by the tests.
pub fn today(cfg: &Config) -> Date {
    cfg.today_override.unwrap_or_else(|| OffsetDateTime::now_utc().date())
}
