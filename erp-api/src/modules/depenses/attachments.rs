//! Supporting documents of an expense order (invoices, receipts, payroll statements). They stay
//! in the module: never filed in Documents, never shown to the administrator, every opening
//! written to the audit log.

use axum::{
    Json,
    body::Body,
    extract::{Multipart, Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use super::{
    ROLES_READ, ROLES_WRITE, attachments_dir,
    orders::{self, Attachment},
};
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    journal,
    modules::{
        documents::{content_disposition, detect, safe_name, tokio_util_stream},
        require_roles,
    },
    security::client::Client,
    state::AppState,
    users,
};

const ACCEPTED: &[&str] = &["application/pdf", "image/jpeg", "image/png"];

fn bad(msg: &str) -> AppError {
    AppError::BadRequest(msg.to_owned())
}

fn not_now() -> AppError {
    AppError::Conflict(
        "Les pièces se joignent avant l'envoi au parapheur, ou après un refus.".into(),
    )
}

pub async fn upload(
    State(state): State<AppState>,
    me: CurrentUser,
    Path(id): Path<Uuid>,
    mut form: Multipart,
) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, ROLES_WRITE)?;
    if !orders::editable(&orders::fetch(&state, id).await?) {
        return Err(not_now());
    }
    let dir = attachments_dir(&state);
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    let pid = Uuid::new_v4();
    let tmp = dir.join(format!(".{pid}.part"));
    let result = receive(&state, &me, id, pid, &tmp, &mut form).await;
    if result.is_err() {
        let _ = tokio::fs::remove_file(&tmp).await;
    }
    result
}

async fn receive(
    state: &AppState,
    me: &CurrentUser,
    id: Uuid,
    pid: Uuid,
    tmp: &std::path::Path,
    form: &mut Multipart,
) -> AppResult<(StatusCode, Json<Value>)> {
    let max = state.config.document_max_bytes;
    let too_big = || {
        bad(&format!(
            "Fichier trop lourd : {} Mo au plus.",
            max / (1024 * 1024)
        ))
    };
    let mut file: Option<(String, i64, String, &'static str)> = None;
    while let Some(mut field) = form
        .next_field()
        .await
        .map_err(|_| bad("Envoi interrompu ou trop lourd."))?
    {
        if field.name() != Some("file") {
            continue;
        }
        if file.is_some() {
            return Err(bad("Un seul fichier par envoi."));
        }
        let file_name = safe_name(field.file_name().unwrap_or(""));
        let mut out = tokio::fs::File::create(tmp)
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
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
            out.write_all(&chunk)
                .await
                .map_err(|e| AppError::Internal(e.into()))?;
        }
        out.flush()
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
        let mime = detect(&file_name, &head)
            .filter(|m| ACCEPTED.contains(m))
            .ok_or_else(|| bad("Joignez un PDF, une photo JPEG ou PNG."))?;
        file = Some((file_name, size as i64, hex::encode(hasher.finalize()), mime));
    }
    let (file_name, size, sha256, mime) = file.ok_or_else(|| bad("Choisissez un fichier."))?;
    tokio::fs::rename(tmp, attachments_dir(state).join(pid.to_string()))
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    let inserted = sqlx::query(
        "INSERT INTO expense_attachments (id, order_id, file_name, mime, size_bytes, sha256, uploaded_by) VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(pid)
    .bind(id)
    .bind(&file_name)
    .bind(mime)
    .bind(size)
    .bind(&sha256)
    .bind(me.id)
    .execute(&state.pool)
    .await;
    if let Err(e) = inserted {
        let _ = tokio::fs::remove_file(attachments_dir(state).join(pid.to_string())).await;
        return Err(e.into());
    }
    let a = Attachment {
        id: pid,
        file_name,
        mime: mime.to_owned(),
        size_bytes: size,
    };
    Ok((StatusCode::CREATED, Json(json!({ "attachment": a }))))
}

async fn find(state: &AppState, id: Uuid, pid: Uuid) -> AppResult<Attachment> {
    sqlx::query_as("SELECT id, file_name, mime, size_bytes FROM expense_attachments WHERE id = $1 AND order_id = $2")
        .bind(pid)
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::NotFound)
}

pub async fn open(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path((id, pid)): Path<(Uuid, Uuid)>,
) -> AppResult<Response> {
    require_roles(&me, ROLES_READ)?;
    let o = orders::fetch(&state, id).await?;
    let a = find(&state, id, pid).await?;
    let f = tokio::fs::File::open(attachments_dir(&state).join(pid.to_string()))
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    let what = format!(
        "{} · {}",
        o.number.clone().unwrap_or_else(|| o.id.to_string()),
        a.file_name
    );
    users::audit(
        &state.pool,
        Some(me.id),
        None,
        "depense_piece_ouverte",
        &client,
        Some(&what),
    )
    .await?;
    let mut res = Body::from_stream(tokio_util_stream(f)).into_response();
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&a.mime).map_err(|e| AppError::Internal(e.into()))?,
    );
    h.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&content_disposition(&a.file_name, true))
            .map_err(|e| AppError::Internal(e.into()))?,
    );
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    Ok(res)
}

pub async fn remove(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path((id, pid)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    require_roles(&me, ROLES_WRITE)?;
    let order = orders::fetch(&state, id).await?;
    if !orders::editable(&order) {
        return Err(not_now());
    }
    let a = find(&state, id, pid).await?;
    sqlx::query("DELETE FROM expense_attachments WHERE id = $1")
        .bind(pid)
        .execute(&state.pool)
        .await?;
    let _ = tokio::fs::remove_file(attachments_dir(&state).join(pid.to_string())).await;
    let number = order.number.as_deref().unwrap_or("brouillon");
    journal::trace(&state, &me, &client, "expense_attachment_deleted", format!("{number} — {}", a.file_name)).await;
    Ok(StatusCode::NO_CONTENT)
}
