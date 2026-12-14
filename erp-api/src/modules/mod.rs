//! Business modules of the ERP: clients, projects and tasks, staff, attendance (lot 2),
//! activity reports and documents (lot 3), personal shortcuts and vault (lot 4).

pub mod agenda;
pub mod attendance;
pub mod clients;
pub mod dashboard;
pub mod depenses;
pub mod documents;
pub mod leaves;
pub mod notifications;
pub mod letters;
pub mod projects;
pub mod reports;
pub mod sales;
pub mod favicon;
pub mod shortcuts;
pub mod signatures;
pub mod staff;
pub mod vault;

use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    users::Role,
};

/// Direction and administrator: see and manage everything.
pub fn is_manager(user: &CurrentUser) -> bool {
    matches!(user.role(), Some(Role::Admin | Role::Direction))
}

pub fn require_manager(user: &CurrentUser) -> AppResult<()> {
    if is_manager(user) { Ok(()) } else { Err(AppError::Forbidden) }
}

pub fn require_roles(user: &CurrentUser, roles: &[Role]) -> AppResult<()> {
    match user.role() {
        Some(r) if roles.contains(&r) => Ok(()),
        _ => Err(AppError::Forbidden),
    }
}

/// Trims an optional text; empty becomes None. Rejects text over `max` characters.
pub fn opt_text(value: Option<String>, max: usize, label: &str) -> AppResult<Option<String>> {
    let Some(v) = value.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()) else { return Ok(None) };
    if v.chars().count() > max {
        return Err(AppError::BadRequest(format!("{label} : {max} caractères au plus.")));
    }
    Ok(Some(v))
}

/// Required text.
pub fn req_text(value: String, max: usize, label: &str) -> AppResult<String> {
    opt_text(Some(value), max, label)?.ok_or_else(|| AppError::BadRequest(format!("{label} est requis.")))
}

/// Checks a value against a closed list, used for statuses and categories.
pub fn one_of(value: &str, allowed: &[&str], label: &str) -> AppResult<String> {
    if allowed.contains(&value) {
        Ok(value.to_owned())
    } else {
        Err(AppError::BadRequest(format!("{label} invalide.")))
    }
}
