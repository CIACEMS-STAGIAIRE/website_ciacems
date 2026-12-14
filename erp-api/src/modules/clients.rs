use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

use super::{one_of, opt_text, req_text, require_roles};
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    state::AppState,
    users::{Role, looks_like_email},
};

const KINDS: &[&str] = &["entreprise", "administration", "ong", "particulier"];
/// Clients are managed by the direction and the assistant.
const ROLES: &[Role] = &[Role::Admin, Role::Direction, Role::Assistante];

#[derive(Serialize, FromRow)]
pub struct Client {
    pub id: Uuid,
    pub name: String,
    pub kind: String,
    pub contact_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub city: Option<String>,
    pub address: Option<String>,
    pub notes: Option<String>,
    /// Taxpayer account number (« compte contribuable »), printed on invoices.
    pub tax_id: Option<String>,
    pub is_archived: bool,
    pub project_count: i64,
    pub active_projects: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

macro_rules! client_select {
    ($tail:literal) => {
        concat!("SELECT c.id, c.name, c.kind, c.contact_name, c.email, c.phone, c.city, c.address, c.notes, c.tax_id, c.is_archived,
        (SELECT count(*) FROM projects p WHERE p.client_id = c.id) AS project_count,
        (SELECT count(*) FROM projects p WHERE p.client_id = c.id AND p.status = 'en_cours') AS active_projects,
        c.created_at
 FROM clients c", $tail)
    };
}

#[derive(Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    pub archived: bool,
}

pub async fn list(State(state): State<AppState>, me: CurrentUser, Query(q): Query<ListQuery>) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    let rows: Vec<Client> = sqlx::query_as(client_select!(" WHERE c.is_archived = $1 ORDER BY lower(c.name)"))
        .bind(q.archived)
        .fetch_all(&state.pool)
        .await?;
    Ok(Json(json!({ "clients": rows })))
}


#[derive(Deserialize)]
pub struct ClientInput {
    pub name: String,
    pub kind: Option<String>,
    pub contact_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub city: Option<String>,
    pub address: Option<String>,
    pub notes: Option<String>,
    pub tax_id: Option<String>,
    pub is_archived: Option<bool>,
}

struct Clean {
    name: String,
    kind: String,
    contact_name: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    city: Option<String>,
    address: Option<String>,
    notes: Option<String>,
    tax_id: Option<String>,
}

fn clean(i: ClientInput) -> AppResult<Clean> {
    let email = opt_text(i.email, 254, "L'email")?.map(|e| e.to_lowercase());
    if let Some(e) = &email
        && !looks_like_email(e) {
            return Err(AppError::BadRequest("Adresse email du client invalide.".into()));
        }
    Ok(Clean {
        name: req_text(i.name, 160, "Le nom du client")?,
        kind: one_of(i.kind.as_deref().unwrap_or("entreprise"), KINDS, "Type de client")?,
        contact_name: opt_text(i.contact_name, 120, "Le contact")?,
        email,
        phone: opt_text(i.phone, 40, "Le téléphone")?,
        city: opt_text(i.city, 80, "La ville")?,
        address: opt_text(i.address, 240, "L'adresse")?,
        notes: opt_text(i.notes, 4000, "Les notes")?,
        tax_id: opt_text(i.tax_id, 40, "Le compte contribuable")?,
    })
}

fn duplicate(e: sqlx::Error) -> AppError {
    match e {
        sqlx::Error::Database(d) if d.is_unique_violation() => AppError::Conflict("Un client porte déjà ce nom.".into()),
        e => e.into(),
    }
}

pub async fn create(State(state): State<AppState>, me: CurrentUser, Json(input): Json<ClientInput>) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, ROLES)?;
    let c = clean(input)?;
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO clients (id, name, kind, contact_name, email, phone, city, address, notes, created_by, tax_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(id)
    .bind(&c.name)
    .bind(&c.kind)
    .bind(&c.contact_name)
    .bind(&c.email)
    .bind(&c.phone)
    .bind(&c.city)
    .bind(&c.address)
    .bind(&c.notes)
    .bind(me.id)
    .bind(&c.tax_id)
    .execute(&state.pool)
    .await
    .map_err(duplicate)?;
    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

pub async fn get(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    let client: Client = sqlx::query_as(client_select!(" WHERE c.id = $1"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::NotFound)?;
    let projects = super::projects::list_for_client(&state, id).await?;
    Ok(Json(json!({ "client": client, "projects": projects })))
}

pub async fn update(
    State(state): State<AppState>,
    me: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ClientInput>,
) -> AppResult<StatusCode> {
    require_roles(&me, ROLES)?;
    let archived = input.is_archived.unwrap_or(false);
    let c = clean(input)?;
    let r = sqlx::query(
        "UPDATE clients SET name = $2, kind = $3, contact_name = $4, email = $5, phone = $6, city = $7, address = $8,
                notes = $9, is_archived = $10, tax_id = $11, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(&c.name)
    .bind(&c.kind)
    .bind(&c.contact_name)
    .bind(&c.email)
    .bind(&c.phone)
    .bind(&c.city)
    .bind(&c.address)
    .bind(&c.notes)
    .bind(archived)
    .bind(&c.tax_id)
    .execute(&state.pool)
    .await
    .map_err(duplicate)?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
