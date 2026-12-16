//! The company as it appears on quotes and invoices, and the default terms.

use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::ROLES;
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    journal,
    modules::{opt_text, req_text, require_manager, require_roles},
    security::client::Client,
    state::AppState,
};

#[derive(Serialize, Deserialize, FromRow, Clone, Default)]
pub struct Settings {
    pub company_name: String,
    pub legal_name: Option<String>,
    pub legal_form: Option<String>,
    pub share_capital: Option<String>,
    pub signatory_name: Option<String>,
    pub signatory_title: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub rccm: Option<String>,
    pub tax_id: Option<String>,
    pub tax_regime: Option<String>,
    pub tax_office: Option<String>,
    pub bank_name: Option<String>,
    pub bank_account: Option<String>,
    pub default_terms: Option<String>,
    pub default_notes: Option<String>,
    pub payment_days: i32,
    pub quote_validity_days: i32,
}

pub async fn load(state: &AppState) -> AppResult<Settings> {
    Ok(sqlx::query_as(
        "SELECT company_name, legal_name, legal_form, share_capital, signatory_name, signatory_title, address, phone, email, website, rccm, tax_id, tax_regime, tax_office, bank_name, bank_account,
                default_terms, default_notes, payment_days, quote_validity_days
         FROM billing_settings",
    )
    .fetch_one(&state.pool)
    .await?)
}

pub async fn get(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Settings>> {
    require_roles(&me, ROLES)?;
    Ok(Json(load(&state).await?))
}

pub async fn update(State(state): State<AppState>, me: CurrentUser, client: Client, Json(s): Json<Settings>) -> AppResult<StatusCode> {
    require_manager(&me)?;
    if !(0..=365).contains(&s.payment_days) || !(1..=365).contains(&s.quote_validity_days) {
        return Err(AppError::BadRequest("Délais : de 0 à 365 jours.".into()));
    }
    sqlx::query(
        "UPDATE billing_settings SET company_name = $1, address = $2, phone = $3, email = $4, website = $5, rccm = $6, tax_id = $7,
                tax_regime = $8, tax_office = $9, bank_name = $10, bank_account = $11, default_terms = $12, default_notes = $13,
                payment_days = $14, quote_validity_days = $15, updated_by = $16, legal_name = $17, legal_form = $18,
                share_capital = $19, signatory_name = $20, signatory_title = $21, updated_at = now()",
    )
    .bind(req_text(s.company_name, 120, "La raison sociale")?)
    .bind(opt_text(s.address, 240, "L'adresse")?)
    .bind(opt_text(s.phone, 60, "Le téléphone")?)
    .bind(opt_text(s.email, 254, "L'email")?)
    .bind(opt_text(s.website, 120, "Le site web")?)
    .bind(opt_text(s.rccm, 60, "Le RCCM")?)
    .bind(opt_text(s.tax_id, 40, "Le compte contribuable")?)
    .bind(opt_text(s.tax_regime, 80, "Le régime d'imposition")?)
    .bind(opt_text(s.tax_office, 120, "Le centre des impôts")?)
    .bind(opt_text(s.bank_name, 120, "La banque")?)
    .bind(opt_text(s.bank_account, 80, "Le RIB")?)
    .bind(opt_text(s.default_terms, 2000, "Les conditions")?)
    .bind(opt_text(s.default_notes, 2000, "Les mentions")?)
    .bind(s.payment_days)
    .bind(s.quote_validity_days)
    .bind(me.id)
    .bind(opt_text(s.legal_name, 200, "La raison sociale complète")?)
    .bind(opt_text(s.legal_form, 80, "La forme juridique")?)
    .bind(opt_text(s.share_capital, 60, "Le capital")?)
    .bind(opt_text(s.signatory_name, 120, "Le signataire")?)
    .bind(opt_text(s.signatory_title, 120, "La fonction du signataire")?)
    .execute(&state.pool)
    .await?;
    journal::trace(&state, &me, &client, "billing_settings_changed", "Paramètres de facturation").await;
    Ok(StatusCode::NO_CONTENT)
}
