//! Quotes, invoices and credit notes: drafts, issue (number, frozen copy), status, payments,
//! FNE reference typed by hand, history.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, Postgres, Transaction};
use time::{Date, Duration, OffsetDateTime};
use uuid::Uuid;

use super::{ROLES, money, settings};
use crate::{
    auth::CurrentUser,
    error::{AppError, AppResult},
    journal,
    modules::{leaves::today, one_of, opt_text, req_text, require_roles},
    security::client::Client,
    state::AppState,
    users::Role,
};

const MAX_LINES: usize = 200;
const METHODS: &[&str] = &["virement", "cheque", "especes", "mobile_money", "autre"];

/// « N° (or brouillon) — client — total TTC » for the journal.
async fn describe(state: &AppState, id: Uuid) -> AppResult<String> {
    let (number, client, ttc): (Option<String>, Option<String>, i64) = sqlx::query_as(
        "SELECT d.number, c.name, d.total_ttc FROM sales_documents d LEFT JOIN clients c ON c.id = d.client_id WHERE d.id = $1",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(format!("{} — {} — {}", number.as_deref().unwrap_or("brouillon"), client.unwrap_or_default(), journal::fcfa(ttc)))
}

async fn trace_sale(state: &AppState, me: &CurrentUser, client: &Client, kind: &str, id: Uuid, extra: &str) -> AppResult<()> {
    let detail = format!("{}{extra}", describe(state, id).await?);
    journal::trace(state, me, client, kind, detail).await;
    Ok(())
}

fn status_label(s: &str) -> &str {
    match s {
        "emis" => "émis",
        "accepte" => "accepté",
        "refuse" => "refusé",
        other => other,
    }
}

fn rfc(t: OffsetDateTime) -> String {
    t.format(&time::format_description::well_known::Rfc3339).unwrap_or_default()
}

// ---------------------------------------------------------------- input

#[derive(Deserialize)]
pub struct LineInput {
    pub description: String,
    /// Hundredths: 150 = 1,5.
    pub quantity: i64,
    pub unit: Option<String>,
    pub unit_price: i64,
    #[serde(default)]
    pub discount_pct: i16,
    pub tva_rate: i16,
}

#[derive(Deserialize)]
pub struct DocInput {
    pub kind: Option<String>,
    pub client_id: Uuid,
    pub project_id: Option<Uuid>,
    pub subject: Option<String>,
    pub issue_date: Option<Date>,
    pub due_date: Option<Date>,
    pub terms: Option<String>,
    pub notes: Option<String>,
    pub lines: Vec<LineInput>,
}

struct CleanLine {
    description: String,
    quantity: i64,
    unit: Option<String>,
    unit_price: i64,
    discount_pct: i16,
    tva_rate: i16,
    total_ht: i64,
}

fn clean_lines(lines: Vec<LineInput>) -> AppResult<Vec<CleanLine>> {
    if lines.is_empty() {
        return Err(AppError::BadRequest("Ajoutez au moins une ligne.".into()));
    }
    if lines.len() > MAX_LINES {
        return Err(AppError::BadRequest(format!("{MAX_LINES} lignes au plus.")));
    }
    lines
        .into_iter()
        .enumerate()
        .map(|(i, l)| {
            let n = i + 1;
            let description = req_text(l.description, 1000, &format!("La désignation (ligne {n})"))?;
            if !(1..=100_000_000).contains(&l.quantity) {
                return Err(AppError::BadRequest(format!("Quantité invalide (ligne {n}).")));
            }
            if !(0..=1_000_000_000_000).contains(&l.unit_price) {
                return Err(AppError::BadRequest(format!("Prix unitaire invalide (ligne {n}).")));
            }
            if !(0..=100).contains(&l.discount_pct) {
                return Err(AppError::BadRequest(format!("Remise invalide (ligne {n}) : de 0 à 100 %.")));
            }
            if !money::TVA_RATES.contains(&l.tva_rate) {
                return Err(AppError::BadRequest(format!("Taux de TVA invalide (ligne {n}) : 18, 9 ou 0 %.")));
            }
            Ok(CleanLine {
                description,
                unit: opt_text(l.unit, 20, &format!("L'unité (ligne {n})"))?,
                total_ht: money::line_ht(l.quantity, l.unit_price, l.discount_pct),
                quantity: l.quantity,
                unit_price: l.unit_price,
                discount_pct: l.discount_pct,
                tva_rate: l.tva_rate,
            })
        })
        .collect()
}

// ---------------------------------------------------------------- reading

#[derive(Serialize, FromRow, Clone)]
pub struct Line {
    pub id: Uuid,
    pub position: i32,
    pub description: String,
    pub quantity: i64,
    pub unit: Option<String>,
    pub unit_price: i64,
    pub discount_pct: i16,
    pub tva_rate: i16,
    pub total_ht: i64,
}

#[derive(FromRow, Clone)]
pub struct Row {
    pub id: Uuid,
    pub kind: String,
    pub number: Option<String>,
    pub status: String,
    pub client_id: Uuid,
    pub project_id: Option<Uuid>,
    pub source_id: Option<Uuid>,
    pub subject: Option<String>,
    pub issue_date: Option<Date>,
    pub due_date: Option<Date>,
    pub terms: Option<String>,
    pub notes: Option<String>,
    pub client_snapshot: Option<String>,
    pub company_snapshot: Option<String>,
    pub total_ht: i64,
    pub total_tva: i64,
    pub total_ttc: i64,
    pub fne_reference: Option<String>,
    pub created_at: OffsetDateTime,
    pub paid: i64,
    pub credited: i64,
    pub client_name: String,
    pub source_number: Option<String>,
    pub project_name: Option<String>,
}

macro_rules! row_select {
    ($tail:literal) => {
        concat!(
            "SELECT d.id, d.kind, d.number, d.status, d.client_id, d.project_id, d.source_id, d.subject, d.issue_date, d.due_date,
                    d.terms, d.notes, d.client_snapshot, d.company_snapshot, d.total_ht, d.total_tva, d.total_ttc, d.fne_reference,
                    d.created_at, b.paid, b.credited, c.name AS client_name, s.number AS source_number, p.name AS project_name
             FROM sales_documents d
             JOIN sales_balances b ON b.id = d.id
             JOIN clients c ON c.id = d.client_id
             LEFT JOIN sales_documents s ON s.id = d.source_id
             LEFT JOIN projects p ON p.id = d.project_id",
            $tail
        )
    };
}

impl Row {
    fn is_issued_invoice(&self) -> bool {
        self.kind == "facture" && self.status == "emis"
    }
    /// What the client still owes on an issued invoice.
    pub fn remaining(&self) -> Option<i64> {
        self.is_issued_invoice().then(|| self.total_ttc - self.paid - self.credited)
    }
    pub fn payment_status(&self) -> Option<&'static str> {
        let remaining = self.remaining()?;
        Some(if self.credited >= self.total_ttc && self.total_ttc > 0 {
            "annulee"
        } else if remaining <= 0 {
            "payee"
        } else if self.paid + self.credited > 0 {
            "partielle"
        } else {
            "non_payee"
        })
    }
    pub fn fne_status(&self) -> Option<&'static str> {
        (self.kind != "devis" && self.status == "emis").then(|| if self.fne_reference.is_some() { "certifiee" } else { "a_certifier" })
    }
    pub fn overdue(&self, today: Date) -> bool {
        self.remaining().is_some_and(|r| r > 0) && self.due_date.is_some_and(|d| d < today)
    }
    pub fn expired(&self, today: Date) -> bool {
        self.kind == "devis" && self.status == "emis" && self.due_date.is_some_and(|d| d < today)
    }

    fn summary(&self, today: Date) -> Value {
        json!({
            "id": self.id,
            "kind": self.kind,
            "number": self.number,
            "status": self.status,
            "client_id": self.client_id,
            "client_name": self.client_name,
            "subject": self.subject,
            "issue_date": self.issue_date,
            "due_date": self.due_date,
            "total_ht": self.total_ht,
            "total_ttc": self.total_ttc,
            "paid": self.paid,
            "credited": self.credited,
            "remaining": self.remaining(),
            "payment_status": self.payment_status(),
            "fne_status": self.fne_status(),
            "overdue": self.overdue(today),
            "expired": self.expired(today),
            "source_id": self.source_id,
            "source_number": self.source_number,
            "created_at": rfc(self.created_at),
        })
    }
}

/// The client as printed: the copy taken when issued, otherwise the live record.
#[derive(Serialize, Deserialize, FromRow, Clone, Default)]
pub struct ClientCopy {
    pub name: String,
    pub kind: String,
    pub contact_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub city: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
}

async fn live_client(state: &AppState, id: Uuid) -> AppResult<ClientCopy> {
    Ok(sqlx::query_as("SELECT name, kind, contact_name, email, phone, city, address, tax_id FROM clients WHERE id = $1")
        .bind(id)
        .fetch_one(&state.pool)
        .await?)
}

pub struct Full {
    pub row: Row,
    pub lines: Vec<Line>,
    pub client: ClientCopy,
    /// The company as printed: the copy taken when issued, otherwise today's settings.
    pub company: settings::Settings,
}

pub async fn load(state: &AppState, id: Uuid) -> AppResult<Full> {
    let row: Row = sqlx::query_as(row_select!(" WHERE d.id = $1")).bind(id).fetch_optional(&state.pool).await?.ok_or(AppError::NotFound)?;
    let lines: Vec<Line> = sqlx::query_as(
        "SELECT id, position, description, quantity, unit, unit_price, discount_pct, tva_rate, total_ht
         FROM sales_lines WHERE document_id = $1 ORDER BY position",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    let client = match row.client_snapshot.as_deref().and_then(|s| serde_json::from_str(s).ok()) {
        Some(c) => c,
        None => live_client(state, row.client_id).await?,
    };
    let company = match row.company_snapshot.as_deref().and_then(|s| serde_json::from_str(s).ok()) {
        Some(c) => c,
        None => settings::load(state).await?,
    };
    Ok(Full { row, lines, client, company })
}

pub fn totals(lines: &[Line]) -> money::Totals {
    money::totals(&lines.iter().map(|l| (l.total_ht, l.tva_rate)).collect::<Vec<_>>())
}

// ---------------------------------------------------------------- list

#[derive(Deserialize)]
pub struct ListQuery {
    pub kind: Option<String>,
    pub status: Option<String>,
    pub client_id: Option<Uuid>,
    pub year: Option<i32>,
    pub q: Option<String>,
}

pub async fn list(State(state): State<AppState>, me: CurrentUser, Query(f): Query<ListQuery>) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    let q = f.q.map(|q| q.trim().to_lowercase()).filter(|q| !q.is_empty()).map(|q| format!("%{}%", q.replace(['%', '_', '\\'], "")));
    let rows: Vec<Row> = sqlx::query_as(row_select!(
        " WHERE ($1::text IS NULL OR d.kind = $1)
            AND ($2::text IS NULL OR d.status = $2)
            AND ($3::uuid IS NULL OR d.client_id = $3)
            AND ($4::int IS NULL OR extract(year FROM coalesce(d.issue_date, d.created_at::date)) = $4)
            AND ($5::text IS NULL OR lower(coalesce(d.number, '') || ' ' || coalesce(d.subject, '') || ' ' || c.name) LIKE $5)
          ORDER BY d.status = 'brouillon' DESC, d.issue_date DESC NULLS LAST, d.number DESC NULLS LAST, d.created_at DESC
          LIMIT 1000"
    ))
    .bind(f.kind)
    .bind(f.status)
    .bind(f.client_id)
    .bind(f.year)
    .bind(q)
    .fetch_all(&state.pool)
    .await?;
    let today = today(&state.config);
    Ok(Json(json!({ "documents": rows.iter().map(|r| r.summary(today)).collect::<Vec<_>>() })))
}

// ---------------------------------------------------------------- one document

/// id, date, amount, method, note, recorded by.
type PaymentRow = (Uuid, Date, i64, String, Option<String>, Option<String>);

pub async fn get(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    let full = load(&state, id).await?;
    let today = today(&state.config);
    let mut doc = full.row.summary(today);
    let r = &full.row;
    doc["project_id"] = json!(r.project_id);
    doc["project_name"] = json!(r.project_name);
    doc["total_tva"] = json!(r.total_tva);
    doc["terms"] = json!(r.terms);
    doc["notes"] = json!(r.notes);
    doc["fne_reference"] = json!(r.fne_reference);
    doc["client"] = json!(full.client);
    doc["company"] = json!(full.company);

    let payments: Vec<PaymentRow> = sqlx::query_as(
        "SELECT p.id, p.paid_on, p.amount, p.method, p.note, u.full_name
         FROM sales_payments p LEFT JOIN users u ON u.id = p.created_by WHERE p.document_id = $1 ORDER BY p.paid_on, p.created_at",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    let events: Vec<(String, Option<String>, OffsetDateTime, Option<String>)> = sqlx::query_as(
        "SELECT e.action, e.detail, e.at, u.full_name FROM sales_events e LEFT JOIN users u ON u.id = e.actor_id
         WHERE e.document_id = $1 ORDER BY e.at, e.id",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    let derived: Vec<Row> = sqlx::query_as(row_select!(" WHERE d.source_id = $1 ORDER BY d.created_at")).bind(id).fetch_all(&state.pool).await?;

    Ok(Json(json!({
        "document": doc,
        "lines": full.lines,
        "totals": totals(&full.lines),
        "amount_in_words": money::in_words(r.total_ttc),
        "payments": payments.iter().map(|(id, on, amount, method, note, by)| json!({
            "id": id, "paid_on": on, "amount": amount, "method": method, "note": note, "by": by
        })).collect::<Vec<_>>(),
        "events": events.iter().map(|(action, detail, at, by)| json!({
            "action": action, "detail": detail, "at": rfc(*at), "by": by
        })).collect::<Vec<_>>(),
        "credit_notes": derived.iter().filter(|d| d.kind == "avoir").map(|d| d.summary(today)).collect::<Vec<_>>(),
        "invoices": derived.iter().filter(|d| d.kind == "facture").map(|d| d.summary(today)).collect::<Vec<_>>(),
    })))
}

// ---------------------------------------------------------------- writing

async fn event(tx: &mut Transaction<'_, Postgres>, id: Uuid, actor: Uuid, action: &str, detail: Option<String>) -> AppResult<()> {
    sqlx::query("INSERT INTO sales_events (document_id, actor_id, action, detail) VALUES ($1, $2, $3, $4)")
        .bind(id)
        .bind(actor)
        .bind(action)
        .bind(detail)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn write_lines(tx: &mut Transaction<'_, Postgres>, id: Uuid, lines: &[CleanLine]) -> AppResult<money::Totals> {
    sqlx::query("DELETE FROM sales_lines WHERE document_id = $1").bind(id).execute(&mut **tx).await?;
    for (i, l) in lines.iter().enumerate() {
        sqlx::query(
            "INSERT INTO sales_lines (id, document_id, position, description, quantity, unit, unit_price, discount_pct, tva_rate, total_ht)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(Uuid::new_v4())
        .bind(id)
        .bind(i as i32)
        .bind(&l.description)
        .bind(l.quantity)
        .bind(&l.unit)
        .bind(l.unit_price)
        .bind(l.discount_pct)
        .bind(l.tva_rate)
        .bind(l.total_ht)
        .execute(&mut **tx)
        .await?;
    }
    let t = money::totals(&lines.iter().map(|l| (l.total_ht, l.tva_rate)).collect::<Vec<_>>());
    sqlx::query("UPDATE sales_documents SET total_ht = $2, total_tva = $3, total_ttc = $4, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(t.ht)
        .bind(t.tva)
        .bind(t.ttc)
        .execute(&mut **tx)
        .await?;
    Ok(t)
}

async fn check_refs(state: &AppState, client_id: Uuid, project_id: Option<Uuid>) -> AppResult<()> {
    let client: Option<bool> = sqlx::query_scalar("SELECT is_archived FROM clients WHERE id = $1").bind(client_id).fetch_optional(&state.pool).await?;
    match client {
        None => return Err(AppError::BadRequest("Client introuvable.".into())),
        Some(true) => return Err(AppError::BadRequest("Ce client est archivé.".into())),
        Some(false) => {}
    }
    if let Some(p) = project_id {
        let ok: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM projects WHERE id = $1)").bind(p).fetch_one(&state.pool).await?;
        if !ok {
            return Err(AppError::BadRequest("Projet introuvable.".into()));
        }
    }
    Ok(())
}

pub async fn create(State(state): State<AppState>, me: CurrentUser, Json(input): Json<DocInput>) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, ROLES)?;
    let kind = one_of(input.kind.as_deref().unwrap_or(""), &["devis", "facture"], "Type de pièce")?;
    let lines = clean_lines(input.lines)?;
    check_refs(&state, input.client_id, input.project_id).await?;
    let defaults = settings::load(&state).await?;
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO sales_documents (id, kind, client_id, project_id, subject, issue_date, due_date, terms, notes, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(id)
    .bind(&kind)
    .bind(input.client_id)
    .bind(input.project_id)
    .bind(opt_text(input.subject, 300, "L'objet")?)
    .bind(input.issue_date)
    .bind(input.due_date)
    .bind(opt_text(input.terms, 4000, "Les conditions")?.or(defaults.default_terms))
    .bind(opt_text(input.notes, 4000, "Les mentions")?.or(defaults.default_notes))
    .bind(me.id)
    .execute(&mut *tx)
    .await?;
    write_lines(&mut tx, id, &lines).await?;
    event(&mut tx, id, me.id, "creee", None).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}

/// Locks a document for a change; 404 when it does not exist.
async fn lock(tx: &mut Transaction<'_, Postgres>, id: Uuid) -> AppResult<(String, String, i64, Option<Uuid>)> {
    sqlx::query_as("SELECT kind, status, total_ttc, source_id FROM sales_documents WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(AppError::NotFound)
}

fn frozen() -> AppError {
    AppError::Conflict("Cette pièce est émise : elle ne se modifie plus.".into())
}

pub async fn update(State(state): State<AppState>, me: CurrentUser, Path(id): Path<Uuid>, Json(input): Json<DocInput>) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    let lines = clean_lines(input.lines)?;
    check_refs(&state, input.client_id, input.project_id).await?;
    let mut tx = state.pool.begin().await?;
    let (_, status, _, _) = lock(&mut tx, id).await?;
    if status != "brouillon" {
        return Err(frozen());
    }
    sqlx::query(
        // A credit note stays on the client of its invoice.
        "UPDATE sales_documents SET client_id = CASE WHEN kind = 'avoir' THEN client_id ELSE $2 END, project_id = $3, subject = $4, issue_date = $5, due_date = $6, terms = $7, notes = $8
         WHERE id = $1",
    )
    .bind(id)
    .bind(input.client_id)
    .bind(input.project_id)
    .bind(opt_text(input.subject, 300, "L'objet")?)
    .bind(input.issue_date)
    .bind(input.due_date)
    .bind(opt_text(input.terms, 4000, "Les conditions")?)
    .bind(opt_text(input.notes, 4000, "Les mentions")?)
    .execute(&mut *tx)
    .await?;
    let t = write_lines(&mut tx, id, &lines).await?;
    event(&mut tx, id, me.id, "modifiee", None).await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id, "total_ttc": t.ttc })))
}

pub async fn delete(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    require_roles(&me, ROLES)?;
    let before = describe(&state, id).await?;
    let mut tx = state.pool.begin().await?;
    let (_, status, _, _) = lock(&mut tx, id).await?;
    if status != "brouillon" {
        return Err(AppError::Conflict("Une pièce émise ne se supprime pas. Pour annuler une facture, émettez un avoir.".into()));
    }
    sqlx::query("DELETE FROM sales_documents WHERE id = $1").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    journal::trace(&state, &me, &client, "sale_deleted", before).await;
    Ok(StatusCode::NO_CONTENT)
}

/// Invoices and credit notes commit the company towards the tax administration: the DG issues them.
fn may_issue(me: &CurrentUser, kind: &str) -> bool {
    match kind {
        "devis" => ROLES.iter().any(|r| me.role() == Some(*r)),
        _ => me.role() == Some(Role::Direction),
    }
}

pub async fn issue(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    let company = settings::load(&state).await?;
    let mut tx = state.pool.begin().await?;
    let (kind, status, ttc, source) = lock(&mut tx, id).await?;
    if !may_issue(&me, &kind) {
        return Err(AppError::Forbidden);
    }
    if status != "brouillon" {
        return Err(AppError::Conflict("Cette pièce est déjà émise.".into()));
    }
    if kind == "avoir" {
        let source = source.ok_or(AppError::NotFound)?;
        // The invoice is locked too: two credit notes cannot both pass this check.
        let (_, inv_status, inv_ttc, _) = lock(&mut tx, source).await?;
        let credited: i64 = sqlx::query_scalar("SELECT credited FROM sales_balances WHERE id = $1").bind(source).fetch_one(&mut *tx).await?;
        if inv_status != "emis" {
            return Err(AppError::Conflict("La facture d'origine n'est pas émise.".into()));
        }
        if ttc > inv_ttc - credited {
            return Err(AppError::BadRequest(format!(
                "L'avoir dépasse ce qui reste de la facture ({} FCFA).",
                money::group(inv_ttc - credited).replace('\u{202f}', " ")
            )));
        }
        if ttc <= 0 {
            return Err(AppError::BadRequest("Un avoir à zéro ne s'émet pas.".into()));
        }
    }
    let (issue_date, due_date, client_id): (Option<Date>, Option<Date>, Uuid) =
        sqlx::query_as("SELECT issue_date, due_date, client_id FROM sales_documents WHERE id = $1").bind(id).fetch_one(&mut *tx).await?;
    let issue_date = issue_date.unwrap_or_else(|| today(&state.config));
    let due_date = match kind.as_str() {
        "avoir" => None,
        "devis" => Some(due_date.unwrap_or(issue_date + Duration::days(company.quote_validity_days.into()))),
        _ => Some(due_date.unwrap_or(issue_date + Duration::days(company.payment_days.into()))),
    };
    let prefix = match kind.as_str() {
        "devis" => "DEV",
        "facture" => "FAC",
        _ => "AV",
    };
    let year = issue_date.year();
    // The counter row stays locked until commit: no two documents get the same number, and a
    // failed issue gives its number back (no hole).
    let n: i32 = sqlx::query_scalar(
        "INSERT INTO sales_counters (kind, year, last) VALUES ($1, $2, 1)
         ON CONFLICT (kind, year) DO UPDATE SET last = sales_counters.last + 1 RETURNING last",
    )
    .bind(&kind)
    .bind(year)
    .fetch_one(&mut *tx)
    .await?;
    let number = format!("{prefix}-{year}-{n:04}");
    let customer = live_client(&state, client_id).await?;
    sqlx::query(
        "UPDATE sales_documents SET status = 'emis', number = $2, issue_date = $3, due_date = $4, client_snapshot = $5,
                company_snapshot = $6, issued_by = $7, issued_at = now(), updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(&number)
    .bind(issue_date)
    .bind(due_date)
    .bind(serde_json::to_string(&customer).map_err(anyhow::Error::from)?)
    .bind(serde_json::to_string(&company).map_err(anyhow::Error::from)?)
    .bind(me.id)
    .execute(&mut *tx)
    .await?;
    event(&mut tx, id, me.id, "emise", Some(number.clone())).await?;
    tx.commit().await?;
    trace_sale(&state, &me, &client, "sale_issued", id, "").await?;
    Ok(Json(json!({ "number": number })))
}

#[derive(Deserialize)]
pub struct StatusBody {
    pub status: String,
}

/// Quotes: accepted, refused, or back to « sent ».
pub async fn set_status(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(b): Json<StatusBody>,
) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    let status = one_of(&b.status, &["emis", "accepte", "refuse"], "Statut")?;
    let mut tx = state.pool.begin().await?;
    let (kind, current, _, _) = lock(&mut tx, id).await?;
    if kind != "devis" || current == "brouillon" {
        return Err(AppError::Conflict("Seul un devis émis change de statut.".into()));
    }
    sqlx::query("UPDATE sales_documents SET status = $2, updated_at = now() WHERE id = $1").bind(id).bind(&status).execute(&mut *tx).await?;
    event(&mut tx, id, me.id, &format!("statut_{status}"), None).await?;
    tx.commit().await?;
    let extra = format!(" ; statut : {} → {}", status_label(&current), status_label(&status));
    trace_sale(&state, &me, &client, "sale_status_changed", id, &extra).await?;
    Ok(Json(json!({ "status": status })))
}

/// Copies a document into a new draft of another kind (quote → invoice, invoice → credit note).
async fn derive(state: &AppState, me: &CurrentUser, source: Uuid, kind: &str, subject: Option<String>) -> AppResult<Uuid> {
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO sales_documents (id, kind, client_id, project_id, source_id, subject, terms, notes, created_by)
         SELECT $2, $3, client_id, project_id, id, coalesce($4, subject), terms, notes, $5 FROM sales_documents WHERE id = $1",
    )
    .bind(source)
    .bind(id)
    .bind(kind)
    .bind(subject)
    .bind(me.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO sales_lines (id, document_id, position, description, quantity, unit, unit_price, discount_pct, tva_rate, total_ht)
         SELECT gen_random_uuid(), $2, position, description, quantity, unit, unit_price, discount_pct, tva_rate, total_ht
         FROM sales_lines WHERE document_id = $1",
    )
    .bind(source)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE sales_documents d SET total_ht = s.total_ht, total_tva = s.total_tva, total_ttc = s.total_ttc
         FROM sales_documents s WHERE d.id = $2 AND s.id = $1",
    )
    .bind(source)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    event(&mut tx, id, me.id, "creee", None).await?;
    tx.commit().await?;
    Ok(id)
}

pub async fn to_invoice(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, ROLES)?;
    let mut tx = state.pool.begin().await?;
    let (kind, status, _, _) = lock(&mut tx, id).await?;
    if kind != "devis" || !matches!(status.as_str(), "emis" | "accepte") {
        return Err(AppError::Conflict("Seul un devis émis, non refusé, se transforme en facture.".into()));
    }
    sqlx::query("UPDATE sales_documents SET status = 'accepte', updated_at = now() WHERE id = $1").bind(id).execute(&mut *tx).await?;
    event(&mut tx, id, me.id, "facturee", None).await?;
    tx.commit().await?;
    let new = derive(&state, &me, id, "facture", None).await?;
    trace_sale(&state, &me, &client, "sale_invoiced", id, " → nouvelle facture (brouillon)").await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": new }))))
}

pub async fn credit_note(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, ROLES)?;
    let (kind, status, number): (String, String, Option<String>) =
        sqlx::query_as("SELECT kind, status, number FROM sales_documents WHERE id = $1").bind(id).fetch_optional(&state.pool).await?.ok_or(AppError::NotFound)?;
    if kind != "facture" || status != "emis" {
        return Err(AppError::Conflict("Un avoir se fait sur une facture émise.".into()));
    }
    let new = derive(&state, &me, id, "avoir", Some(format!("Avoir sur la facture {}", number.unwrap_or_default()))).await?;
    trace_sale(&state, &me, &client, "sale_credit_note", id, " → avoir (brouillon)").await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": new }))))
}

// ---------------------------------------------------------------- payments and FNE

#[derive(Deserialize)]
pub struct PaymentBody {
    pub amount: i64,
    pub paid_on: Date,
    pub method: String,
    pub note: Option<String>,
}

pub async fn add_payment(
    State(state): State<AppState>,
    me: CurrentUser,
    client: Client,
    Path(id): Path<Uuid>,
    Json(b): Json<PaymentBody>,
) -> AppResult<(StatusCode, Json<Value>)> {
    require_roles(&me, ROLES)?;
    let method = one_of(&b.method, METHODS, "Mode de paiement")?;
    let note = opt_text(b.note, 300, "La note")?;
    let mut tx = state.pool.begin().await?;
    let (kind, status, ttc, _) = lock(&mut tx, id).await?;
    if kind != "facture" || status != "emis" {
        return Err(AppError::Conflict("Un paiement s'enregistre sur une facture émise.".into()));
    }
    let (paid, credited): (i64, i64) = sqlx::query_as("SELECT paid, credited FROM sales_balances WHERE id = $1").bind(id).fetch_one(&mut *tx).await?;
    let remaining = ttc - paid - credited;
    if b.amount <= 0 || b.amount > remaining {
        return Err(AppError::BadRequest(format!(
            "Montant invalide : il reste {} FCFA à payer.",
            money::group(remaining.max(0)).replace('\u{202f}', " ")
        )));
    }
    let pid = Uuid::new_v4();
    sqlx::query("INSERT INTO sales_payments (id, document_id, paid_on, amount, method, note, created_by) VALUES ($1, $2, $3, $4, $5, $6, $7)")
        .bind(pid)
        .bind(id)
        .bind(b.paid_on)
        .bind(b.amount)
        .bind(&method)
        .bind(note)
        .bind(me.id)
        .execute(&mut *tx)
        .await?;
    event(&mut tx, id, me.id, "paiement", Some(format!("{} FCFA ({method})", money::group(b.amount).replace('\u{202f}', " ")))).await?;
    tx.commit().await?;
    trace_sale(&state, &me, &client, "payment_added", id, &format!(" ; paiement : {} ({method})", journal::fcfa(b.amount))).await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": pid }))))
}

pub async fn delete_payment(State(state): State<AppState>, me: CurrentUser, client: Client, Path((id, pid)): Path<(Uuid, Uuid)>) -> AppResult<StatusCode> {
    require_roles(&me, ROLES)?;
    let mut tx = state.pool.begin().await?;
    lock(&mut tx, id).await?;
    let amount: i64 = sqlx::query_scalar("DELETE FROM sales_payments WHERE id = $1 AND document_id = $2 RETURNING amount")
        .bind(pid)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::NotFound)?;
    event(&mut tx, id, me.id, "paiement_supprime", Some(format!("{} FCFA", money::group(amount).replace('\u{202f}', " ")))).await?;
    tx.commit().await?;
    trace_sale(&state, &me, &client, "payment_deleted", id, &format!(" ; paiement retiré : {}", journal::fcfa(amount))).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct FneBody {
    pub reference: Option<String>,
}

/// The FNE certification is done outside the ERP for now: its reference is typed here.
pub async fn set_fne(State(state): State<AppState>, me: CurrentUser, client: Client, Path(id): Path<Uuid>, Json(b): Json<FneBody>) -> AppResult<StatusCode> {
    require_roles(&me, ROLES)?;
    let reference = opt_text(b.reference, 100, "La référence FNE")?;
    let mut tx = state.pool.begin().await?;
    let (kind, status, _, _) = lock(&mut tx, id).await?;
    if kind == "devis" || status != "emis" {
        return Err(AppError::Conflict("La référence FNE se saisit sur une facture ou un avoir émis.".into()));
    }
    sqlx::query("UPDATE sales_documents SET fne_reference = $2, fne_at = CASE WHEN $2::text IS NULL THEN NULL ELSE now() END WHERE id = $1")
        .bind(id)
        .bind(&reference)
        .execute(&mut *tx)
        .await?;
    let extra = match &reference {
        Some(r) => format!(" ; FNE : {r}"),
        None => " ; FNE retirée".to_owned(),
    };
    event(&mut tx, id, me.id, if reference.is_some() { "fne" } else { "fne_retiree" }, reference).await?;
    tx.commit().await?;
    trace_sale(&state, &me, &client, "sale_fne_set", id, &extra).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------- summary

pub async fn summary(State(state): State<AppState>, me: CurrentUser) -> AppResult<Json<Value>> {
    require_roles(&me, ROLES)?;
    let today = today(&state.config);
    let month_start = today.replace_day(1).map_err(anyhow::Error::from)?;
    let year_start = Date::from_ordinal_date(today.year(), 1).map_err(anyhow::Error::from)?;
    // Credit notes count against what is billed.
    let billed: (i64, i64) = sqlx::query_as(
        "SELECT coalesce(sum(CASE WHEN kind = 'avoir' THEN -total_ttc ELSE total_ttc END) FILTER (WHERE issue_date >= $1), 0)::bigint,
                coalesce(sum(CASE WHEN kind = 'avoir' THEN -total_ttc ELSE total_ttc END) FILTER (WHERE issue_date >= $2), 0)::bigint
         FROM sales_documents WHERE kind IN ('facture', 'avoir') AND status = 'emis' AND issue_date <= $3",
    )
    .bind(month_start)
    .bind(year_start)
    .bind(today)
    .fetch_one(&state.pool)
    .await?;
    let collected: (i64, i64) = sqlx::query_as(
        "SELECT coalesce(sum(amount) FILTER (WHERE paid_on >= $1), 0)::bigint, coalesce(sum(amount) FILTER (WHERE paid_on >= $2), 0)::bigint
         FROM sales_payments WHERE paid_on <= $3",
    )
    .bind(month_start)
    .bind(year_start)
    .bind(today)
    .fetch_one(&state.pool)
    .await?;
    let open: Vec<Row> = sqlx::query_as(row_select!(" WHERE d.kind = 'facture' AND d.status = 'emis' AND d.total_ttc > b.paid + b.credited"))
        .fetch_all(&state.pool)
        .await?;
    let overdue: Vec<&Row> = open.iter().filter(|r| r.overdue(today)).collect();
    let quotes_open: i64 = sqlx::query_scalar("SELECT count(*) FROM sales_documents WHERE kind = 'devis' AND status = 'emis' AND (due_date IS NULL OR due_date >= $1)")
        .bind(today)
        .fetch_one(&state.pool)
        .await?;
    let to_certify: i64 = sqlx::query_scalar("SELECT count(*) FROM sales_documents WHERE kind <> 'devis' AND status = 'emis' AND fne_reference IS NULL")
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(json!({
        "billed_month": billed.0,
        "billed_year": billed.1,
        "collected_month": collected.0,
        "collected_year": collected.1,
        "outstanding": open.iter().filter_map(|r| r.remaining()).sum::<i64>(),
        "overdue_count": overdue.len(),
        "overdue_amount": overdue.iter().filter_map(|r| r.remaining()).sum::<i64>(),
        "overdue": overdue.iter().take(8).map(|r| r.summary(today)).collect::<Vec<_>>(),
        "quotes_open": quotes_open,
        "to_certify": to_certify,
    })))
}
