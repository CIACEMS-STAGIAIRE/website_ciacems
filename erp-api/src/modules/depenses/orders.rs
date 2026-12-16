//! Expense orders: drafts written by the assistant, then numbered and sent to the parapheur.
//! The state shown (`etat`) mixes the order's own status with its signature request's.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection};
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::{ROLES_READ, ROLES_WRITE};
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    journal,
    modules::{leaves, one_of, opt_text, req_text, require_roles, sales::settings, signatures},
    security::client::Client,
    state::AppState,
};

pub const MAX_LINES: usize = 30;
pub const MAX_AMOUNT: i64 = 999_999_999_999;
pub const PAYMENT_MODES: &[&str] = &["especes", "mobile_money", "virement"];

/// State shown: brouillon, au_parapheur, refuse, a_payer, paye, annule.
macro_rules! etat_sql {
    () => {
        "CASE WHEN o.status = 'envoye' THEN
               CASE s.status WHEN 'signe' THEN 'a_payer' WHEN 'refuse' THEN 'refuse' ELSE 'au_parapheur' END
             ELSE o.status END"
    };
}

macro_rules! select {
    ($rest:literal) => {
        concat!(
            "SELECT o.id, o.status, ", etat_sql!(), " AS etat, o.number, o.subject, o.beneficiary, o.payment_mode,
                    o.advanced_by, a.full_name AS advanced_by_name, o.urgent, o.numbered_on,
                    (SELECT coalesce(sum(l.amount), 0)::bigint FROM expense_lines l WHERE l.order_id = o.id) AS total,
                    ARRAY(SELECT DISTINCT st.name FROM expense_lines l JOIN expense_structures st ON st.id = l.structure_id
                          WHERE l.order_id = o.id ORDER BY st.name) AS structures,
                    o.signature_request_id, s.reference AS signature_reference, s.decision_comment, s.document_id AS signed_document_id,
                    o.cancel_reason, c.full_name AS created_by_name, o.created_by, o.created_at, o.updated_at
             FROM expense_orders o
             LEFT JOIN signature_requests s ON s.id = o.signature_request_id
             LEFT JOIN users a ON a.id = o.advanced_by
             LEFT JOIN users c ON c.id = o.created_by ",
            $rest
        )
    };
}

#[derive(FromRow, Serialize, Clone)]
pub struct Order {
    pub id: Uuid,
    pub status: String,
    pub etat: String,
    pub number: Option<String>,
    pub subject: String,
    pub beneficiary: String,
    pub payment_mode: String,
    pub advanced_by: Option<Uuid>,
    pub advanced_by_name: Option<String>,
    pub urgent: bool,
    pub numbered_on: Option<Date>,
    pub total: i64,
    pub structures: Vec<String>,
    pub signature_request_id: Option<Uuid>,
    pub signature_reference: Option<String>,
    pub decision_comment: Option<String>,
    pub signed_document_id: Option<Uuid>,
    pub cancel_reason: Option<String>,
    pub created_by_name: Option<String>,
    #[serde(skip)]
    pub created_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(FromRow, Serialize, Clone)]
pub struct Line {
    pub label: String,
    pub structure_id: Uuid,
    pub structure: String,
    pub category_id: Uuid,
    pub category: String,
    pub amount: i64,
}

#[derive(FromRow, Serialize, Clone)]
pub struct Attachment {
    pub id: Uuid,
    pub file_name: String,
    pub mime: String,
    pub size_bytes: i64,
}

pub(crate) async fn fetch(state: &AppState, id: Uuid) -> AppResult<Order> {
    sqlx::query_as(select!("WHERE o.id = $1"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::NotFound)
}

pub(crate) async fn lines(state: &AppState, id: Uuid) -> AppResult<Vec<Line>> {
    Ok(sqlx::query_as(
        "SELECT l.label, l.structure_id, st.name AS structure, l.category_id, ca.name AS category, l.amount
         FROM expense_lines l
         JOIN expense_structures st ON st.id = l.structure_id
         JOIN expense_categories ca ON ca.id = l.category_id
         WHERE l.order_id = $1 ORDER BY l.position",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?)
}

pub(crate) async fn attachments(state: &AppState, id: Uuid) -> AppResult<Vec<Attachment>> {
    Ok(sqlx::query_as("SELECT id, file_name, mime, size_bytes FROM expense_attachments WHERE order_id = $1 ORDER BY created_at, file_name")
        .bind(id)
        .fetch_all(&state.pool)
        .await?)
}

/// The order with its lines and supporting documents.
pub(crate) async fn full(state: &AppState, id: Uuid) -> AppResult<Value> {
    let o = fetch(state, id).await?;
    let mut v = json!(o);
    v["lines"] = json!(lines(state, id).await?);
    v["attachments"] = json!(attachments(state, id).await?);
    Ok(v)
}

/// « N° (or brouillon) — subject — total » for the journal.
fn describe(o: &Order) -> String {
    format!("{} — {} — {}", o.number.as_deref().unwrap_or("brouillon"), o.subject, journal::fcfa(o.total))
}

async fn trace_order(state: &AppState, me: &CurrentUser, client: &Client, kind: &str, id: Uuid, extra: &str) -> AppResult<()> {
    let o = fetch(state, id).await?;
    journal::trace(state, me, client, kind, format!("{}{extra}", describe(&o))).await;
    Ok(())
}

pub(crate) fn frozen() -> AppError {
    AppError::Conflict("Cet ordre de dépense est signé ou annulé : il ne change plus.".into())
}

/// Drafts and orders sent back by the DG can still change.
pub(crate) fn editable(o: &Order) -> bool {
    matches!(o.etat.as_str(), "brouillon" | "refuse")
}

#[derive(Deserialize)]
pub struct ListQuery {
    pub etat: Option<String>,
    pub year: Option<i32>,
    pub q: Option<String>,
}

pub async fn list(
    State(state): State<AppState>,
    me: CurrentUser,
    Query(q): Query<ListQuery>,
) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES_READ)?;
    let etat = q.etat.filter(|e| !e.is_empty() && e != "tous");
    let search =
        q.q.as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{}%", s.replace(['%', '_', '\\'], "")));
    let rows: Vec<Order> = sqlx::query_as(select!(
        "WHERE ($1::text IS NULL OR (CASE WHEN o.status = 'envoye' THEN
                    CASE s.status WHEN 'signe' THEN 'a_payer' WHEN 'refuse' THEN 'refuse' ELSE 'au_parapheur' END
                  ELSE o.status END) = $1)
           AND ($2::int IS NULL OR EXTRACT(year FROM coalesce(o.numbered_on, o.created_at::date))::int = $2)
           AND ($3::text IS NULL OR o.subject ILIKE $3 OR o.beneficiary ILIKE $3 OR o.number ILIKE $3
                OR EXISTS (SELECT 1 FROM expense_lines l WHERE l.order_id = o.id AND l.label ILIKE $3))
         ORDER BY o.urgent DESC, coalesce(o.numbered_on, o.created_at::date) DESC, o.created_at DESC
         LIMIT 500"
    ))
    .bind(etat)
    .bind(q.year)
    .bind(search)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(json!({ "orders": rows })))
}

pub async fn get(
    State(state): State<AppState>,
    me: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES_READ)?;
    Ok(Json(json!({ "order": full(&state, id).await? })))
}

#[derive(Deserialize)]
pub struct LineInput {
    pub label: String,
    pub structure_id: Uuid,
    pub category_id: Uuid,
    pub amount: i64,
}

#[derive(Deserialize)]
pub struct OrderInput {
    pub subject: String,
    pub beneficiary: String,
    pub payment_mode: String,
    pub advanced_by: Option<Uuid>,
    #[serde(default)]
    pub urgent: bool,
    #[serde(default)]
    pub lines: Vec<LineInput>,
}

struct Checked {
    subject: String,
    beneficiary: String,
    payment_mode: String,
    advanced_by: Option<Uuid>,
    urgent: bool,
    lines: Vec<(String, Uuid, Uuid, i64)>,
}

fn bad(msg: &str) -> AppError {
    AppError::BadRequest(msg.to_owned())
}

async fn checked(state: &AppState, i: OrderInput) -> AppResult<Checked> {
    let subject = req_text(i.subject, 200, "L'objet")?;
    let beneficiary = req_text(i.beneficiary, 200, "Le bénéficiaire")?;
    let payment_mode = one_of(&i.payment_mode, PAYMENT_MODES, "Mode de paiement")?;
    if let Some(u) = i.advanced_by {
        let found: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM users WHERE id = $1 AND is_active")
                .bind(u)
                .fetch_optional(&state.pool)
                .await?;
        found.ok_or_else(|| bad("Personne introuvable."))?;
    }
    if i.lines.is_empty() {
        return Err(bad("Ajoutez au moins une ligne."));
    }
    if i.lines.len() > MAX_LINES {
        return Err(bad("30 lignes au plus par ordre de dépense."));
    }
    let mut lines = Vec::with_capacity(i.lines.len());
    for l in i.lines {
        let label = req_text(l.label, 200, "Le libellé")?;
        if !(1..=MAX_AMOUNT).contains(&l.amount) {
            return Err(bad("Montant invalide."));
        }
        let s: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM expense_structures WHERE id = $1 AND active)",
        )
        .bind(l.structure_id)
        .fetch_one(&state.pool)
        .await?;
        if !s {
            return Err(bad("Structure inconnue ou désactivée."));
        }
        let c: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM expense_categories WHERE id = $1 AND active)",
        )
        .bind(l.category_id)
        .fetch_one(&state.pool)
        .await?;
        if !c {
            return Err(bad("Catégorie inconnue ou désactivée."));
        }
        lines.push((label, l.structure_id, l.category_id, l.amount));
    }
    // The amount in words is only exact up to MAX_AMOUNT: the total is capped too.
    if lines.iter().map(|l| l.3).sum::<i64>() > MAX_AMOUNT {
        return Err(bad(
            "Total trop élevé : 999 999 999 999 FCFA au plus par ordre de dépense.",
        ));
    }
    Ok(Checked {
        subject,
        beneficiary,
        payment_mode,
        advanced_by: i.advanced_by,
        urgent: i.urgent,
        lines,
    })
}

async fn write_lines(
    tx: &mut PgConnection,
    id: Uuid,
    lines: &[(String, Uuid, Uuid, i64)],
) -> AppResult<()> {
    sqlx::query("DELETE FROM expense_lines WHERE order_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for (n, (label, structure, category, amount)) in lines.iter().enumerate() {
        sqlx::query(
            "INSERT INTO expense_lines (id, order_id, position, label, structure_id, category_id, amount) VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(Uuid::new_v4())
        .bind(id)
        .bind(n as i32 + 1)
        .bind(label)
        .bind(structure)
        .bind(category)
        .bind(amount)
        .execute(&mut *tx)
        .await?;
    }
    Ok(())
}

pub async fn create(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Json(input): Json<OrderInput>,
) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, ROLES_WRITE)?;
    let c = checked(&state, input).await?;
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO expense_orders (id, subject, beneficiary, payment_mode, advanced_by, urgent, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7)",
    )
    .bind(id)
    .bind(&c.subject)
    .bind(&c.beneficiary)
    .bind(&c.payment_mode)
    .bind(c.advanced_by)
    .bind(c.urgent)
    .bind(me.id)
    .execute(&mut *tx)
    .await?;
    write_lines(&mut tx, id, &c.lines).await?;
    tx.commit().await?;
    trace_order(&state, &me, &client, "expense_created", id, "").await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "order": full(&state, id).await? })),
    ))
}

pub async fn update(
    State(state): State<AppState>,
    me: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<OrderInput>,
) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES_WRITE)?;
    let current = fetch(&state, id).await?;
    if !editable(&current) {
        return Err(frozen());
    }
    let c = checked(&state, input).await?;
    let mut tx = state.pool.begin().await?;
    // Same state as read above (a signature in between freezes the order).
    let done = sqlx::query(
        "UPDATE expense_orders o SET subject = $2, beneficiary = $3, payment_mode = $4, advanced_by = $5, urgent = $6, updated_by = $7, updated_at = now()
         WHERE o.id = $1 AND (o.status = 'brouillon'
               OR (o.status = 'envoye' AND EXISTS (SELECT 1 FROM signature_requests s WHERE s.id = o.signature_request_id AND s.status = 'refuse')))",
    )
    .bind(id)
    .bind(&c.subject)
    .bind(&c.beneficiary)
    .bind(&c.payment_mode)
    .bind(c.advanced_by)
    .bind(c.urgent)
    .bind(me.id)
    .execute(&mut *tx)
    .await?;
    if done.rows_affected() == 0 {
        return Err(frozen());
    }
    write_lines(&mut tx, id, &c.lines).await?;
    tx.commit().await?;
    Ok(Json(json!({ "order": full(&state, id).await? })))
}

pub async fn delete(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    require_roles(&me, ROLES_WRITE)?;
    let before = fetch(&state, id).await?;
    let files: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM expense_attachments WHERE order_id = $1")
            .bind(id)
            .fetch_all(&state.pool)
            .await?;
    let done = sqlx::query("DELETE FROM expense_orders WHERE id = $1 AND status = 'brouillon'")
        .bind(id)
        .execute(&state.pool)
        .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict(
            "Seul un brouillon se supprime. Un ordre numéroté s'annule, avec un motif.".into(),
        ));
    }
    for f in files {
        let _ = tokio::fs::remove_file(super::attachments_dir(&state).join(f.to_string())).await;
    }
    journal::trace(&state, &me, &client, "expense_deleted", describe(&before)).await;
    Ok(StatusCode::NO_CONTENT)
}

/// The PDF: numbered once sent, « BROUILLON » before. Printed by whoever prepared the order.
pub(crate) async fn render(state: &AppState, o: &Order) -> AppResult<Vec<u8>> {
    let company = settings::load(state).await?;
    let lines: Vec<(String, String, i64)> = lines(state, o.id)
        .await?
        .into_iter()
        .map(|l| (l.label, l.structure, l.amount))
        .collect();
    let files: Vec<String> = attachments(state, o.id)
        .await?
        .into_iter()
        .map(|a| a.file_name)
        .collect();
    let o = o.clone();
    let date = o
        .numbered_on
        .unwrap_or_else(|| leaves::today(&state.config));
    let bytes = tokio::task::spawn_blocking(move || {
        super::pdf::render(&super::pdf::OrderPdf {
            number: o.number.as_deref(),
            date,
            subject: &o.subject,
            beneficiary: &o.beneficiary,
            payment_mode: &o.payment_mode,
            advanced_by: o.advanced_by_name.as_deref(),
            lines: &lines,
            total: o.total,
            attachments: &files,
            prepared_by: o.created_by_name.as_deref().unwrap_or(""),
            company: &company,
        })
    })
    .await
    .map_err(anyhow::Error::from)??;
    Ok(bytes)
}

pub(crate) fn file_name(o: &Order) -> String {
    match &o.number {
        Some(n) => format!("OD-{}.pdf", n.replace('/', "-")),
        None => "OD-brouillon.pdf".into(),
    }
}

pub async fn pdf(
    State(state): State<AppState>,
    me: CurrentUser,
    Path(id): Path<Uuid>,
) -> AppResult<Response> {
    require_roles(&me, ROLES_READ)?;
    let o = fetch(&state, id).await?;
    let bytes = render(&state, &o).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!("inline; filename=\"{}\"", file_name(&o)),
            ),
            (header::CACHE_CONTROL, "private, no-store".to_owned()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        ],
        bytes,
    )
        .into_response())
}

#[derive(Deserialize, Default)]
pub struct ToSign {
    pub urgent: Option<bool>,
    pub note: Option<String>,
}

pub(crate) fn sign_title(number: &str, subject: &str) -> String {
    format!("Ordre de dépense {number} — {subject}")
}

/// The draft takes the next number of the year and goes to the DG's signature. If the
/// parapheur refuses it (no active DG, unreadable PDF), the number is not used.
pub async fn send(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(body): Json<ToSign>,
) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, ROLES_WRITE)?;
    let note = opt_text(body.note, 2000, "La note")?;
    let initials: Option<String> = sqlx::query_scalar("SELECT initials FROM users WHERE id = $1")
        .bind(me.id)
        .fetch_one(&state.pool)
        .await?;
    let initials =
        initials.ok_or_else(|| bad("Demandez à l'administrateur de renseigner vos initiales."))?;
    let mut o = fetch(&state, id).await?;
    if o.status != "brouillon" {
        return Err(AppError::Conflict(
            "Cet ordre de dépense est déjà au parapheur.".into(),
        ));
    }
    let today = leaves::today(&state.config);
    let mut tx = state.pool.begin().await?;
    // The counter row stays locked until the commit: numbers are given one at a time.
    let n: i32 = sqlx::query_scalar(
        "INSERT INTO expense_counters (year, n) VALUES ($1, 1)
         ON CONFLICT (year) DO UPDATE SET n = expense_counters.n + 1 RETURNING n",
    )
    .bind(today.year())
    .fetch_one(&mut *tx)
    .await?;
    let number = format!(
        "{}/{:02}/{n:03}/CIACEMS/{initials}",
        today.year(),
        today.month() as u8
    );
    let done = sqlx::query(
        "UPDATE expense_orders SET status = 'envoye', number = $2, numbered_on = $3, updated_by = $4, updated_at = now()
         WHERE id = $1 AND status = 'brouillon'",
    )
    .bind(id)
    .bind(&number)
    .bind(today)
    .bind(me.id)
    .execute(&mut *tx)
    .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict(
            "Cet ordre de dépense est déjà au parapheur.".into(),
        ));
    }
    o.number = Some(number.clone());
    o.numbered_on = Some(today);
    let bytes = render(&state, &o).await?;
    let request = signatures::submit_generated(
        &state,
        &me,
        &client,
        signatures::Generated {
            bytes,
            file_name: file_name(&o),
            title: sign_title(&number, &o.subject),
            note,
            category: "administratif",
            urgent: body.urgent.unwrap_or(o.urgent),
            signer_id: None,
        },
    )
    .await?;
    // The request is already in the parapheur: if the order cannot be linked to it,
    // it is withdrawn, or its number would be given again with a live PDF bearing it.
    let linked = async {
        sqlx::query("UPDATE expense_orders SET signature_request_id = $2 WHERE id = $1")
            .bind(id)
            .bind(request.id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await
    }
    .await;
    if let Err(e) = linked {
        let _ = signatures::withdraw(&state, &me, &client, request.id).await;
        return Err(e.into());
    }
    trace_order(&state, &me, &client, "expense_sent", id, "").await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "order": full(&state, id).await? })),
    ))
}

#[derive(Deserialize, Default)]
pub struct Resend {
    pub note: Option<String>,
}

/// After a refusal: the corrected order goes back to the DG, same number.
pub async fn resend(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(body): Json<Resend>,
) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES_WRITE)?;
    let o = fetch(&state, id).await?;
    let (Some(request), "refuse") = (o.signature_request_id, o.etat.as_str()) else {
        return Err(AppError::Conflict(
            "Seul un ordre refusé par le DG se renvoie.".into(),
        ));
    };
    let note = opt_text(body.note, 2000, "La note")?;
    let bytes = render(&state, &o).await?;
    signatures::resubmit_generated(
        &state,
        &me,
        &client,
        signatures::Regenerated {
            request_id: request,
            bytes,
            file_name: file_name(&o),
            title: sign_title(o.number.as_deref().unwrap_or_default(), &o.subject),
            urgent: o.urgent,
            note,
        },
    )
    .await?;
    sqlx::query("UPDATE expense_orders SET updated_by = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(me.id)
        .execute(&state.pool)
        .await?;
    trace_order(&state, &me, &client, "expense_resent", id, "").await?;
    Ok(Json(json!({ "order": full(&state, id).await? })))
}

#[derive(Deserialize)]
pub struct CancelBody {
    #[serde(default)]
    pub reason: String,
}

/// A numbered order is cancelled, never deleted: it keeps its number. If it was signed, the
/// signed copy in Documents says so.
pub async fn cancel(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(body): Json<CancelBody>,
) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES_WRITE)?;
    let reason = opt_text(Some(body.reason), 500, "Le motif")?
        .ok_or_else(|| bad("Indiquez le motif de l'annulation."))?;
    let o = fetch(&state, id).await?;
    match (o.etat.as_str(), o.signature_request_id) {
        ("au_parapheur" | "refuse", Some(request)) => {
            signatures::withdraw(&state, &me, &client, request).await?
        }
        ("a_payer", _) => {
            if let Some(doc) = o.signed_document_id {
                let note = format!(
                    "Ordre de dépense annulé le {} : {reason}",
                    leaves::requests::fr_date(leaves::today(&state.config))
                );
                sqlx::query(
                    "UPDATE documents SET title = left('ANNULÉ — ' || title, 200), description = concat_ws(E'\\n', description, $2::text), updated_at = now()
                     WHERE id = $1 AND title NOT LIKE 'ANNULÉ — %'",
                )
                .bind(doc)
                .bind(&note)
                .execute(&state.pool)
                .await?;
            }
        }
        ("brouillon", _) => {
            return Err(AppError::Conflict(
                "Un brouillon se supprime : il n'a pas encore de numéro.".into(),
            ));
        }
        _ => {
            return Err(AppError::Conflict(
                "Cet ordre de dépense est déjà payé ou annulé.".into(),
            ));
        }
    }
    let done = sqlx::query(
        "UPDATE expense_orders SET status = 'annule', cancel_reason = $2, cancelled_at = now(), cancelled_by = $3, updated_by = $3, updated_at = now()
         WHERE id = $1 AND status = 'envoye'",
    )
    .bind(id)
    .bind(&reason)
    .bind(me.id)
    .execute(&state.pool)
    .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::Conflict(
            "Cet ordre de dépense vient de changer : rechargez la page.".into(),
        ));
    }
    trace_order(&state, &me, &client, "expense_cancelled", id, &format!(" ; motif : {reason}")).await?;
    Ok(Json(json!({ "order": full(&state, id).await? })))
}
