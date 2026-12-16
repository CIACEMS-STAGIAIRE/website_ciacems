//! Documents: mail, contracts, quotes, invoices… stored on disk, described in the database.
//!
//! The file type is decided by the server from the extension *and* the first bytes:
//! what the browser claims is ignored. Files are stored under a random name, outside
//! any web root, and only served through `/documents/{id}/file` after a permission check.

use std::path::PathBuf;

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

use super::{one_of, opt_text, req_text};
use crate::{
    auth::CurrentUser,
    journal,
    security::client::Client,
    error::{AppError, AppResult},
    state::AppState,
    users::Role,
};

pub const CATEGORIES: &[&str] =
    &["courrier_entrant", "courrier_sortant", "contrat", "devis", "facture", "administratif", "rh", "technique", "autre"];
/// Choices offered by the signature book (unchanged: team or direction).
pub(crate) const VISIBILITIES: &[&str] = &["equipe", "direction"];
/// Choices for a document: the author alone, chosen people, direction and assistant, whole team.
const DOC_VISIBILITIES: &[&str] = &["prive", "personnes", "direction", "equipe"];
/// The visibility as the journal names it.
fn visibility_label(v: &str) -> &'static str {
    match v {
        "prive" => "Privé",
        "personnes" => "Personnes choisies",
        "direction" => "Direction",
        _ => "Équipe",
    }
}

/// Most people a document can be shared with.
const MAX_SHARES: usize = 50;

fn is_office(me: &CurrentUser) -> bool {
    matches!(me.role(), Some(Role::Admin | Role::Direction | Role::Assistante))
}

/// Accepted types: extension → (MIME type, check of the first bytes).
pub(crate) fn detect(file_name: &str, head: &[u8]) -> Option<&'static str> {
    let ext = file_name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase())?;
    let zip = head.starts_with(b"PK\x03\x04");
    let ole = head.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]);
    // Plain text: no NUL byte in the first kilobytes (binary files nearly always have some).
    let text = !head.is_empty() && !head.contains(&0);
    let (mime, ok) = match ext.as_str() {
        "pdf" => ("application/pdf", head.starts_with(b"%PDF-")),
        "png" => ("image/png", head.starts_with(b"\x89PNG\r\n\x1a\n")),
        "jpg" | "jpeg" => ("image/jpeg", head.starts_with(&[0xFF, 0xD8, 0xFF])),
        "webp" => ("image/webp", head.len() >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WEBP"),
        "docx" => ("application/vnd.openxmlformats-officedocument.wordprocessingml.document", zip),
        "xlsx" => ("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", zip),
        "pptx" => ("application/vnd.openxmlformats-officedocument.presentationml.presentation", zip),
        "odt" => ("application/vnd.oasis.opendocument.text", zip),
        "ods" => ("application/vnd.oasis.opendocument.spreadsheet", zip),
        "zip" => ("application/zip", zip),
        "doc" => ("application/msword", ole),
        "xls" => ("application/vnd.ms-excel", ole),
        "txt" => ("text/plain; charset=utf-8", text),
        "csv" => ("text/csv; charset=utf-8", text),
        _ => return None,
    };
    ok.then_some(mime)
}

/// Types the browser may display in a tab; everything else is downloaded.
fn viewable(mime: &str) -> bool {
    matches!(mime, "application/pdf" | "image/png" | "image/jpeg" | "image/webp")
}

fn path_of(state: &AppState, id: Uuid) -> PathBuf {
    state.config.documents_dir.join(id.to_string())
}

#[derive(Serialize, FromRow)]
pub struct Document {
    pub id: Uuid,
    pub title: String,
    pub category: String,
    pub reference: Option<String>,
    pub description: Option<String>,
    pub doc_date: Option<Date>,
    pub visibility: String,
    pub client_id: Option<Uuid>,
    pub client_name: Option<String>,
    pub project_id: Option<Uuid>,
    pub project_name: Option<String>,
    pub file_name: String,
    pub mime: String,
    pub size_bytes: i64,
    pub is_archived: bool,
    pub uploaded_by_name: Option<String>,
    #[serde(skip)]
    pub uploaded_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[sqlx(skip)]
    pub is_mine: bool,
    #[sqlx(skip)]
    pub can_edit: bool,
    #[sqlx(skip)]
    pub shared_with: Vec<Share>,
}

#[derive(Serialize, FromRow, Clone)]
pub struct Share {
    pub id: Uuid,
    pub full_name: String,
}

/// Fills in what depends on the caller (`is_mine`, `can_edit`) and the chosen people.
async fn finish(state: &AppState, me: &CurrentUser, docs: &mut [Document]) -> AppResult<()> {
    let office = is_office(me);
    let ids: Vec<Uuid> = docs.iter().filter(|d| d.visibility == "personnes").map(|d| d.id).collect();
    let shares: Vec<(Uuid, Uuid, String)> = if ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT s.document_id, u.id, u.full_name FROM document_shares s JOIN users u ON u.id = s.user_id
             WHERE s.document_id = ANY($1) AND u.is_active ORDER BY lower(u.full_name)",
        )
        .bind(&ids)
        .fetch_all(&state.pool)
        .await?
    };
    for d in docs.iter_mut() {
        d.is_mine = d.uploaded_by == Some(me.id);
        d.can_edit = d.is_mine || (office && matches!(d.visibility.as_str(), "equipe" | "direction"));
        d.shared_with =
            shares.iter().filter(|(doc, _, _)| *doc == d.id).map(|(_, id, name)| Share { id: *id, full_name: name.clone() }).collect();
    }
    Ok(())
}

macro_rules! document_select {
    ($($tail:expr),+) => {
        concat!(
            "SELECT d.id, d.title, d.category, d.reference, d.description, d.doc_date, d.visibility,
                    d.client_id, c.name AS client_name, d.project_id, p.name AS project_name,
                    d.file_name, d.mime, d.size_bytes, d.is_archived, u.full_name AS uploaded_by_name,
                    d.uploaded_by, d.created_at
             FROM documents d
             LEFT JOIN clients c ON c.id = d.client_id
             LEFT JOIN projects p ON p.id = d.project_id
             LEFT JOIN users u ON u.id = d.uploaded_by ",
            $($tail),+
        )
    };
}

/// The one rule for who sees document `d`: `$me` is the caller's id, `$office` whether they are
/// admin, DG or assistant. Private and shared documents stay hidden from the administrator too.
macro_rules! visible_to {
    ($me:literal, $office:literal) => {
        concat!(
            "(d.visibility = 'equipe' OR (d.visibility = 'direction' AND ", $office, ") OR d.uploaded_by = ", $me,
            " OR (d.visibility = 'personnes' AND EXISTS (SELECT 1 FROM document_shares s WHERE s.document_id = d.id AND s.user_id = ",
            $me, ")))"
        )
    };
}

#[derive(Deserialize)]
pub struct ListQuery {
    pub q: Option<String>,
    pub category: Option<String>,
    pub client_id: Option<Uuid>,
    pub project_id: Option<Uuid>,
    #[serde(default)]
    pub archived: bool,
    /// Only the caller's own uploads.
    #[serde(default)]
    pub mine: bool,
}

/// Documents the caller may see, newest first, with optional search and filters.
pub async fn list(State(state): State<AppState>, me: CurrentUser, Query(q): Query<ListQuery>) -> AppResult<Json<Value>> {
    let search = q.q.map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).map(|s| {
        // LIKE wildcards typed by the user are taken literally.
        format!("%{}%", s.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"))
    });
    let mut rows: Vec<Document> = sqlx::query_as(document_select!(
        "WHERE d.is_archived = $1 AND ",
        visible_to!("$7", "$2"),
        " AND (NOT $8 OR d.uploaded_by = $7)
           AND ($3::text IS NULL OR lower(d.title || ' ' || coalesce(d.reference, '') || ' ' || coalesce(d.description, '')
                || ' ' || d.file_name || ' ' || coalesce(c.name, '')) LIKE $3)
           AND ($4::text IS NULL OR d.category = $4)
           AND ($5::uuid IS NULL OR d.client_id = $5)
           AND ($6::uuid IS NULL OR d.project_id = $6)
         ORDER BY coalesce(d.doc_date, d.created_at::date) DESC, d.created_at DESC
         LIMIT 500"
    ))
    .bind(q.archived)
    .bind(is_office(&me))
    .bind(search)
    .bind(q.category.filter(|c| !c.is_empty()))
    .bind(q.client_id)
    .bind(q.project_id)
    .bind(me.id)
    .bind(q.mine)
    .fetch_all(&state.pool)
    .await?;
    finish(&state, &me, &mut rows).await?;
    Ok(Json(json!({ "documents": rows })))
}

/// Metadata sent with the file or on edit.
#[derive(Deserialize, Default)]
pub struct Meta {
    pub title: Option<String>,
    pub category: Option<String>,
    pub reference: Option<String>,
    pub description: Option<String>,
    pub doc_date: Option<Date>,
    pub visibility: Option<String>,
    pub client_id: Option<Uuid>,
    pub project_id: Option<Uuid>,
    pub is_archived: Option<bool>,
    /// People who see a « personnes » document (ignored for the other choices).
    #[serde(default)]
    pub shared_with: Vec<Uuid>,
}

struct CleanMeta {
    title: String,
    category: String,
    reference: Option<String>,
    description: Option<String>,
    doc_date: Option<Date>,
    visibility: String,
    client_id: Option<Uuid>,
    project_id: Option<Uuid>,
    shared_with: Vec<Uuid>,
}

/// `author` is who filed the document (never stored among the chosen people); `default_visibility`
/// applies when none is sent.
/// `doc` is the document being edited: people already chosen for it who have since been
/// deactivated are dropped quietly, so they never block an edit or an archive.
async fn clean(
    state: &AppState,
    m: Meta,
    fallback_title: &str,
    author: Option<Uuid>,
    default_visibility: &str,
    doc: Option<Uuid>,
) -> AppResult<CleanMeta> {
    let title = match opt_text(m.title, 200, "Le titre")? {
        Some(t) => t,
        None => req_text(fallback_title.to_owned(), 200, "Le titre")?,
    };
    if let Some(c) = m.client_id {
        let found: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM clients WHERE id = $1").bind(c).fetch_optional(&state.pool).await?;
        found.ok_or_else(|| AppError::BadRequest("Client introuvable.".into()))?;
    }
    if let Some(p) = m.project_id {
        let found: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM projects WHERE id = $1").bind(p).fetch_optional(&state.pool).await?;
        found.ok_or_else(|| AppError::BadRequest("Projet introuvable.".into()))?;
    }
    let visibility = one_of(m.visibility.as_deref().unwrap_or(default_visibility), DOC_VISIBILITIES, "Visibilité")?;
    let mut shared_with = Vec::new();
    if visibility == "personnes" {
        for id in m.shared_with {
            if Some(id) != author && !shared_with.contains(&id) {
                shared_with.push(id);
            }
        }
        if let Some(doc) = doc {
            let gone: Vec<Uuid> = sqlx::query_scalar(
                "SELECT s.user_id FROM document_shares s JOIN users u ON u.id = s.user_id
                 WHERE s.document_id = $1 AND NOT u.is_active",
            )
            .bind(doc)
            .fetch_all(&state.pool)
            .await?;
            shared_with.retain(|id| !gone.contains(id));
        }
        if shared_with.is_empty() {
            return Err(bad("Choisissez au moins une personne."));
        }
        if shared_with.len() > MAX_SHARES {
            return Err(bad("50 personnes au plus."));
        }
        let (active,): (i64,) = sqlx::query_as("SELECT count(*) FROM users WHERE id = ANY($1) AND is_active")
            .bind(&shared_with)
            .fetch_one(&state.pool)
            .await?;
        if active != shared_with.len() as i64 {
            return Err(bad("Personne introuvable ou désactivée."));
        }
    }
    Ok(CleanMeta {
        title,
        category: one_of(m.category.as_deref().unwrap_or("autre"), CATEGORIES, "Catégorie")?,
        reference: opt_text(m.reference, 80, "La référence")?,
        description: opt_text(m.description, 4000, "La description")?,
        doc_date: m.doc_date,
        visibility,
        client_id: m.client_id,
        project_id: m.project_id,
        shared_with,
    })
}

/// File name as shown to people: no path, no control characters, bounded length.
pub(crate) fn safe_name(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = base.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_owned();
    let cleaned: String = cleaned.chars().rev().take(150).collect::<Vec<_>>().into_iter().rev().collect();
    if cleaned.is_empty() { "document".into() } else { cleaned }
}

fn bad(msg: &str) -> AppError {
    AppError::BadRequest(msg.to_owned())
}

/// Multipart upload, open to every account: one `file` part plus the metadata fields.
pub async fn upload(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    mut form: Multipart,
) -> AppResult<(StatusCode, Json<Value>)> {
    let id = Uuid::new_v4();
    tokio::fs::create_dir_all(&state.config.documents_dir).await.map_err(|e| AppError::Internal(e.into()))?;
    let tmp = state.config.documents_dir.join(format!(".{id}.part"));
    let result = receive(&state, &me, &client, id, &tmp, &mut form).await;
    if result.is_err() {
        let _ = tokio::fs::remove_file(&tmp).await;
    }
    result
}

async fn receive(
    state: &AppState,
    me: &CurrentUser,
    client: &Client,
    id: Uuid,
    tmp: &std::path::Path,
    form: &mut Multipart,
) -> AppResult<(StatusCode, Json<Value>)> {
    let max = state.config.document_max_bytes;
    let too_big = || AppError::BadRequest(format!("Fichier trop lourd : {} Mo au plus.", max / (1024 * 1024)));
    let mut meta = Meta::default();
    let mut file: Option<(String, usize, String, Vec<u8>)> = None; // name, size, sha256, first bytes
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
            let mut head = Vec::with_capacity(4096);
            while let Some(chunk) = field.chunk().await.map_err(|_| too_big())? {
                size += chunk.len();
                if size > max {
                    return Err(too_big());
                }
                if head.len() < 4096 {
                    head.extend_from_slice(&chunk[..chunk.len().min(4096 - head.len())]);
                }
                hasher.update(&chunk);
                out.write_all(&chunk).await.map_err(|e| AppError::Internal(e.into()))?;
            }
            out.flush().await.map_err(|e| AppError::Internal(e.into()))?;
            file = Some((file_name, size, hex::encode(hasher.finalize()), head));
            continue;
        }
        let value = field.text().await.map_err(|_| bad("Formulaire invalide."))?;
        if value.len() > 8000 {
            return Err(bad("Formulaire invalide."));
        }
        let text = Some(value.clone()).filter(|v| !v.trim().is_empty());
        let uuid = |v: &str| v.trim().parse::<Uuid>().map_err(|_| bad("Identifiant invalide."));
        match name.as_str() {
            "title" => meta.title = text,
            "category" => meta.category = text,
            "reference" => meta.reference = text,
            "description" => meta.description = text,
            "visibility" => meta.visibility = text,
            "shared_with" => {
                if let Some(v) = text.as_deref() {
                    if meta.shared_with.len() > MAX_SHARES {
                        return Err(bad("50 personnes au plus."));
                    }
                    meta.shared_with.push(uuid(v)?);
                }
            }
            "doc_date" => {
                meta.doc_date = match text {
                    Some(v) => Some(
                        Date::parse(v.trim(), time::macros::format_description!("[year]-[month]-[day]")).map_err(|_| bad("Date invalide."))?,
                    ),
                    None => None,
                }
            }
            "client_id" => meta.client_id = text.as_deref().map(uuid).transpose()?,
            "project_id" => meta.project_id = text.as_deref().map(uuid).transpose()?,
            _ => {}
        }
    }
    let Some((file_name, size, sha256, head)) = file else { return Err(bad("Choisissez un fichier.")) };
    if size == 0 {
        return Err(bad("Le fichier est vide."));
    }
    let mime = detect(&file_name, &head).ok_or_else(|| {
        bad("Type de fichier refusé ou contenu qui ne correspond pas à l'extension. Acceptés : PDF, images (PNG, JPG, WebP), Word, Excel, PowerPoint, OpenDocument, ZIP, TXT, CSV.")
    })?;
    let fallback = file_name.rsplit_once('.').map(|(b, _)| b).unwrap_or(&file_name).to_owned();
    let m = clean(state, meta, &fallback, Some(me.id), if is_office(me) { "equipe" } else { "prive" }, None).await?;
    tokio::fs::rename(tmp, path_of(state, id)).await.map_err(|e| AppError::Internal(e.into()))?;
    let inserted = insert(state, me, id, &m, &file_name, mime, size, &sha256).await;
    if let Err(e) = inserted {
        let _ = tokio::fs::remove_file(path_of(state, id)).await;
        return Err(e);
    }
    journal::trace(state, me, client, "document_uploaded", format!("{} — {}", m.title, visibility_label(&m.visibility))).await;
    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

/// The document row and its chosen people, together or not at all.
#[allow(clippy::too_many_arguments)]
async fn insert(
    state: &AppState,
    me: &CurrentUser,
    id: Uuid,
    m: &CleanMeta,
    file_name: &str,
    mime: &str,
    size: usize,
    sha256: &str,
) -> AppResult<()> {
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO documents (id, title, category, reference, description, doc_date, visibility, client_id, project_id,
                                file_name, mime, size_bytes, sha256, uploaded_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
    )
    .bind(id)
    .bind(&m.title)
    .bind(&m.category)
    .bind(&m.reference)
    .bind(&m.description)
    .bind(m.doc_date)
    .bind(&m.visibility)
    .bind(m.client_id)
    .bind(m.project_id)
    .bind(file_name)
    .bind(mime)
    .bind(size as i64)
    .bind(sha256)
    .bind(me.id)
    .execute(&mut *tx)
    .await?;
    replace_shares(&mut tx, id, &m.shared_with).await?;
    tx.commit().await?;
    Ok(())
}

async fn replace_shares(tx: &mut sqlx::PgConnection, id: Uuid, people: &[Uuid]) -> AppResult<()> {
    sqlx::query("DELETE FROM document_shares WHERE document_id = $1").bind(id).execute(&mut *tx).await?;
    if !people.is_empty() {
        sqlx::query("INSERT INTO document_shares (document_id, user_id) SELECT $1, unnest($2::uuid[])")
            .bind(id)
            .bind(people)
            .execute(&mut *tx)
            .await?;
    }
    Ok(())
}

/// The document if the caller may see it; otherwise 404, so its existence is not revealed.
async fn visible(state: &AppState, me: &CurrentUser, id: Uuid) -> AppResult<Document> {
    let mut d: Document = sqlx::query_as(document_select!("WHERE d.id = $1 AND ", visible_to!("$2", "$3")))
        .bind(id)
        .bind(me.id)
        .bind(is_office(me))
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::NotFound)?;
    finish(state, me, std::slice::from_mut(&mut d)).await?;
    Ok(d)
}

#[derive(Serialize, FromRow)]
pub struct Recipient {
    pub id: Uuid,
    pub full_name: String,
    pub job_title: Option<String>,
}

/// People a document can be shared with: active accounts except the caller.
pub async fn recipients(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    let people: Vec<Recipient> =
        sqlx::query_as("SELECT id, full_name, job_title FROM users WHERE is_active AND id <> $1 ORDER BY lower(full_name)")
            .bind(me.id)
            .fetch_all(&state.pool)
            .await?;
    Ok(Json(json!({ "people": people })))
}

pub async fn get(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    Ok(Json(json!({ "document": visible(&state, &me, id).await? })))
}

#[derive(Deserialize)]
pub struct FileQuery {
    #[serde(default)]
    pub download: bool,
}

/// Serves the file. PDF and images open in the browser unless `?download=true`;
/// every other type is always downloaded.
pub async fn file(
    State(state): State<AppState>,
    me: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<FileQuery>,
) -> AppResult<Response> {
    let d = visible(&state, &me, id).await?;
    let f = tokio::fs::File::open(path_of(&state, id)).await.map_err(|e| AppError::Internal(e.into()))?;
    let inline = viewable(&d.mime) && !q.download;
    let disposition = content_disposition(&d.file_name, inline);
    let mut res = Body::from_stream(tokio_util_stream(f)).into_response();
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(if inline { mime_static(&d.mime) } else { "application/octet-stream" }));
    h.insert(header::CONTENT_LENGTH, HeaderValue::from(d.size_bytes as u64));
    h.insert(header::CONTENT_DISPOSITION, HeaderValue::from_str(&disposition).map_err(|e| AppError::Internal(e.into()))?);
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    Ok(res)
}

/// RFC 6266 / 5987: an ASCII fallback plus the exact UTF-8 name.
pub(crate) fn content_disposition(file_name: &str, inline: bool) -> String {
    let ascii: String = file_name.chars().map(|c| if c.is_ascii_graphic() && c != '"' && c != '\\' || c == ' ' { c } else { '_' }).collect();
    let encoded: String = file_name
        .bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect();
    format!("{}; filename=\"{ascii}\"; filename*=UTF-8''{encoded}", if inline { "inline" } else { "attachment" })
}

fn mime_static(m: &str) -> &'static str {
    match m {
        "application/pdf" => "application/pdf",
        "image/png" => "image/png",
        "image/jpeg" => "image/jpeg",
        "image/webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

/// Reads the file in chunks without loading it whole in memory.
pub(crate) fn tokio_util_stream(f: tokio::fs::File) -> impl futures_util::Stream<Item = std::io::Result<Vec<u8>>> {
    use tokio::io::AsyncReadExt;
    futures_util::stream::unfold(Some(f), |state| async move {
        let mut f = state?;
        let mut buf = vec![0u8; 64 * 1024];
        match f.read(&mut buf).await {
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(n);
                Some((Ok(buf), Some(f)))
            }
            Err(e) => Some((Err(e), None)),
        }
    })
}

/// Edits the description and visibility, or archives / restores a document. The author always
/// may; the admin, DG and assistant may on « equipe » and « direction » documents.
pub async fn update(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(m): Json<Meta>,
) -> AppResult<StatusCode> {
    let d = visible(&state, &me, id).await?;
    if !d.can_edit {
        return Err(AppError::Forbidden);
    }
    let archived = m.is_archived;
    let c = clean(&state, m, "", d.uploaded_by, &d.visibility, Some(id)).await?;
    if !d.is_mine && matches!(c.visibility.as_str(), "prive" | "personnes") {
        return Err(bad("Seul l'auteur peut rendre ce document privé ou le réserver à des personnes choisies."));
    }
    let mut tx = state.pool.begin().await?;
    let r = sqlx::query(
        "UPDATE documents SET title = $2, category = $3, reference = $4, description = $5, doc_date = $6, visibility = $7,
                client_id = $8, project_id = $9, is_archived = coalesce($10, is_archived), updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(&c.title)
    .bind(&c.category)
    .bind(&c.reference)
    .bind(&c.description)
    .bind(c.doc_date)
    .bind(&c.visibility)
    .bind(c.client_id)
    .bind(c.project_id)
    .bind(archived)
    .execute(&mut *tx)
    .await?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    replace_shares(&mut tx, id, &c.shared_with).await?;
    tx.commit().await?;
    let (kind, mut detail) = match archived {
        Some(true) if !d.is_archived => ("document_archived", c.title.clone()),
        Some(false) if d.is_archived => ("document_restored", c.title.clone()),
        _ => ("document_updated", c.title.clone()),
    };
    if c.visibility != d.visibility {
        detail.push_str(&format!(" ; visibilité : {} → {}", visibility_label(&d.visibility), visibility_label(&c.visibility)));
    }
    journal::trace(&state, &me, &client, kind, detail).await;
    Ok(StatusCode::NO_CONTENT)
}

/// Permanent deletion, administrator only (others archive), and only of a document they see.
pub async fn delete(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    me.require(Role::Admin)?;
    let d = visible(&state, &me, id).await?;
    let r = sqlx::query("DELETE FROM documents WHERE id = $1").bind(id).execute(&state.pool).await?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    if let Err(e) = tokio::fs::remove_file(path_of(&state, id)).await {
        tracing::warn!(%id, error = %e, "document file not removed");
    }
    journal::trace(&state, &me, &client, "document_deleted", format!("{} — {}", d.title, d.file_name)).await;
    Ok(StatusCode::NO_CONTENT)
}

/// Number of team and direction documents filed in the last 7 days (dashboard); private and
/// shared ones are left out.
pub async fn recent_count(state: &AppState) -> AppResult<i64> {
    let (n,): (i64,) = sqlx::query_as(
        "SELECT count(*) FROM documents
         WHERE created_at > now() - interval '7 days' AND NOT is_archived AND visibility IN ('equipe', 'direction')",
    )
        .fetch_one(&state.pool)
        .await?;
    Ok(n)
}
