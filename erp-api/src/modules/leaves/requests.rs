//! Leave requests: ask, accept or refuse (one decision closes the request), cancel, certificate.

use axum::{
    Json,
    body::Body,
    extract::{Multipart, Path, Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::FromRow;
use time::{Date, OffsetDateTime};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use super::{
    balances::{balance_of, in_days},
    days, rules, today,
};
use crate::{
    auth::CurrentUser,
    journal,
    security::client::Client,
    error::{AppError, AppResult},
    mail::Email,
    modules::{
        documents::{content_disposition, detect, safe_name, tokio_util_stream},
        one_of, opt_text, req_text,
    },
    state::AppState,
    users::Role,
};

pub const KINDS: &[&str] = &["conge_paye", "permission", "maladie", "sans_solde"];
const MONTHS: [&str; 12] =
    ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

fn bad(msg: &str) -> AppError {
    AppError::BadRequest(msg.into())
}

/// "1er mars 2027", "15 mars 2027".
pub fn fr_date(d: Date) -> String {
    let day = if d.day() == 1 { "1er".to_owned() } else { d.day().to_string() };
    format!("{day} {} {}", MONTHS[d.month() as usize - 1], d.year())
}

pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "conge_paye" => "Congé payé",
        "permission" => "Permission exceptionnelle",
        "maladie" => "Maladie",
        _ => "Absence sans solde",
    }
}

#[derive(FromRow, Clone)]
pub struct Row {
    pub id: Uuid,
    pub user_id: Uuid,
    pub user_name: String,
    pub user_role: String,
    pub kind: String,
    pub start_date: Date,
    pub start_pm: bool,
    pub end_date: Date,
    pub end_am: bool,
    pub days_tenths: i32,
    pub reason: Option<String>,
    pub status: String,
    pub decided_by: Option<Uuid>,
    pub decided_by_name: Option<String>,
    pub decided_at: Option<OffsetDateTime>,
    pub decision_comment: Option<String>,
    pub attachment_name: Option<String>,
    pub attachment_mime: Option<String>,
    pub attachment_size: Option<i64>,
    pub created_at: OffsetDateTime,
}

macro_rules! row_select {
    ($tail:literal) => {
        concat!(
            "SELECT r.id, r.user_id, u.full_name AS user_name, u.role AS user_role, r.kind, r.start_date, r.start_pm,
                    r.end_date, r.end_am, (r.days * 10)::int AS days_tenths, r.reason, r.status, r.decided_by,
                    d.full_name AS decided_by_name, r.decided_at, r.decision_comment, r.attachment_name,
                    r.attachment_mime, r.attachment_size, r.created_at
             FROM leave_requests r JOIN users u ON u.id = r.user_id LEFT JOIN users d ON d.id = r.decided_by ",
            $tail
        )
    };
}

impl Row {
    pub fn role(&self) -> Role {
        Role::parse(&self.user_role).unwrap_or(Role::Employe)
    }

    fn json(&self, over_balance_tenths: Option<i32>) -> Value {
        let rfc = |t: OffsetDateTime| t.format(&time::format_description::well_known::Rfc3339).ok();
        let mut v = json!({
            "id": self.id,
            "user_id": self.user_id,
            "user_name": self.user_name,
            "user_role": self.user_role,
            "kind": self.kind,
            "start_date": self.start_date.to_string(),
            "start_pm": self.start_pm,
            "end_date": self.end_date.to_string(),
            "end_am": self.end_am,
            "days": in_days(self.days_tenths),
            "reason": self.reason,
            "status": self.status,
            "decided_by": self.decided_by,
            "decided_by_name": self.decided_by_name,
            "decided_at": self.decided_at.and_then(rfc),
            "decision_comment": self.decision_comment,
            "attachment_name": self.attachment_name,
            "attachment_size": self.attachment_size,
            "created_at": rfc(self.created_at),
        });
        if let Some(over) = over_balance_tenths {
            v["over_balance"] = json!(in_days(over));
        }
        v
    }
}

async fn fetch(state: &AppState, id: Uuid) -> AppResult<Row> {
    sqlx::query_as::<_, Row>(row_select!("WHERE r.id = $1")).bind(id).fetch_optional(&state.pool).await?.ok_or(AppError::NotFound)
}

/// The request if `me` may see it; 404 otherwise (its existence is not revealed).
async fn visible(state: &AppState, me: &CurrentUser, id: Uuid) -> AppResult<Row> {
    let r = fetch(state, id).await?;
    if rules::can_see(me, r.user_id, r.role()) { Ok(r) } else { Err(AppError::NotFound) }
}

/// Days beyond the balance, shown to a decider for a pending paid leave.
async fn over_balance(state: &AppState, me: &CurrentUser, r: &Row) -> AppResult<Option<i32>> {
    if r.kind != "conge_paye" || r.status != "en_attente" || !rules::can_decide(me, r.user_id, r.role()) {
        return Ok(None);
    }
    let b = balance_of(&state.pool, r.user_id, &state.config).await?;
    Ok(Some((r.days_tenths - b.balance).max(0)).filter(|o| *o > 0))
}

async fn event(state: &AppState, id: Uuid, actor: Uuid, action: &str, comment: Option<&str>) -> AppResult<()> {
    sqlx::query("INSERT INTO leave_events (request_id, actor_id, action, comment) VALUES ($1, $2, $3, $4)")
        .bind(id)
        .bind(actor)
        .bind(action)
        .bind(comment)
        .execute(&state.pool)
        .await?;
    Ok(())
}

fn link(state: &AppState, path: &str, id: Uuid) -> String {
    format!("{}{path}?demande={id}", state.config.app_origin.trim_end_matches('/'))
}

/// Emails the active users having one of `roles`, except `except`.
async fn notify(state: &AppState, roles: &[Role], except: &[Uuid], subject: &str, body: &(dyn Fn(&str) -> String + Sync)) -> AppResult<()> {
    let roles: Vec<&str> = roles.iter().map(|r| r.as_str()).collect();
    let people: Vec<(Uuid, String, String)> =
        sqlx::query_as("SELECT id, email, full_name FROM users WHERE is_active AND role = ANY($1)").bind(&roles).fetch_all(&state.pool).await?;
    for (id, email, name) in people.into_iter().filter(|(id, ..)| !except.contains(id)) {
        let _ = id;
        state.mailer.send(Email { to: email, subject: subject.to_owned(), body: body(&name) });
    }
    Ok(())
}

async fn notify_user(state: &AppState, user: Uuid, subject: &str, body: &(dyn Fn(&str) -> String + Sync)) -> AppResult<()> {
    let person: Option<(String, String)> =
        sqlx::query_as("SELECT email, full_name FROM users WHERE id = $1 AND is_active").bind(user).fetch_optional(&state.pool).await?;
    if let Some((email, name)) = person {
        state.mailer.send(Email { to: email, subject: subject.to_owned(), body: body(&name) });
    }
    Ok(())
}

fn period(r: &Row) -> String {
    let start = format!("{}{}", fr_date(r.start_date), if r.start_pm { " (après-midi)" } else { "" });
    let end = format!("{}{}", fr_date(r.end_date), if r.end_am { " (matin)" } else { "" });
    if r.start_date == r.end_date && !r.start_pm && !r.end_am {
        format!("le {start}")
    } else {
        format!("du {start} au {end}")
    }
}

const SIGNATURE: &str = "\n\n— CIACEMS · ERP interne\nCe message est automatique, merci de ne pas y répondre.";

// ---------------------------------------------------------------------------
// List, read
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct ListQuery {
    pub vue: Option<String>,
    pub status: Option<String>,
}

pub async fn list(State(state): State<AppState>, me: CurrentUser, Query(q): Query<ListQuery>) -> AppResult<Json<Value>> {
    let rows: Vec<Row> = sqlx::query_as(row_select!("ORDER BY r.start_date DESC, r.created_at DESC")).fetch_all(&state.pool).await?;
    let vue = q.vue.as_deref().unwrap_or("mes_demandes");
    let mut out = Vec::new();
    for r in rows {
        let keep = match vue {
            "a_traiter" => r.status == "en_attente" && rules::can_decide(&me, r.user_id, r.role()),
            "toutes" => r.user_id != me.id && rules::can_see(&me, r.user_id, r.role()),
            _ => r.user_id == me.id,
        } && q.status.as_deref().is_none_or(|s| s == r.status);
        if keep {
            let over = over_balance(&state, &me, &r).await?;
            out.push(r.json(over));
        }
    }
    Ok(Json(json!({ "requests": out })))
}

pub async fn get(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let r = visible(&state, &me, id).await?;
    let events: Vec<(String, Option<String>, Option<String>, OffsetDateTime)> = sqlx::query_as(
        "SELECT e.action, u.full_name, e.comment, e.created_at FROM leave_events e LEFT JOIN users u ON u.id = e.actor_id
         WHERE e.request_id = $1 ORDER BY e.id",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    let events: Vec<Value> = events
        .into_iter()
        .map(|(action, actor, comment, at)| {
            json!({ "action": action, "actor_name": actor, "comment": comment,
                    "created_at": at.format(&time::format_description::well_known::Rfc3339).ok() })
        })
        .collect();
    let over = over_balance(&state, &me, &r).await?;
    Ok(Json(json!({ "request": r.json(over), "events": events, "can_decide": rules::can_decide(&me, r.user_id, r.role()) })))
}

/// Number of pending requests `me` can decide (dashboards).
pub async fn to_decide(state: &AppState, me: &CurrentUser) -> AppResult<i64> {
    if !rules::is_decider(me) {
        return Ok(0);
    }
    let pending: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT r.user_id, u.role FROM leave_requests r JOIN users u ON u.id = r.user_id WHERE r.status = 'en_attente'",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(pending.iter().filter(|(u, role)| rules::can_decide(me, *u, Role::parse(role).unwrap_or(Role::Employe))).count() as i64)
}

// ---------------------------------------------------------------------------
// Ask
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct NewLeave {
    pub kind: String,
    pub start_date: Date,
    #[serde(default)]
    pub start_pm: bool,
    pub end_date: Date,
    #[serde(default)]
    pub end_am: bool,
    pub reason: Option<String>,
}

pub async fn holidays_between(state: &AppState, from: Date, to: Date) -> AppResult<Vec<Date>> {
    Ok(sqlx::query_scalar("SELECT day FROM public_holidays WHERE day BETWEEN $1 AND $2").bind(from).bind(to).fetch_all(&state.pool).await?)
}

pub async fn create(State(state): State<AppState>, me: CurrentUser, Json(b): Json<NewLeave>) -> AppResult<(StatusCode, Json<Value>)> {
    let kind = one_of(&b.kind, KINDS, "Type de demande")?;
    let my_role = me.role().ok_or(AppError::Forbidden)?;
    if b.end_date < b.start_date {
        return Err(bad("La date de fin précède la date de début."));
    }
    if (b.end_date - b.start_date).whole_days() > 366 {
        return Err(bad("Une demande couvre un an au plus."));
    }
    if my_role == Role::Stagiaire && kind == "conge_paye" {
        return Err(bad("Les stagiaires n'acquièrent pas de congés payés : choisissez un autre type."));
    }
    let reason = opt_text(b.reason, 1000, "Le motif")?;
    if kind == "permission" && reason.is_none() {
        return Err(bad("Précisez le motif de la permission."));
    }
    let holidays = holidays_between(&state, b.start_date, b.end_date).await?;
    let tenths = days::count_tenths(b.start_date, b.start_pm, b.end_date, b.end_am, &holidays);
    if tenths == 0 {
        return Err(bad("Aucun jour ouvré dans cette période."));
    }
    let overlap: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM leave_requests WHERE user_id = $1 AND status IN ('en_attente', 'acceptee')
                        AND start_date <= $3 AND end_date >= $2)",
    )
    .bind(me.id)
    .bind(b.start_date)
    .bind(b.end_date)
    .fetch_one(&state.pool)
    .await?;
    if overlap {
        return Err(AppError::Conflict("Une autre demande couvre déjà une partie de ces dates.".into()));
    }
    let declared = rules::deciders(my_role).is_empty();
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO leave_requests (id, user_id, kind, start_date, start_pm, end_date, end_am, days, reason, status, decided_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8::numeric / 10, $9, $10, CASE WHEN $11 THEN now() END)",
    )
    .bind(id)
    .bind(me.id)
    .bind(&kind)
    .bind(b.start_date)
    .bind(b.start_pm)
    .bind(b.end_date)
    .bind(b.end_am)
    .bind(tenths)
    .bind(&reason)
    .bind(if declared { "acceptee" } else { "en_attente" })
    .bind(declared)
    .execute(&state.pool)
    .await?;
    event(&state, id, me.id, if declared { "declaree" } else { "demande" }, reason.as_deref()).await?;
    let r = fetch(&state, id).await?;
    let what = format!("{} {}, {}", kind_label(&kind), period(&r), days::format_days(tenths));
    if declared {
        let subject = format!("Absence de la direction : {}", r.user_name);
        let link = link(&state, "/conges/calendrier", id);
        notify(&state, rules::watchers(my_role), &[me.id], &subject, &|name| {
            format!("Bonjour {name},\n\n{} sera absent(e) : {what}.\n\nCalendrier : {link}{SIGNATURE}", r.user_name)
        })
        .await?;
    } else {
        let subject = format!("Demande de congé : {}", r.user_name);
        let link = link(&state, "/conges/demandes", id);
        let reason_line = reason.as_deref().map(|m| format!("\nMotif : {m}")).unwrap_or_default();
        notify(&state, rules::deciders(my_role), &[me.id], &subject, &|name| {
            format!(
                "Bonjour {name},\n\n{} demande : {what}.{reason_line}\n\nUne seule décision suffit (la vôtre ou celle de l'autre responsable).\nTraiter la demande : {link}{SIGNATURE}",
                r.user_name
            )
        })
        .await?;
    }
    Ok((StatusCode::CREATED, Json(json!({ "request": r.json(None) }))))
}

// ---------------------------------------------------------------------------
// Decide, cancel
// ---------------------------------------------------------------------------

#[derive(Deserialize, Default)]
pub struct Decision {
    pub comment: Option<String>,
}

async fn decide(state: &AppState, me: &CurrentUser, client: &Client, id: Uuid, accept: bool, comment: Option<String>) -> AppResult<Json<Value>> {
    let r = visible(state, me, id).await?;
    if !rules::can_decide(me, r.user_id, r.role()) {
        return Err(AppError::Forbidden);
    }
    let comment = if accept { opt_text(comment, 1000, "Le commentaire")? } else { Some(req_text(comment.unwrap_or_default(), 1000, "Le motif du refus")?) };
    let status = if accept { "acceptee" } else { "refusee" };
    let done = sqlx::query(
        "UPDATE leave_requests SET status = $2, decided_by = $3, decided_at = now(), decision_comment = $4, updated_at = now()
         WHERE id = $1 AND status = 'en_attente'",
    )
    .bind(id)
    .bind(status)
    .bind(me.id)
    .bind(&comment)
    .execute(&state.pool)
    .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict("Cette demande a déjà été traitée.".into()));
    }
    event(state, id, me.id, status, comment.as_deref()).await?;
    let r = fetch(state, id).await?;
    let verdict = if accept { "acceptée" } else { "refusée" };
    let what = format!("{} {}", kind_label(&r.kind), period(&r));
    let motif = if accept { String::new() } else { comment.as_deref().map(|c| format!(" ; motif : {c}")).unwrap_or_default() };
    let kind = if accept { "leave_accepted" } else { "leave_refused" };
    journal::trace(state, me, client, kind, format!("{} — {what}{motif}", r.user_name)).await;
    let note = comment.as_deref().map(|c| format!("\nCommentaire : {c}")).unwrap_or_default();
    let mine = link(state, "/conges", id);
    notify_user(state, r.user_id, &format!("Votre demande de congé est {verdict}"), &|name| {
        format!("Bonjour {name},\n\nVotre demande ({what}) a été {verdict} par {}.{note}\n\nMes congés : {mine}{SIGNATURE}", me.full_name)
    })
    .await?;
    let theirs = link(state, "/conges/demandes", id);
    notify(state, rules::deciders(r.role()), &[me.id, r.user_id], &format!("Congé de {} : {verdict}", r.user_name), &|name| {
        format!("Bonjour {name},\n\nPour information, {} a {verdict} la demande de {} ({what}).{note}\n\n{theirs}{SIGNATURE}", me.full_name, r.user_name)
    })
    .await?;
    Ok(Json(json!({ "request": r.json(None) })))
}

pub async fn accept(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>, body: Option<Json<Decision>>) -> AppResult<Json<Value>> {
    decide(&state, &me, &client, id, true, body.and_then(|Json(b)| b.comment)).await
}

pub async fn refuse(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>, body: Option<Json<Decision>>) -> AppResult<Json<Value>> {
    decide(&state, &me, &client, id, false, body.and_then(|Json(b)| b.comment)).await
}

pub async fn cancel(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    let r = visible(&state, &me, id).await?;
    if r.user_id != me.id {
        return Err(AppError::Forbidden);
    }
    let allowed = r.status == "en_attente" || (r.status == "acceptee" && r.start_date > today(&state.config));
    if !allowed {
        return Err(AppError::Conflict("Cette demande ne peut plus être annulée.".into()));
    }
    let done = sqlx::query("UPDATE leave_requests SET status = 'annulee', updated_at = now() WHERE id = $1 AND status = $2")
        .bind(id)
        .bind(&r.status)
        .execute(&state.pool)
        .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict("Cette demande a déjà été traitée.".into()));
    }
    event(&state, id, me.id, "annulee", None).await?;
    let was = if r.status == "acceptee" { " (déjà acceptée)" } else { "" };
    journal::trace(&state, &me, &client, "leave_cancelled", format!("{} — {} {}{was}", r.user_name, kind_label(&r.kind), period(&r))).await;
    if r.status == "acceptee" {
        let what = format!("{} {}", kind_label(&r.kind), period(&r));
        let theirs = link(&state, "/conges/calendrier", id);
        notify(&state, rules::watchers(r.role()), &[me.id], &format!("Congé annulé : {}", r.user_name), &|name| {
            format!("Bonjour {name},\n\n{} a annulé son congé accepté ({what}).\n\n{theirs}{SIGNATURE}", r.user_name)
        })
        .await?;
    }
    Ok(Json(json!({ "request": fetch(&state, id).await?.json(None) })))
}

// ---------------------------------------------------------------------------
// Certificate (sick note, family event): PDF or image, same visibility as the request
// ---------------------------------------------------------------------------

fn attachment_path(state: &AppState, id: Uuid) -> std::path::PathBuf {
    state.config.documents_dir.join("conges").join(id.to_string())
}

pub async fn upload_attachment(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>, mut form: Multipart) -> AppResult<Json<Value>> {
    let r = visible(&state, &me, id).await?;
    if r.user_id != me.id {
        return Err(AppError::Forbidden);
    }
    if r.status == "annulee" {
        return Err(AppError::Conflict("Cette demande est annulée.".into()));
    }
    let dir = state.config.documents_dir.join("conges");
    tokio::fs::create_dir_all(&dir).await.map_err(|e| AppError::Internal(e.into()))?;
    let tmp = dir.join(format!(".{}.part", Uuid::new_v4()));
    let received = receive(&state, &mut form, &tmp).await;
    let (name, mime, size) = match received {
        Ok(v) => v,
        Err(e) => {
            let _ = tokio::fs::remove_file(&tmp).await;
            return Err(e);
        }
    };
    tokio::fs::rename(&tmp, attachment_path(&state, id)).await.map_err(|e| AppError::Internal(e.into()))?;
    sqlx::query("UPDATE leave_requests SET attachment_name = $2, attachment_mime = $3, attachment_size = $4, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(&name)
        .bind(mime)
        .bind(size)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "request": fetch(&state, id).await?.json(None) })))
}

/// Writes the `file` field to `tmp`; returns its name, type and size.
async fn receive(state: &AppState, form: &mut Multipart, tmp: &std::path::Path) -> AppResult<(String, &'static str, i64)> {
    let max = state.config.document_max_bytes;
    while let Some(mut field) = form.next_field().await.map_err(|_| bad("Envoi interrompu."))? {
        if field.name() != Some("file") {
            continue;
        }
        let name = safe_name(field.file_name().unwrap_or("justificatif"));
        let mut out = tokio::fs::File::create(tmp).await.map_err(|e| AppError::Internal(e.into()))?;
        let mut head = Vec::new();
        let mut size = 0usize;
        while let Some(chunk) = field.chunk().await.map_err(|_| bad("Envoi interrompu."))? {
            size += chunk.len();
            if size > max {
                return Err(bad(&format!("Fichier trop lourd : {} Mo au plus.", max / (1024 * 1024))));
            }
            if head.len() < 16 {
                head.extend_from_slice(&chunk[..chunk.len().min(16 - head.len())]);
            }
            out.write_all(&chunk).await.map_err(|e| AppError::Internal(e.into()))?;
        }
        out.flush().await.map_err(|e| AppError::Internal(e.into()))?;
        let mime = detect(&name, &head)
            .filter(|m| matches!(*m, "application/pdf" | "image/png" | "image/jpeg" | "image/webp"))
            .ok_or_else(|| bad("Justificatif : PDF ou photo (PNG, JPEG, WebP) seulement."))?;
        if size == 0 {
            return Err(bad("Le fichier est vide."));
        }
        return Ok((name, mime, size as i64));
    }
    Err(bad("Aucun fichier reçu."))
}

pub async fn attachment(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Response> {
    let r = visible(&state, &me, id).await?;
    let (Some(name), Some(mime), Some(size)) = (r.attachment_name, r.attachment_mime, r.attachment_size) else {
        return Err(AppError::NotFound);
    };
    let f = tokio::fs::File::open(attachment_path(&state, id)).await.map_err(|_| AppError::NotFound)?;
    let mut res = Body::from_stream(tokio_util_stream(f)).into_response();
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_str(&mime).map_err(|e| AppError::Internal(e.into()))?);
    h.insert(header::CONTENT_LENGTH, HeaderValue::from(size as u64));
    h.insert(header::CONTENT_DISPOSITION, HeaderValue::from_str(&content_disposition(&name, false)).map_err(|e| AppError::Internal(e.into()))?);
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    Ok(res)
}

// ---------------------------------------------------------------------------
// Team calendar (deciders): accepted and pending requests overlapping a month
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct MonthQuery {
    pub month: Option<String>,
}

pub async fn calendar(State(state): State<AppState>, me: CurrentUser, Query(q): Query<MonthQuery>) -> AppResult<Json<Value>> {
    if !rules::is_decider(&me) {
        return Err(AppError::Forbidden);
    }
    let first = match q.month.as_deref() {
        Some(m) => Date::parse(&format!("{m}-01"), time::macros::format_description!("[year]-[month]-[day]"))
            .map_err(|_| bad("Mois invalide (AAAA-MM)."))?,
        None => today(&state.config).replace_day(1).map_err(|e| AppError::Internal(e.into()))?,
    };
    let last = first.replace_day(first.month().length(first.year())).map_err(|e| AppError::Internal(e.into()))?;
    let rows: Vec<Row> = sqlx::query_as(row_select!(
        "WHERE r.status IN ('en_attente', 'acceptee') AND r.start_date <= $2 AND r.end_date >= $1 ORDER BY lower(u.full_name), r.start_date"
    ))
    .bind(first)
    .bind(last)
    .fetch_all(&state.pool)
    .await?;
    let mut people: Vec<Value> = Vec::new();
    for r in rows.into_iter().filter(|r| rules::can_see(&me, r.user_id, r.role())) {
        let item = json!({ "id": r.id, "kind": r.kind, "status": r.status, "start_date": r.start_date.to_string(),
                           "start_pm": r.start_pm, "end_date": r.end_date.to_string(), "end_am": r.end_am,
                           "days": in_days(r.days_tenths) });
        match people.iter_mut().find(|p| p["user_id"] == json!(r.user_id)) {
            Some(p) => p["items"].as_array_mut().expect("items").push(item),
            None => people.push(json!({ "user_id": r.user_id, "user_name": r.user_name, "role": r.user_role, "items": [item] })),
        }
    }
    let holidays: Vec<Value> = sqlx::query_as::<_, (Date, String)>("SELECT day, label FROM public_holidays WHERE day BETWEEN $1 AND $2 ORDER BY day")
        .bind(first)
        .bind(last)
        .fetch_all(&state.pool)
        .await?
        .into_iter()
        .map(|(d, l)| json!({ "day": d.to_string(), "label": l }))
        .collect();
    Ok(Json(json!({ "month": format!("{}-{:02}", first.year(), first.month() as u8), "people": people, "holidays": holidays })))
}
