//! Signature book (parapheur): the office prepares a PDF, the direction signs or refuses it.
//!
//! - A request names one signer (direction or administrator). Only that person decides.
//! - Signing asks for the account password again; several requests can be signed at once.
//! - The signed copy is the original file, unchanged, followed by an incremental update
//!   (footer on each page and a certificate page: see `pdfsign`). It is filed in Documents.
//! - Refusing takes a comment; the requester can then send a new version.
//! - Every step is kept in `signature_events`, with the fingerprint of the file concerned.

use std::time::Duration;

use axum::{
    Json,
    body::Body,
    extract::{Multipart, Path, Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use time::{Date, OffsetDateTime};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use super::{
    documents::{CATEGORIES, VISIBILITIES, content_disposition, safe_name, tokio_util_stream},
    one_of, opt_text, req_text, require_roles,
};
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    journal,
    mail::Email,
    pdfsign,
    security::client::Client,
    state::AppState,
    users::{self, Role, audit},
};

const OFFICE: &[Role] = &[Role::Admin, Role::Direction, Role::Assistante];

/// One journal line about a request: « Réf — Titre ».
async fn trace_request(state: &AppState, me: &CurrentUser, client: &Client, kind: &str, r: &Request) {
    let mut detail = format!("{} — {}", r.reference, r.title);
    if kind == "signature_requested" {
        detail.push_str(&format!(" → {}", r.signer_name));
    }
    journal::trace(state, me, client, kind, detail).await;
}
const MAX_BATCH: usize = 30;

const MONTHS: [&str; 12] =
    ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

/// "10 décembre 2026 à 10:42", Abidjan time (UTC).
fn french_datetime(t: OffsetDateTime) -> String {
    let t = t.to_offset(time::UtcOffset::UTC);
    format!("{} {} {} à {:02}:{:02}", t.day(), MONTHS[t.month() as usize - 1], t.year(), t.hour(), t.minute())
}

fn dir(state: &AppState) -> std::path::PathBuf {
    state.config.documents_dir.join("parapheur")
}

fn original_path(state: &AppState, id: Uuid, version: i32) -> std::path::PathBuf {
    dir(state).join(format!("{id}.v{version}.pdf"))
}

fn signed_path(state: &AppState, id: Uuid) -> std::path::PathBuf {
    dir(state).join(format!("{id}.signed.pdf"))
}

fn bad(msg: &str) -> AppError {
    AppError::BadRequest(msg.to_owned())
}

#[derive(Serialize, FromRow)]
pub struct Request {
    pub id: Uuid,
    pub reference: String,
    pub title: String,
    pub note: Option<String>,
    pub category: String,
    pub visibility: String,
    pub client_id: Option<Uuid>,
    pub client_name: Option<String>,
    pub project_id: Option<Uuid>,
    pub project_name: Option<String>,
    pub signer_id: Uuid,
    pub signer_name: String,
    pub requested_by: Option<Uuid>,
    pub requester_name: Option<String>,
    pub status: String,
    pub due_date: Option<Date>,
    pub urgent: bool,
    pub version: i32,
    pub file_name: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub pages: i32,
    #[serde(with = "time::serde::rfc3339::option")]
    pub decided_at: Option<OffsetDateTime>,
    pub decision_comment: Option<String>,
    pub signed_sha256: Option<String>,
    pub signed_size: Option<i64>,
    pub document_id: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

macro_rules! request_select {
    ($tail:literal) => {
        concat!(
            "SELECT r.id, r.reference, r.title, r.note, r.category, r.visibility, r.client_id, c.name AS client_name,
                    r.project_id, p.name AS project_name, r.signer_id, s.full_name AS signer_name, r.requested_by,
                    q.full_name AS requester_name, r.status, r.due_date, r.urgent, r.version, r.file_name, r.size_bytes,
                    r.sha256, r.pages, r.decided_at, r.decision_comment, r.signed_sha256, r.signed_size, r.document_id,
                    r.created_at, r.updated_at
             FROM signature_requests r
             JOIN users s ON s.id = r.signer_id
             LEFT JOIN users q ON q.id = r.requested_by
             LEFT JOIN clients c ON c.id = r.client_id
             LEFT JOIN projects p ON p.id = r.project_id ",
            $tail
        )
    };
}

#[derive(Deserialize)]
pub struct ListQuery {
    /// a_signer (mine to sign), mes_demandes (that I prepared), or all.
    pub vue: Option<String>,
    pub status: Option<String>,
}

pub async fn list(State(state): State<AppState>, me: CurrentUser, Query(q): Query<ListQuery>) -> AppResult<Json<Value>> {
    require_roles(&me, OFFICE)?;
    let status = match q.status.as_deref() {
        None | Some("") | Some("tous") => None,
        Some(s) => Some(one_of(s, &["en_attente", "signe", "refuse", "annule"], "Statut")?),
    };
    let (signer, requester) = match q.vue.as_deref() {
        Some("a_signer") => (Some(me.id), None),
        Some("mes_demandes") => (None, Some(me.id)),
        _ => (None, None),
    };
    let rows: Vec<Request> = sqlx::query_as(request_select!(
        "WHERE ($1::uuid IS NULL OR r.signer_id = $1)
           AND ($2::uuid IS NULL OR r.requested_by = $2)
           AND ($3::text IS NULL OR r.status = $3)
         ORDER BY (r.status = 'en_attente') DESC, r.urgent DESC, r.due_date ASC NULLS LAST, r.created_at DESC
         LIMIT 300"
    ))
    .bind(signer)
    .bind(requester)
    .bind(status)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({ "requests": rows })))
}

/// Number of requests waiting for this person's signature (dashboard).
pub async fn waiting_for(state: &AppState, user: Uuid) -> AppResult<i64> {
    Ok(sqlx::query_scalar("SELECT count(*) FROM signature_requests WHERE signer_id = $1 AND status = 'en_attente'")
        .bind(user)
        .fetch_one(&state.pool)
        .await?)
}

/// People who can sign: the direction and the administrators.
pub async fn signers(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    require_roles(&me, OFFICE)?;
    let rows: Vec<(Uuid, String, String, Option<String>)> = sqlx::query_as(
        "SELECT id, full_name, role, job_title FROM users WHERE is_active AND role IN ('direction', 'admin')
         ORDER BY (role = 'direction') DESC, full_name",
    )
    .fetch_all(&state.pool)
    .await?;
    let list: Vec<Value> =
        rows.into_iter().map(|(id, name, role, job)| json!({ "id": id, "full_name": name, "role": role, "job_title": job })).collect();
    Ok(Json(json!({ "signers": list })))
}

#[derive(Serialize, FromRow)]
pub struct Event {
    pub action: String,
    pub actor_name: Option<String>,
    pub comment: Option<String>,
    pub ip: String,
    pub sha256: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

async fn fetch(state: &AppState, id: Uuid) -> AppResult<Request> {
    sqlx::query_as(request_select!("WHERE r.id = $1")).bind(id).fetch_optional(&state.pool).await?.ok_or(AppError::NotFound)
}

pub async fn get(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    require_roles(&me, OFFICE)?;
    let r = fetch(&state, id).await?;
    let events: Vec<Event> = sqlx::query_as(
        "SELECT e.action, u.full_name AS actor_name, e.comment, e.ip, e.sha256, e.created_at
         FROM signature_events e LEFT JOIN users u ON u.id = e.actor_id
         WHERE e.request_id = $1 ORDER BY e.created_at, e.id",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({ "request": r, "events": events })))
}

async fn event(state: &AppState, id: Uuid, actor: Uuid, action: &str, comment: Option<&str>, client: &Client, sha: Option<&str>) -> AppResult<()> {
    sqlx::query("INSERT INTO signature_events (request_id, actor_id, action, comment, ip, sha256) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(id)
        .bind(actor)
        .bind(action)
        .bind(comment)
        .bind(client.ip.to_string())
        .bind(sha)
        .execute(&state.pool)
        .await?;
    Ok(())
}

// ---------------------------------------------------------------------------------------
// Submitting a document, or a new version of it.

#[derive(Default)]
struct Form {
    title: Option<String>,
    note: Option<String>,
    category: Option<String>,
    visibility: Option<String>,
    client_id: Option<Uuid>,
    project_id: Option<Uuid>,
    signer_id: Option<Uuid>,
    due_date: Option<Date>,
    urgent: bool,
}

struct Received {
    file_name: String,
    size: i64,
    sha256: String,
    pages: i32,
}

/// Reads the multipart form, writes the PDF to `tmp` and checks it.
async fn receive(state: &AppState, tmp: &std::path::Path, form: &mut Multipart) -> AppResult<(Form, Received)> {
    let max = state.config.document_max_bytes;
    let too_big = || AppError::BadRequest(format!("Fichier trop lourd : {} Mo au plus.", max / (1024 * 1024)));
    let mut f = Form::default();
    let mut file: Option<(String, usize, String)> = None;
    while let Some(mut field) = form.next_field().await.map_err(|_| bad("Envoi interrompu ou trop lourd."))? {
        let name = field.name().unwrap_or("").to_owned();
        if name == "file" {
            if file.is_some() {
                return Err(bad("Un seul fichier par envoi."));
            }
            let file_name = safe_name(field.file_name().unwrap_or(""));
            let mut out = tokio::fs::File::create(tmp).await.map_err(|e| AppError::Internal(e.into()))?;
            let mut hasher = Sha256::new();
            let mut size = 0usize;
            while let Some(chunk) = field.chunk().await.map_err(|_| too_big())? {
                size += chunk.len();
                if size > max {
                    return Err(too_big());
                }
                hasher.update(&chunk);
                out.write_all(&chunk).await.map_err(|e| AppError::Internal(e.into()))?;
            }
            out.flush().await.map_err(|e| AppError::Internal(e.into()))?;
            file = Some((file_name, size, hex::encode(hasher.finalize())));
            continue;
        }
        let value = field.text().await.map_err(|_| bad("Formulaire invalide."))?;
        if value.len() > 8000 {
            return Err(bad("Formulaire invalide."));
        }
        let text = Some(value.trim().to_owned()).filter(|v| !v.is_empty());
        let uuid = |v: &str| v.parse::<Uuid>().map_err(|_| bad("Identifiant invalide."));
        match name.as_str() {
            "title" => f.title = text,
            "note" => f.note = text,
            "category" => f.category = text,
            "visibility" => f.visibility = text,
            "client_id" => f.client_id = text.as_deref().map(uuid).transpose()?,
            "project_id" => f.project_id = text.as_deref().map(uuid).transpose()?,
            "signer_id" => f.signer_id = text.as_deref().map(uuid).transpose()?,
            "urgent" => f.urgent = matches!(text.as_deref(), Some("true" | "1" | "on")),
            "due_date" => {
                f.due_date = text
                    .map(|v| Date::parse(&v, time::macros::format_description!("[year]-[month]-[day]")).map_err(|_| bad("Date invalide.")))
                    .transpose()?
            }
            _ => {}
        }
    }
    let Some((file_name, size, sha256)) = file else { return Err(bad("Choisissez le PDF à faire signer.")) };
    if size == 0 {
        return Err(bad("Le fichier est vide."));
    }
    let is_pdf_name = file_name.to_ascii_lowercase().ends_with(".pdf");
    let bytes = tokio::fs::read(tmp).await.map_err(|e| AppError::Internal(e.into()))?;
    if !is_pdf_name || !bytes.starts_with(b"%PDF-") {
        return Err(bad("Seuls les fichiers PDF peuvent passer au parapheur. Enregistrez le document en PDF."));
    }
    let checked = tokio::task::spawn_blocking(move || pdfsign::check(&bytes)).await.map_err(|e| AppError::Internal(e.into()))?;
    let pages = checked.map_err(bad)?.pages;
    Ok((f, Received { file_name, size: size as i64, sha256, pages: pages as i32 }))
}

/// Wraps `receive`: the temporary file is removed on any error.
async fn receive_to_tmp(state: &AppState, form: &mut Multipart) -> AppResult<(std::path::PathBuf, Form, Received)> {
    tokio::fs::create_dir_all(dir(state)).await.map_err(|e| AppError::Internal(e.into()))?;
    let tmp = dir(state).join(format!(".{}.part", Uuid::new_v4()));
    match receive(state, &tmp, form).await {
        Ok((f, r)) => Ok((tmp, f, r)),
        Err(e) => {
            let _ = tokio::fs::remove_file(&tmp).await;
            Err(e)
        }
    }
}

async fn next_reference(state: &AppState) -> AppResult<String> {
    let year = OffsetDateTime::now_utc().year();
    let n: i32 = sqlx::query_scalar(
        "INSERT INTO reference_counters (kind, year, n) VALUES ('parapheur', $1, 1)
         ON CONFLICT (kind, year) DO UPDATE SET n = reference_counters.n + 1 RETURNING n",
    )
    .bind(year)
    .fetch_one(&state.pool)
    .await?;
    Ok(format!("P-{year}-{n:04}"))
}

fn link(state: &AppState, id: Uuid) -> String {
    format!("{}/parapheur?demande={id}", state.config.app_origin.trim_end_matches('/'))
}

async fn tell_signer(state: &AppState, r: &Request, from: &str, new_version: bool) -> AppResult<()> {
    let Some(signer) = users::find_by_id(&state.pool, r.signer_id).await? else { return Ok(()) };
    let what = if new_version { "Une nouvelle version d'un document vous est soumise" } else { "Un document attend votre signature" };
    let due = r.due_date.map(|d| format!("\nÀ signer avant le {} {} {}.", d.day(), MONTHS[d.month() as usize - 1], d.year())).unwrap_or_default();
    state.mailer.send(Email {
        to: signer.email,
        subject: format!("{}{} : {}", if r.urgent { "[Urgent] " } else { "" }, if new_version { "Nouvelle version à signer" } else { "À signer" }, r.title),
        body: format!(
            "Bonjour {},\n\n{what} dans le parapheur, préparé par {from}.\n\n« {} » ({}, {} page{}).{due}\n\nOuvrir le parapheur : {}\n\n— CIACEMS · ERP interne\nCe message est automatique, merci de ne pas y répondre.",
            signer.full_name,
            r.title,
            r.reference,
            r.pages,
            if r.pages > 1 { "s" } else { "" },
            link(state, r.id)
        ),
    });
    Ok(())
}

pub async fn create(State(state): State<AppState>, me: CurrentUser, client: Client, mut form: Multipart) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, OFFICE)?;
    let (tmp, f, file) = receive_to_tmp(&state, &mut form).await?;
    let result = create_from(&state, &me, &client, &tmp, f, file).await;
    let _ = tokio::fs::remove_file(&tmp).await;
    Ok((StatusCode::CREATED, Json(json!({ "request": result? }))))
}

/// A PDF made by the ERP itself (document templates), submitted like an upload.
pub(crate) struct Generated {
    pub bytes: Vec<u8>,
    pub file_name: String,
    pub title: String,
    pub note: Option<String>,
    pub category: &'static str,
    pub urgent: bool,
    /// The DG (the first active member of the direction) when not given.
    pub signer_id: Option<Uuid>,
}

pub(crate) async fn submit_generated(state: &AppState, me: &CurrentUser, client: &Client, g: Generated) -> AppResult<Request> {
    let signer_id = match g.signer_id {
        Some(s) => s,
        None => sqlx::query_scalar("SELECT id FROM users WHERE is_active AND role = 'direction' ORDER BY created_at LIMIT 1")
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| bad("Aucun membre actif de la direction pour signer."))?,
    };
    let sha256 = hex::encode(Sha256::digest(&g.bytes));
    let size = g.bytes.len() as i64;
    tokio::fs::create_dir_all(dir(state)).await.map_err(|e| AppError::Internal(e.into()))?;
    let tmp = dir(state).join(format!(".{}.part", Uuid::new_v4()));
    tokio::fs::write(&tmp, &g.bytes).await.map_err(|e| AppError::Internal(e.into()))?;
    let bytes = g.bytes;
    let pages = match tokio::task::spawn_blocking(move || pdfsign::check(&bytes)).await.map_err(|e| AppError::Internal(e.into()))? {
        Ok(c) => c.pages as i32,
        Err(e) => {
            let _ = tokio::fs::remove_file(&tmp).await;
            return Err(bad(e));
        }
    };
    let f = Form { title: Some(g.title), note: g.note, category: Some(g.category.into()), signer_id: Some(signer_id), urgent: g.urgent, ..Default::default() };
    let result = create_from(state, me, client, &tmp, f, Received { file_name: g.file_name, size, sha256, pages }).await;
    let _ = tokio::fs::remove_file(&tmp).await;
    result
}

async fn create_from(state: &AppState, me: &CurrentUser, client: &Client, tmp: &std::path::Path, f: Form, file: Received) -> AppResult<Request> {
    let fallback = file.file_name.rsplit_once('.').map(|(b, _)| b).unwrap_or(&file.file_name).to_owned();
    let title = match opt_text(f.title, 200, "Le titre")? {
        Some(t) => t,
        None => req_text(fallback, 200, "Le titre")?,
    };
    let note = opt_text(f.note, 2000, "La note")?;
    let category = one_of(f.category.as_deref().unwrap_or("autre"), CATEGORIES, "Catégorie")?;
    let visibility = one_of(f.visibility.as_deref().unwrap_or("direction"), VISIBILITIES, "Visibilité")?;
    let signer_id = f.signer_id.ok_or_else(|| bad("Choisissez le signataire."))?;
    let signer: Option<(String,)> =
        sqlx::query_as("SELECT role FROM users WHERE id = $1 AND is_active AND role IN ('direction', 'admin')").bind(signer_id).fetch_optional(&state.pool).await?;
    signer.ok_or_else(|| bad("Le signataire doit être un membre actif de la direction."))?;
    if let Some(c) = f.client_id {
        let found: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM clients WHERE id = $1").bind(c).fetch_optional(&state.pool).await?;
        found.ok_or_else(|| bad("Client introuvable."))?;
    }
    if let Some(p) = f.project_id {
        let found: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM projects WHERE id = $1").bind(p).fetch_optional(&state.pool).await?;
        found.ok_or_else(|| bad("Projet introuvable."))?;
    }
    let id = Uuid::new_v4();
    tokio::fs::rename(tmp, original_path(state, id, 1)).await.map_err(|e| AppError::Internal(e.into()))?;
    let reference = next_reference(state).await?;
    let inserted = sqlx::query(
        "INSERT INTO signature_requests (id, reference, title, note, category, visibility, client_id, project_id, signer_id,
                                         requested_by, due_date, urgent, file_name, size_bytes, sha256, pages)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)",
    )
    .bind(id)
    .bind(&reference)
    .bind(&title)
    .bind(&note)
    .bind(&category)
    .bind(&visibility)
    .bind(f.client_id)
    .bind(f.project_id)
    .bind(signer_id)
    .bind(me.id)
    .bind(f.due_date)
    .bind(f.urgent)
    .bind(&file.file_name)
    .bind(file.size)
    .bind(&file.sha256)
    .bind(file.pages)
    .execute(&state.pool)
    .await;
    if let Err(e) = inserted {
        let _ = tokio::fs::remove_file(original_path(state, id, 1)).await;
        return Err(e.into());
    }
    event(state, id, me.id, "soumis", note.as_deref(), client, Some(&file.sha256)).await?;
    let r = fetch(state, id).await?;
    trace_request(state, me, client, "signature_requested", &r).await;
    tell_signer(state, &r, &me.full_name, false).await?;
    Ok(r)
}

/// A new version, after a refusal or while still waiting.
pub async fn new_version(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    mut form: Multipart,
) -> AppResult<Json<Value>> {
    require_roles(&me, OFFICE)?;
    let r = fetch(&state, id).await?;
    if r.requested_by != Some(me.id) && me.role() != Some(Role::Admin) {
        return Err(AppError::Forbidden);
    }
    if !matches!(r.status.as_str(), "en_attente" | "refuse") {
        return Err(AppError::Conflict("Ce document est déjà signé ou la demande est annulée.".into()));
    }
    if linked_to_expense(&state, id).await? {
        return Err(from_expenses());
    }
    let (tmp, f, file) = receive_to_tmp(&state, &mut form).await?;
    let r = replace_version(&state, &me, &client, &r, &tmp, file, f.note).await?;
    Ok(Json(json!({ "request": r })))
}

/// Requests made from an expense order change only through the order (Dépenses module).
pub(crate) async fn linked_to_expense(state: &AppState, request_id: Uuid) -> AppResult<bool> {
    Ok(sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM expense_orders WHERE signature_request_id = $1)")
        .bind(request_id)
        .fetch_one(&state.pool)
        .await?)
}

fn from_expenses() -> AppError {
    AppError::Conflict("Ce document vient des Dépenses : annulez-le ou renvoyez-le depuis l'ordre de dépense.".into())
}

/// A new version of the PDF to sign, waiting again for the signer.
async fn replace_version(
    state: &AppState,
    me: &CurrentUser,
    client: &Client,
    r: &Request,
    tmp: &std::path::Path,
    file: Received,
    note: Option<String>,
) -> AppResult<Request> {
    let id = r.id;
    let version = r.version + 1;
    let moved = tokio::fs::rename(tmp, original_path(state, id, version)).await;
    if let Err(e) = moved {
        let _ = tokio::fs::remove_file(tmp).await;
        return Err(AppError::Internal(e.into()));
    }
    let note = opt_text(note, 2000, "La note")?;
    let changed = sqlx::query(
        "UPDATE signature_requests
         SET version = $2, file_name = $3, size_bytes = $4, sha256 = $5, pages = $6, status = 'en_attente',
             note = coalesce($7, note), decided_at = NULL, decision_comment = NULL, updated_at = now()
         WHERE id = $1 AND version = $8 AND status IN ('en_attente', 'refuse')",
    )
    .bind(id)
    .bind(version)
    .bind(&file.file_name)
    .bind(file.size)
    .bind(&file.sha256)
    .bind(file.pages)
    .bind(&note)
    .bind(r.version)
    .execute(&state.pool)
    .await?;
    if changed.rows_affected() == 0 {
        let _ = tokio::fs::remove_file(original_path(state, id, version)).await;
        return Err(AppError::Conflict("La demande vient de changer : rechargez la page.".into()));
    }
    event(state, id, me.id, "nouvelle_version", note.as_deref(), client, Some(&file.sha256)).await?;
    let r = fetch(state, id).await?;
    trace_request(state, me, client, "signature_new_version", &r).await;
    tell_signer(state, &r, &me.full_name, true).await?;
    Ok(r)
}

/// A new version made by the ERP itself (an expense order corrected after a refusal).
/// A corrected version of a generated document: its title and urgency follow the source.
pub(crate) struct Regenerated {
    pub request_id: Uuid,
    pub bytes: Vec<u8>,
    pub file_name: String,
    pub title: String,
    pub urgent: bool,
    pub note: Option<String>,
}

pub(crate) async fn resubmit_generated(state: &AppState, me: &CurrentUser, client: &Client, g: Regenerated) -> AppResult<Request> {
    let Regenerated { request_id, bytes, file_name, title, urgent, note } = g;
    let r = fetch(state, request_id).await?;
    if !matches!(r.status.as_str(), "en_attente" | "refuse") {
        return Err(AppError::Conflict("Ce document est déjà signé ou la demande est annulée.".into()));
    }
    let sha256 = hex::encode(Sha256::digest(&bytes));
    let size = bytes.len() as i64;
    tokio::fs::create_dir_all(dir(state)).await.map_err(|e| AppError::Internal(e.into()))?;
    let tmp = dir(state).join(format!(".{}.part", Uuid::new_v4()));
    tokio::fs::write(&tmp, &bytes).await.map_err(|e| AppError::Internal(e.into()))?;
    let pages = match tokio::task::spawn_blocking(move || pdfsign::check(&bytes)).await.map_err(|e| AppError::Internal(e.into()))? {
        Ok(c) => c.pages as i32,
        Err(e) => {
            let _ = tokio::fs::remove_file(&tmp).await;
            return Err(bad(e));
        }
    };
    let updated = sqlx::query("UPDATE signature_requests SET title = $2, urgent = $3 WHERE id = $1")
        .bind(request_id)
        .bind(&title)
        .bind(urgent)
        .execute(&state.pool)
        .await;
    if let Err(e) = updated {
        let _ = tokio::fs::remove_file(&tmp).await;
        return Err(e.into());
    }
    let r = fetch(state, request_id).await?;
    replace_version(state, me, client, &r, &tmp, Received { file_name, size, sha256, pages }, note).await
}

/// Takes a request out of the parapheur (expense order cancelled).
pub(crate) async fn withdraw(state: &AppState, me: &CurrentUser, client: &Client, request_id: Uuid) -> AppResult<()> {
    let changed = sqlx::query(
        "UPDATE signature_requests SET status = 'annule', updated_at = now() WHERE id = $1 AND status IN ('en_attente', 'refuse')",
    )
    .bind(request_id)
    .execute(&state.pool)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(AppError::Conflict("Un document signé ne peut plus être retiré du parapheur.".into()));
    }
    event(state, request_id, me.id, "annule", None, client, None).await?;
    let r = fetch(state, request_id).await?;
    trace_request(state, me, client, "signature_cancelled", &r).await;
    Ok(())
}

pub async fn cancel(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    require_roles(&me, OFFICE)?;
    let r = fetch(&state, id).await?;
    if r.requested_by != Some(me.id) && me.role() != Some(Role::Admin) {
        return Err(AppError::Forbidden);
    }
    if linked_to_expense(&state, id).await? {
        return Err(from_expenses());
    }
    let changed = sqlx::query(
        "UPDATE signature_requests SET status = 'annule', updated_at = now() WHERE id = $1 AND status IN ('en_attente', 'refuse')",
    )
    .bind(id)
    .execute(&state.pool)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(AppError::Conflict("Un document signé ne peut plus être retiré du parapheur.".into()));
    }
    event(&state, id, me.id, "annule", None, &client, None).await?;
    trace_request(&state, &me, &client, "signature_cancelled", &r).await;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------------------
// Decisions.

#[derive(Deserialize)]
pub struct RefuseBody {
    pub comment: String,
}

pub async fn refuse(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(body): Json<RefuseBody>,
) -> AppResult<Json<Value>> {
    require_roles(&me, OFFICE)?;
    let comment = req_text(body.comment, 2000, "Le motif du refus")?;
    let r = fetch(&state, id).await?;
    if r.signer_id != me.id {
        return Err(AppError::Forbidden);
    }
    let changed = sqlx::query(
        "UPDATE signature_requests SET status = 'refuse', decided_at = now(), decision_comment = $2, updated_at = now()
         WHERE id = $1 AND status = 'en_attente'",
    )
    .bind(id)
    .bind(&comment)
    .execute(&state.pool)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(AppError::Conflict("Cette demande n'attend plus de décision.".into()));
    }
    event(&state, id, me.id, "refuse", Some(&comment), &client, Some(&r.sha256)).await?;
    let r = fetch(&state, id).await?;
    trace_request(&state, &me, &client, "signature_refused", &r).await;
    tell_requester(&state, &r, &me.full_name, false).await?;
    Ok(Json(json!({ "request": r })))
}

async fn tell_requester(state: &AppState, r: &Request, signer: &str, signed: bool) -> AppResult<()> {
    let Some(requester) = r.requested_by else { return Ok(()) };
    if requester == r.signer_id {
        return Ok(());
    }
    let Some(u) = users::find_by_id(&state.pool, requester).await? else { return Ok(()) };
    let (subject, what) = if signed {
        (format!("Signé : {}", r.title), format!("{signer} a signé « {} » ({}). La copie signée est classée dans Documents.", r.title, r.reference))
    } else {
        (
            format!("Refusé : {}", r.title),
            format!(
                "{signer} a refusé de signer « {} » ({}).\n\nMotif : {}\n\nVous pouvez envoyer une nouvelle version depuis le parapheur.",
                r.title,
                r.reference,
                r.decision_comment.as_deref().unwrap_or("")
            ),
        )
    };
    state.mailer.send(Email {
        to: u.email,
        subject,
        body: format!(
            "Bonjour {},\n\n{what}\n\nOuvrir : {}\n\n— CIACEMS · ERP interne\nCe message est automatique, merci de ne pas y répondre.",
            u.full_name,
            link(state, r.id)
        ),
    });
    Ok(())
}

#[derive(Deserialize)]
pub struct SignBody {
    pub ids: Vec<Uuid>,
    pub password: String,
    pub comment: Option<String>,
}

/// Signs one or several requests, after checking the account password once.
pub async fn sign(State(state): State<AppState>, me: CurrentUser, client: Client, Json(body): Json<SignBody>) -> AppResult<Json<Value>> {
    require_roles(&me, &[Role::Admin, Role::Direction])?;
    if body.ids.is_empty() {
        return Err(bad("Choisissez au moins un document."));
    }
    if body.ids.len() > MAX_BATCH {
        return Err(AppError::BadRequest(format!("{MAX_BATCH} documents au plus à la fois.")));
    }
    let comment = opt_text(body.comment, 500, "Le commentaire")?;
    state.limiter.hit("signature_password", &me.id.to_string(), 5, Duration::from_secs(15 * 60)).await?;
    let account = users::find_by_id(&state.pool, me.id).await?.ok_or(AppError::Unauthorized)?;
    if !state.passwords.verify(body.password, account.password_hash).await? {
        audit(&state.pool, Some(me.id), Some(&me.email), "signature_password_failed", &client, None).await?;
        return Err(bad("Le mot de passe de votre compte est incorrect."));
    }
    state.limiter.clear("signature_password", &me.id.to_string()).await?;
    let job: Option<String> = sqlx::query_scalar("SELECT job_title FROM users WHERE id = $1").bind(me.id).fetch_one(&state.pool).await?;
    let function = job.filter(|j| !j.trim().is_empty()).unwrap_or_else(|| {
        if me.role() == Some(Role::Direction) { "Direction générale".into() } else { "Direction technique".into() }
    });
    let mut ids = body.ids;
    ids.sort();
    ids.dedup();
    let mut signed = Vec::new();
    for id in ids {
        let r = fetch(&state, id).await?;
        if r.signer_id != me.id {
            return Err(AppError::Forbidden);
        }
        if r.status != "en_attente" {
            return Err(AppError::Conflict(format!("« {} » n'attend plus de signature.", r.title)));
        }
        signed.push(sign_one(&state, &me, &client, r, &function, comment.as_deref()).await?);
    }
    Ok(Json(json!({ "signed": signed })))
}

async fn sign_one(state: &AppState, me: &CurrentUser, client: &Client, r: Request, function: &str, comment: Option<&str>) -> AppResult<Value> {
    let original = tokio::fs::read(original_path(state, r.id, r.version)).await.map_err(|e| AppError::Internal(e.into()))?;
    // The file on disk must still be the one that was submitted.
    if hex::encode(Sha256::digest(&original)) != r.sha256 {
        return Err(AppError::Internal(anyhow::anyhow!("signature request {}: file does not match its fingerprint", r.id)));
    }
    let now = OffsetDateTime::now_utc();
    let info = OwnedInfo {
        reference: r.reference.clone(),
        title: r.title.clone(),
        file_name: r.file_name.clone(),
        version: r.version,
        pages: r.pages as u32,
        original_size: original.len() as u64,
        original_sha256: r.sha256.clone(),
        requester: r.requester_name.clone().unwrap_or_else(|| "—".into()),
        submitted_at: french_datetime(r.updated_at),
        signer: me.full_name.clone(),
        signer_function: function.to_owned(),
        signer_email: me.email.clone(),
        signed_at: french_datetime(now),
        ip: client.ip.to_string(),
        comment: comment.map(str::to_owned),
    };
    let out = tokio::task::spawn_blocking(move || {
        pdfsign::sign(
            &original,
            &pdfsign::SignInfo {
                reference: &info.reference,
                title: &info.title,
                file_name: &info.file_name,
                version: info.version,
                pages: info.pages,
                original_size: info.original_size,
                original_sha256: &info.original_sha256,
                requester: &info.requester,
                submitted_at: &info.submitted_at,
                signer: &info.signer,
                signer_function: &info.signer_function,
                signer_email: &info.signer_email,
                signed_at: &info.signed_at,
                ip: &info.ip,
                comment: info.comment.as_deref(),
            },
        )
    })
    .await
    .map_err(|e| AppError::Internal(e.into()))?
    .map_err(|e| AppError::BadRequest(format!("Le PDF « {} » n'a pas pu être signé ({e}). Demandez une nouvelle version.", r.title)))?;
    let signed_sha = hex::encode(Sha256::digest(&out));
    let size = out.len() as i64;
    tokio::fs::write(signed_path(state, r.id), &out).await.map_err(|e| AppError::Internal(e.into()))?;

    // A copy filed in Documents, like any other document.
    let doc_id = Uuid::new_v4();
    tokio::fs::create_dir_all(&state.config.documents_dir).await.map_err(|e| AppError::Internal(e.into()))?;
    tokio::fs::write(state.config.documents_dir.join(doc_id.to_string()), &out).await.map_err(|e| AppError::Internal(e.into()))?;
    let stem = r.file_name.rsplit_once('.').map(|(b, _)| b).unwrap_or(&r.file_name);
    let file_name = safe_name(&format!("{stem} (signé).pdf"));
    let description = format!("Signé dans le parapheur par {} le {}.", me.full_name, french_datetime(now));
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO documents (id, title, category, reference, description, doc_date, visibility, client_id, project_id,
                                file_name, mime, size_bytes, sha256, uploaded_by)
         VALUES ($1, $2, $3, $4, $5, (now() AT TIME ZONE 'Africa/Abidjan')::date, $6, $7, $8, $9, 'application/pdf', $10, $11, $12)",
    )
    .bind(doc_id)
    .bind(&r.title)
    .bind(&r.category)
    .bind(&r.reference)
    .bind(&description)
    .bind(&r.visibility)
    .bind(r.client_id)
    .bind(r.project_id)
    .bind(&file_name)
    .bind(size)
    .bind(&signed_sha)
    .bind(me.id)
    .execute(&mut *tx)
    .await?;
    let changed = sqlx::query(
        "UPDATE signature_requests
         SET status = 'signe', decided_at = $2, decision_comment = $3, signed_sha256 = $4, signed_size = $5, document_id = $6,
             updated_at = now()
         WHERE id = $1 AND status = 'en_attente' AND version = $7",
    )
    .bind(r.id)
    .bind(now)
    .bind(comment)
    .bind(&signed_sha)
    .bind(size)
    .bind(doc_id)
    .bind(r.version)
    .execute(&mut *tx)
    .await?;
    if changed.rows_affected() == 0 {
        drop(tx);
        let _ = tokio::fs::remove_file(state.config.documents_dir.join(doc_id.to_string())).await;
        return Err(AppError::Conflict(format!("« {} » vient de changer : rechargez la page.", r.title)));
    }
    tx.commit().await?;
    event(state, r.id, me.id, "signe", comment, client, Some(&signed_sha)).await?;
    audit(&state.pool, Some(me.id), Some(&me.email), "document_signed", client, Some(&r.reference)).await?;
    let r = fetch(state, r.id).await?;
    tell_requester(state, &r, &me.full_name, true).await?;
    Ok(json!(r))
}

struct OwnedInfo {
    reference: String,
    title: String,
    file_name: String,
    version: i32,
    pages: u32,
    original_size: u64,
    original_sha256: String,
    requester: String,
    submitted_at: String,
    signer: String,
    signer_function: String,
    signer_email: String,
    signed_at: String,
    ip: String,
    comment: Option<String>,
}

// ---------------------------------------------------------------------------------------
// Files.

#[derive(Deserialize)]
pub struct FileQuery {
    #[serde(default)]
    pub download: bool,
}

async fn serve(path: std::path::PathBuf, name: &str, size: i64, download: bool) -> AppResult<Response> {
    let f = tokio::fs::File::open(path).await.map_err(|e| AppError::Internal(e.into()))?;
    let mut res = Body::from_stream(tokio_util_stream(f)).into_response();
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(if download { "application/octet-stream" } else { "application/pdf" }));
    h.insert(header::CONTENT_LENGTH, HeaderValue::from(size as u64));
    h.insert(header::CONTENT_DISPOSITION, HeaderValue::from_str(&content_disposition(name, !download)).map_err(|e| AppError::Internal(e.into()))?);
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    Ok(res)
}

/// The PDF submitted for signature (current version).
pub async fn file(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>, Query(q): Query<FileQuery>) -> AppResult<Response> {
    require_roles(&me, OFFICE)?;
    let r = fetch(&state, id).await?;
    serve(original_path(&state, id, r.version), &r.file_name, r.size_bytes, q.download).await
}

/// The signed copy.
pub async fn signed_file(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>, Query(q): Query<FileQuery>) -> AppResult<Response> {
    require_roles(&me, OFFICE)?;
    let r = fetch(&state, id).await?;
    let size = r.signed_size.filter(|_| r.status == "signe").ok_or(AppError::NotFound)?;
    let stem = r.file_name.rsplit_once('.').map(|(b, _)| b).unwrap_or(&r.file_name);
    serve(signed_path(&state, id), &safe_name(&format!("{stem} (signé).pdf")), size, q.download).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_in_french() {
        let t = time::macros::datetime!(2026-12-10 10:42:07 UTC);
        assert_eq!(french_datetime(t), "10 décembre 2026 à 10:42");
    }
}
