//! Documents from CIACEMS templates (lot 7): official letter, work and internship certificates,
//! mission order. Draft, then validated with a number of the outgoing register, then signed in
//! the parapheur.

pub mod pdf;
pub mod templates;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sqlx::FromRow;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use self::templates::Fields;
use super::{leaves, require_roles, sales::settings, signatures};
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    journal,
    security::client::Client,
    state::AppState,
    users::Role,
};

const ROLES: &[Role] = &[Role::Admin, Role::Direction, Role::Assistante];

#[derive(FromRow, Serialize)]
pub struct Row {
    pub id: Uuid,
    pub template: String,
    pub status: String,
    pub number: Option<String>,
    pub title: String,
    pub subject_user_id: Option<Uuid>,
    #[serde(skip)]
    pub fields: String,
    pub issue_date: Option<Date>,
    #[serde(skip)]
    pub company_snapshot: Option<String>,
    pub signature_request_id: Option<Uuid>,
    pub signature_status: Option<String>,
    pub signature_reference: Option<String>,
    pub created_by_name: Option<String>,
    pub validated_by_name: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

macro_rules! select {
    ($rest:literal) => {
        concat!(
            "SELECT l.id, l.template, l.status, l.number, l.title, l.subject_user_id, l.fields, l.issue_date, l.company_snapshot,
                    l.signature_request_id, s.status AS signature_status, s.reference AS signature_reference,
                    c.full_name AS created_by_name, v.full_name AS validated_by_name, l.created_at, l.updated_at
             FROM letters l
             LEFT JOIN signature_requests s ON s.id = l.signature_request_id
             LEFT JOIN users c ON c.id = l.created_by
             LEFT JOIN users v ON v.id = l.validated_by ",
            $rest
        )
    };
}

fn fields_of(r: &Row) -> Fields {
    serde_json::from_str(&r.fields).unwrap_or_default()
}

fn out(r: &Row) -> Value {
    let mut v = json!(r);
    v["fields"] = json!(fields_of(r));
    v
}

async fn fetch(state: &AppState, id: Uuid) -> AppResult<Row> {
    sqlx::query_as(select!("WHERE l.id = $1")).bind(id).fetch_optional(&state.pool).await?.ok_or(AppError::NotFound)
}

#[derive(Deserialize)]
pub struct ListQuery {
    pub template: Option<String>,
    pub year: Option<i32>,
    pub q: Option<String>,
}

pub async fn list(State(state): State<AppState>, me: CurrentUser, Query(q): Query<ListQuery>) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    let search = q.q.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(|s| format!("%{}%", s.replace(['%', '_', '\\'], "")));
    let rows: Vec<Row> = sqlx::query_as(select!(
        "WHERE ($1::text IS NULL OR l.template = $1)
           AND ($2::int IS NULL OR EXTRACT(year FROM coalesce(l.issue_date, l.created_at::date))::int = $2)
           AND ($3::text IS NULL OR l.title ILIKE $3 OR l.number ILIKE $3 OR l.fields ILIKE $3)
         ORDER BY coalesce(l.issue_date, l.created_at::date) DESC, l.created_at DESC
         LIMIT 500"
    ))
    .bind(&q.template)
    .bind(q.year)
    .bind(search)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({ "letters": rows.iter().map(out).collect::<Vec<_>>() })))
}

pub async fn get(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    Ok(Json(json!({ "letter": out(&fetch(&state, id).await?) })))
}

#[derive(Deserialize)]
pub struct LetterInput {
    pub template: String,
    pub subject_user_id: Option<Uuid>,
    #[serde(default)]
    pub fields: Map<String, Value>,
}

async fn checked(state: &AppState, input: LetterInput) -> AppResult<(String, Option<Uuid>, Fields, String)> {
    let fields = templates::clean(&input.template, input.fields)?;
    if let Some(u) = input.subject_user_id {
        let found: Option<Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE id = $1").bind(u).fetch_optional(&state.pool).await?;
        found.ok_or_else(|| AppError::BadRequest("Personne introuvable.".into()))?;
    }
    let title = templates::title(&input.template, &fields);
    Ok((input.template, input.subject_user_id, fields, title))
}

pub async fn create(State(state): State<AppState>, me: CurrentUser, Json(input): Json<LetterInput>) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, ROLES)?;
    let (template, subject, fields, title) = checked(&state, input).await?;
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO letters (id, template, title, subject_user_id, fields, created_by, updated_by) VALUES ($1, $2, $3, $4, $5, $6, $6)",
    )
    .bind(id)
    .bind(&template)
    .bind(&title)
    .bind(subject)
    .bind(serde_json::to_string(&fields).map_err(anyhow::Error::from)?)
    .bind(me.id)
    .execute(&state.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(json!({ "letter": out(&fetch(&state, id).await?) }))))
}

fn frozen() -> AppError {
    AppError::Conflict("Ce document est validé : il ne change plus. Faites-en un nouveau si besoin.".into())
}

pub async fn update(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>, Json(input): Json<LetterInput>) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    let current = fetch(&state, id).await?;
    if current.status != "brouillon" {
        return Err(frozen());
    }
    if input.template != current.template {
        return Err(AppError::BadRequest("Le modèle d'un document ne change pas.".into()));
    }
    let (_, subject, fields, title) = checked(&state, input).await?;
    let done = sqlx::query(
        "UPDATE letters SET title = $2, subject_user_id = $3, fields = $4, updated_by = $5, updated_at = now() WHERE id = $1 AND status = 'brouillon'",
    )
    .bind(id)
    .bind(&title)
    .bind(subject)
    .bind(serde_json::to_string(&fields).map_err(anyhow::Error::from)?)
    .bind(me.id)
    .execute(&state.pool)
    .await?;
    if done.rows_affected() == 0 {
        return Err(frozen());
    }
    Ok(Json(json!({ "letter": out(&fetch(&state, id).await?) })))
}

pub async fn delete(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    require_roles(&me, ROLES)?;
    let current = fetch(&state, id).await?;
    let done = sqlx::query("DELETE FROM letters WHERE id = $1 AND status = 'brouillon'").bind(id).execute(&state.pool).await?;
    if done.rows_affected() == 0 {
        return Err(frozen());
    }
    journal::trace(&state, &me, &client, "letter_deleted", format!("brouillon — {}", current.title)).await;
    Ok(StatusCode::NO_CONTENT)
}

/// The document gets its number in the outgoing register and the company as printed today.
pub async fn validate(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    let current = fetch(&state, id).await?;
    if current.status != "brouillon" {
        return Err(frozen());
    }
    let today = leaves::today(&state.config);
    let series = templates::series(&current.template);
    let company = settings::load(&state).await?;
    let mut tx = state.pool.begin().await?;
    let n: i32 = sqlx::query_scalar(
        "INSERT INTO letter_counters (series, year, n) VALUES ($1, $2, 1)
         ON CONFLICT (series, year) DO UPDATE SET n = letter_counters.n + 1 RETURNING n",
    )
    .bind(series)
    .bind(today.year())
    .fetch_one(&mut *tx)
    .await?;
    let number = format!("{n:03}/{}/CIACEMS/{series}", today.year());
    let done = sqlx::query(
        "UPDATE letters SET status = 'valide', number = $2, issue_date = $3, company_snapshot = $4, validated_by = $5, validated_at = now(),
                updated_by = $5, updated_at = now()
         WHERE id = $1 AND status = 'brouillon'",
    )
    .bind(id)
    .bind(&number)
    .bind(today)
    .bind(serde_json::to_string(&company).map_err(anyhow::Error::from)?)
    .bind(me.id)
    .execute(&mut *tx)
    .await?;
    if done.rows_affected() == 0 {
        return Err(frozen());
    }
    tx.commit().await?;
    journal::trace(&state, &me, &client, "letter_validated", format!("{number} — {}", current.title)).await;
    Ok(Json(json!({ "letter": out(&fetch(&state, id).await?) })))
}

async fn render(state: &AppState, r: &Row) -> AppResult<Vec<u8>> {
    let company = match r.company_snapshot.as_deref().and_then(|s| serde_json::from_str(s).ok()) {
        Some(c) => c,
        None => settings::load(state).await?,
    };
    let fields = fields_of(r);
    let template = r.template.clone();
    let number = r.number.clone();
    let date = r.issue_date.unwrap_or_else(|| leaves::today(&state.config));
    let bytes = tokio::task::spawn_blocking(move || {
        pdf::render(&pdf::Letter { template: &template, number: number.as_deref(), date, fields: &fields, company: &company })
    })
    .await
    .map_err(anyhow::Error::from)??;
    Ok(bytes)
}

fn file_name(r: &Row) -> String {
    let base = match &r.number {
        Some(n) => format!("{} {}", templates::template_label(&r.template), n.replace('/', "-")),
        None => format!("{} brouillon", templates::template_label(&r.template)),
    };
    base.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect::<String>() + ".pdf"
}

pub async fn download(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Response> {
    require_roles(&me, ROLES)?;
    let r = fetch(&state, id).await?;
    let bytes = render(&state, &r).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf".to_owned()),
            (header::CONTENT_DISPOSITION, format!("inline; filename=\"{}\"", file_name(&r))),
            (header::CACHE_CONTROL, "private, no-store".to_owned()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        ],
        bytes,
    )
        .into_response())
}

#[derive(Deserialize, Default)]
pub struct ToSign {
    #[serde(default)]
    pub urgent: bool,
    pub signer_id: Option<Uuid>,
    pub note: Option<String>,
}

/// The validated document goes to the DG's signature in the parapheur, once.
pub async fn to_parapheur(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(body): Json<ToSign>,
) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, ROLES)?;
    let r = fetch(&state, id).await?;
    let Some(number) = &r.number else {
        return Err(AppError::Conflict("Validez d'abord le document : il recevra son numéro.".into()));
    };
    if r.signature_request_id.is_some() && r.signature_status.as_deref() != Some("annule") {
        return Err(AppError::Conflict("Ce document est déjà au parapheur.".into()));
    }
    let bytes = render(&state, &r).await?;
    let request = signatures::submit_generated(
        &state,
        &me,
        &client,
        signatures::Generated {
            bytes,
            file_name: file_name(&r),
            title: format!("{} ({number})", r.title),
            note: body.note,
            category: templates::category(&r.template),
            urgent: body.urgent,
            signer_id: body.signer_id,
        },
    )
    .await?;
    sqlx::query("UPDATE letters SET signature_request_id = $2, updated_at = now() WHERE id = $1").bind(id).bind(request.id).execute(&state.pool).await?;
    journal::trace(&state, &me, &client, "letter_to_parapheur", format!("{number} — {}", r.title)).await;
    Ok((StatusCode::CREATED, Json(json!({ "request": request }))))
}
