//! Lot 6, part 2: quotes, invoices, credit notes and payments (without the FNE connection).

mod common;

use common::*;
use erp_api::users::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use time::macros::date;

struct Team {
    app: App,
    dg: String,
    assistante: String,
    admin: String,
    employe: String,
    client: String,
}

async fn team(pool: PgPool) -> Team {
    let app = App::new(pool, |c| c.today_override = Some(date!(2027 - 03 - 10)));
    app.user("dg@ciacems.net", Role::Direction).await;
    app.user("mireille@ciacems.net", Role::Assistante).await;
    app.user("cto@ciacems.net", Role::Admin).await;
    app.user("aminata@ciacems.net", Role::Employe).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, "10.0.7.1").await;
    let assistante = app.sign_in("mireille@ciacems.net", GOOD, "10.0.7.2").await;
    let admin = app.sign_in("cto@ciacems.net", GOOD, "10.0.7.3").await;
    let employe = app.sign_in("aminata@ciacems.net", GOOD, "10.0.7.4").await;
    let r = app
        .call(
            "POST",
            "/api/clients",
            Some(json!({"name": "Ministère du Plan", "kind": "administration", "tax_id": "1234567A", "address": "Plateau, Abidjan"})),
            &dg,
            "10.0.7.1",
        )
        .await;
    assert_eq!(r.status.as_u16(), 201, "{}", r.body);
    let client = r.body["id"].as_str().unwrap().to_owned();
    Team { app, dg, assistante, admin, employe, client }
}

fn lines() -> Value {
    json!([
        {"description": "Audit du réseau", "quantity": 300, "unit": "jour", "unit_price": 150000, "discount_pct": 0, "tva_rate": 18},
        {"description": "Licence antivirus", "quantity": 150, "unit_price": 20000, "discount_pct": 10, "tva_rate": 9},
        {"description": "Formation (exonérée)", "quantity": 100, "unit_price": 30000, "discount_pct": 0, "tva_rate": 0}
    ])
}

impl Team {
    async fn call(&self, who: &str, method: &str, path: &str, body: Option<Value>) -> (u16, Value) {
        let r = self.app.call(method, path, body, who, "10.0.7.9").await;
        (r.status.as_u16(), r.body)
    }
    async fn draft(&self, who: &str, kind: &str) -> String {
        let (s, b) = self
            .call(who, "POST", "/api/sales", Some(json!({"kind": kind, "client_id": self.client, "subject": "Audit informatique", "lines": lines()})))
            .await;
        assert_eq!(s, 201, "{b}");
        b["id"].as_str().unwrap().to_owned()
    }
    async fn issued_invoice(&self) -> String {
        let id = self.draft(&self.dg, "facture").await;
        let (s, b) = self.call(&self.dg, "POST", &format!("/api/sales/{id}/issue"), None).await;
        assert_eq!(s, 200, "{b}");
        id
    }
    async fn doc(&self, id: &str) -> Value {
        let (s, b) = self.call(&self.dg, "GET", &format!("/api/sales/{id}"), None).await;
        assert_eq!(s, 200, "{b}");
        b
    }
}

#[sqlx::test]
async fn totals_are_computed_by_the_server(pool: PgPool) {
    let t = team(pool).await;
    let (s, b) = t
        .call(&t.assistante, "POST", "/api/sales", Some(json!({"kind": "facture", "client_id": t.client, "lines": lines(), "total_ttc": 1})))
        .await;
    assert_eq!(s, 201, "{b}");
    let d = t.doc(b["id"].as_str().unwrap()).await;
    // 450 000 (18 %) + 27 000 (9 %) + 30 000 (0 %)
    assert_eq!(d["document"]["total_ht"], 507_000);
    assert_eq!(d["document"]["total_tva"], 81_000 + 2_430);
    assert_eq!(d["document"]["total_ttc"], 507_000 + 83_430);
    assert_eq!(d["document"]["status"], "brouillon");
    assert!(d["document"]["number"].is_null());
    assert_eq!(d["lines"][1]["total_ht"], 27_000);
    assert_eq!(d["totals"]["by_rate"].as_array().unwrap().len(), 3);

    // Bad lines are refused.
    for bad in [
        json!([{"description": "", "quantity": 100, "unit_price": 1, "tva_rate": 18}]),
        json!([{"description": "x", "quantity": 0, "unit_price": 1, "tva_rate": 18}]),
        json!([{"description": "x", "quantity": 100, "unit_price": -5, "tva_rate": 18}]),
        json!([{"description": "x", "quantity": 100, "unit_price": 1, "tva_rate": 12}]),
        json!([{"description": "x", "quantity": 100, "unit_price": 1, "discount_pct": 101, "tva_rate": 18}]),
        json!([]),
    ] {
        let (s, _) = t.call(&t.dg, "POST", "/api/sales", Some(json!({"kind": "facture", "client_id": t.client, "lines": bad}))).await;
        assert_eq!(s, 422, "{bad}");
    }
}

#[sqlx::test]
async fn only_sales_roles_see_sales_and_only_the_dg_issues_invoices(pool: PgPool) {
    let t = team(pool).await;
    assert_eq!(t.call(&t.employe, "GET", "/api/sales", None).await.0, 403);
    assert_eq!(t.call(&t.employe, "POST", "/api/sales", Some(json!({"kind": "devis", "client_id": t.client, "lines": lines()}))).await.0, 403);

    let invoice = t.draft(&t.assistante, "facture").await;
    assert_eq!(t.call(&t.assistante, "POST", &format!("/api/sales/{invoice}/issue"), None).await.0, 403);
    assert_eq!(t.call(&t.admin, "POST", &format!("/api/sales/{invoice}/issue"), None).await.0, 403);
    assert_eq!(t.call(&t.dg, "POST", &format!("/api/sales/{invoice}/issue"), None).await.0, 200);

    // The assistant issues quotes.
    let quote = t.draft(&t.assistante, "devis").await;
    let (s, b) = t.call(&t.assistante, "POST", &format!("/api/sales/{quote}/issue"), None).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["number"], "DEV-2027-0001");

    let (s, list) = t.call(&t.assistante, "GET", "/api/sales?kind=facture", None).await;
    assert_eq!(s, 200);
    assert_eq!(list["documents"].as_array().unwrap().len(), 1);
}

#[sqlx::test]
async fn numbers_follow_each_other_per_kind_and_year(pool: PgPool) {
    let t = team(pool).await;
    let a = t.draft(&t.dg, "facture").await;
    let b = t.draft(&t.dg, "facture").await;
    let c = t.draft(&t.dg, "facture").await;
    // Issued in another order than created: numbers follow the issue order.
    for (id, n) in [(&b, "FAC-2027-0001"), (&a, "FAC-2027-0002")] {
        let (s, r) = t.call(&t.dg, "POST", &format!("/api/sales/{id}/issue"), None).await;
        assert_eq!(s, 200, "{r}");
        assert_eq!(r["number"], n);
    }
    // A draft deleted leaves no hole.
    assert_eq!(t.call(&t.dg, "DELETE", &format!("/api/sales/{c}"), None).await.0, 204);
    let d = t.draft(&t.dg, "facture").await;
    assert_eq!(t.call(&t.dg, "POST", &format!("/api/sales/{d}/issue"), None).await.1["number"], "FAC-2027-0003");
    // Issuing twice changes nothing.
    assert_eq!(t.call(&t.dg, "POST", &format!("/api/sales/{d}/issue"), None).await.0, 409);
    t.app.logged("sale_issued", "FAC-2027-0001 — Ministère du Plan — ").await;
    t.app.logged("sale_issued", " FCFA").await;
    t.app.logged("sale_deleted", "brouillon — Ministère du Plan").await;

    let doc = t.doc(&d).await;
    assert_eq!(doc["document"]["issue_date"], "2027-03-10");
    assert_eq!(doc["document"]["due_date"], "2027-04-09"); // 30 days by default
    assert_eq!(doc["document"]["fne_status"], "a_certifier");
}

#[sqlx::test]
async fn an_issued_invoice_is_frozen_and_keeps_its_client_as_it_was(pool: PgPool) {
    let t = team(pool).await;
    let id = t.issued_invoice().await;
    let (s, _) = t
        .call(&t.dg, "PUT", &format!("/api/sales/{id}"), Some(json!({"kind": "facture", "client_id": t.client, "lines": lines()})))
        .await;
    assert_eq!(s, 409);
    assert_eq!(t.call(&t.dg, "DELETE", &format!("/api/sales/{id}"), None).await.0, 409);

    let (s, _) = t
        .call(&t.dg, "PUT", &format!("/api/clients/{}", t.client), Some(json!({"name": "Ministère de l'Économie", "kind": "administration"})))
        .await;
    assert_eq!(s, 204);
    let d = t.doc(&id).await;
    assert_eq!(d["document"]["client"]["name"], "Ministère du Plan");
    assert_eq!(d["document"]["client"]["tax_id"], "1234567A");
}

#[sqlx::test]
async fn an_accepted_quote_becomes_an_invoice(pool: PgPool) {
    let t = team(pool).await;
    let quote = t.draft(&t.assistante, "devis").await;
    // Not before it is issued.
    assert_eq!(t.call(&t.assistante, "POST", &format!("/api/sales/{quote}/invoice"), None).await.0, 409);
    t.call(&t.assistante, "POST", &format!("/api/sales/{quote}/issue"), None).await;
    let doc = t.doc(&quote).await;
    assert_eq!(doc["document"]["due_date"], "2027-04-09"); // validity: 30 days

    let (s, b) = t.call(&t.assistante, "POST", &format!("/api/sales/{quote}/invoice"), None).await;
    assert_eq!(s, 201, "{b}");
    let invoice = b["id"].as_str().unwrap().to_owned();
    let inv = t.doc(&invoice).await;
    assert_eq!(inv["document"]["kind"], "facture");
    assert_eq!(inv["document"]["status"], "brouillon");
    assert_eq!(inv["document"]["source_id"], quote.as_str());
    assert_eq!(inv["lines"].as_array().unwrap().len(), 3);
    assert_eq!(inv["document"]["total_ttc"], doc["document"]["total_ttc"]);
    assert_eq!(t.doc(&quote).await["document"]["status"], "accepte");

    // Refusing is a status of issued quotes only.
    let other = t.draft(&t.dg, "devis").await;
    assert_eq!(t.call(&t.dg, "POST", &format!("/api/sales/{other}/status"), Some(json!({"status": "refuse"}))).await.0, 409);
    t.call(&t.dg, "POST", &format!("/api/sales/{other}/issue"), None).await;
    assert_eq!(t.call(&t.dg, "POST", &format!("/api/sales/{other}/status"), Some(json!({"status": "refuse"}))).await.0, 200);
    assert_eq!(t.call(&t.dg, "POST", &format!("/api/sales/{other}/status"), Some(json!({"status": "paye"}))).await.0, 422);
    t.app.logged("sale_invoiced", "DEV-2027-0001").await;
    t.app.logged("sale_invoiced", "→ nouvelle facture (brouillon)").await;
    t.app.logged("sale_status_changed", "statut : émis → refusé").await;
}

#[sqlx::test]
async fn payments_settle_an_invoice(pool: PgPool) {
    let t = team(pool).await;
    let draft = t.draft(&t.dg, "facture").await;
    assert_eq!(
        t.call(&t.dg, "POST", &format!("/api/sales/{draft}/payments"), Some(json!({"amount": 1000, "paid_on": "2027-03-10", "method": "virement"})))
            .await
            .0,
        409
    );
    let id = t.issued_invoice().await;
    let ttc = t.doc(&id).await["document"]["total_ttc"].as_i64().unwrap();
    let pay = |amount: i64| json!({"amount": amount, "paid_on": "2027-03-12", "method": "virement", "note": "Acompte"});
    let (s, b) = t.call(&t.assistante, "POST", &format!("/api/sales/{id}/payments"), Some(pay(200_000))).await;
    assert_eq!(s, 201, "{b}");
    let d = t.doc(&id).await;
    assert_eq!(d["document"]["payment_status"], "partielle");
    assert_eq!(d["document"]["remaining"], ttc - 200_000);
    // More than what remains is refused.
    assert_eq!(t.call(&t.dg, "POST", &format!("/api/sales/{id}/payments"), Some(pay(ttc))).await.0, 422);
    assert_eq!(t.call(&t.dg, "POST", &format!("/api/sales/{id}/payments"), Some(json!({"amount": 5, "paid_on": "2027-03-12", "method": "troc"}))).await.0, 422);
    t.call(&t.dg, "POST", &format!("/api/sales/{id}/payments"), Some(pay(ttc - 200_000))).await;
    let d = t.doc(&id).await;
    assert_eq!(d["document"]["payment_status"], "payee");
    assert_eq!(d["document"]["remaining"], 0);
    assert_eq!(d["payments"].as_array().unwrap().len(), 2);

    // A payment typed by mistake is removed, and it shows in the history.
    let pid = d["payments"][0]["id"].as_str().unwrap();
    assert_eq!(t.call(&t.dg, "DELETE", &format!("/api/sales/{id}/payments/{pid}"), None).await.0, 204);
    let d = t.doc(&id).await;
    assert_eq!(d["document"]["payment_status"], "partielle");
    let actions: Vec<&str> = d["events"].as_array().unwrap().iter().map(|e| e["action"].as_str().unwrap()).collect();
    assert!(actions.contains(&"paiement_supprime"), "{actions:?}");
    assert!(actions.contains(&"emise"), "{actions:?}");
    t.app.logged("payment_added", "FAC-2027-0001").await;
    t.app.logged("payment_added", "paiement : 200 000 FCFA (virement)").await;
    t.app.logged("payment_deleted", "paiement retiré : 200 000 FCFA").await;
}

#[sqlx::test]
async fn a_credit_note_cancels_all_or_part_of_an_invoice(pool: PgPool) {
    let t = team(pool).await;
    let quote = t.draft(&t.dg, "devis").await;
    t.call(&t.dg, "POST", &format!("/api/sales/{quote}/issue"), None).await;
    assert_eq!(t.call(&t.dg, "POST", &format!("/api/sales/{quote}/credit-note"), None).await.0, 409);

    let id = t.issued_invoice().await;
    let ttc = t.doc(&id).await["document"]["total_ttc"].as_i64().unwrap();
    let (s, b) = t.call(&t.assistante, "POST", &format!("/api/sales/{id}/credit-note"), None).await;
    assert_eq!(s, 201, "{b}");
    let credit = b["id"].as_str().unwrap().to_owned();
    // Partial: only the training line is cancelled.
    let (s, b) = t
        .call(
            &t.assistante,
            "PUT",
            &format!("/api/sales/{credit}"),
            Some(json!({"kind": "avoir", "client_id": t.client, "subject": "Formation annulée",
                         "lines": [{"description": "Formation (exonérée)", "quantity": 100, "unit_price": 30000, "tva_rate": 0}]})),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(t.call(&t.assistante, "POST", &format!("/api/sales/{credit}/issue"), None).await.0, 403);
    let (s, b) = t.call(&t.dg, "POST", &format!("/api/sales/{credit}/issue"), None).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["number"], "AV-2027-0001");
    let d = t.doc(&id).await;
    assert_eq!(d["document"]["remaining"], ttc - 30_000);
    assert_eq!(d["credit_notes"].as_array().unwrap().len(), 1);

    // A second credit note cannot cancel more than what is left of the invoice.
    let (_, b) = t.call(&t.dg, "POST", &format!("/api/sales/{id}/credit-note"), None).await;
    let full = b["id"].as_str().unwrap();
    let (s, b) = t.call(&t.dg, "POST", &format!("/api/sales/{full}/issue"), None).await;
    assert_eq!(s, 422, "{b}");
    t.app.logged("sale_credit_note", "FAC-2027-0001").await;
    t.app.logged("sale_issued", "AV-2027-0001").await;
}

#[sqlx::test]
async fn the_fne_reference_is_typed_on_issued_invoices(pool: PgPool) {
    let t = team(pool).await;
    let draft = t.draft(&t.dg, "facture").await;
    assert_eq!(t.call(&t.dg, "PUT", &format!("/api/sales/{draft}/fne"), Some(json!({"reference": "X"}))).await.0, 409);
    let id = t.issued_invoice().await;
    let (s, _) = t.call(&t.assistante, "PUT", &format!("/api/sales/{id}/fne"), Some(json!({"reference": " 2027-FNE-000123 "}))).await;
    assert_eq!(s, 204);
    let d = t.doc(&id).await;
    assert_eq!(d["document"]["fne_status"], "certifiee");
    assert_eq!(d["document"]["fne_reference"], "2027-FNE-000123");
    t.app.logged("sale_fne_set", "FAC-2027-0001").await;
    t.app.logged("sale_fne_set", "FNE : 2027-FNE-000123").await;
    t.call(&t.assistante, "PUT", &format!("/api/sales/{id}/fne"), Some(json!({"reference": ""}))).await;
    assert_eq!(t.doc(&id).await["document"]["fne_status"], "a_certifier");
}

#[sqlx::test]
async fn documents_print_as_pdf(pool: PgPool) {
    let t = team(pool).await;
    let id = t.issued_invoice().await;
    let (s, h, body) = t.app.raw("GET", &format!("/api/sales/{id}/pdf"), None, vec![], &t.dg).await;
    assert_eq!(s.as_u16(), 200);
    assert_eq!(h["content-type"], "application/pdf");
    assert!(h["content-disposition"].to_str().unwrap().contains("FAC-2027-0001.pdf"));
    assert!(body.starts_with(b"%PDF-"));
    let doc = lopdf::Document::load_mem(&body).expect("a valid PDF");
    assert_eq!(doc.get_pages().len(), 1);
    let text = doc.extract_text(&[1]).unwrap_or_default();
    assert!(text.contains("FAC-2027-0001"), "{text}");

    let draft = t.draft(&t.dg, "devis").await;
    let (s, _, body) = t.app.raw("GET", &format!("/api/sales/{draft}/pdf"), None, vec![], &t.dg).await;
    assert_eq!(s.as_u16(), 200);
    let text = lopdf::Document::load_mem(&body).unwrap().extract_text(&[1]).unwrap_or_default();
    assert!(text.contains("BROUILLON"), "{text}");
    assert_eq!(t.app.raw("GET", &format!("/api/sales/{id}/pdf"), None, vec![], &t.employe).await.0.as_u16(), 403);
}

#[sqlx::test]
async fn many_lines_continue_on_further_pages(pool: PgPool) {
    let t = team(pool).await;
    let many: Vec<Value> = (1..=60)
        .map(|i| json!({"description": format!("Poste de travail n° {i} — installation et paramétrage"), "quantity": 100, "unit_price": 1000, "tva_rate": 18}))
        .collect();
    let (_, b) = t.call(&t.dg, "POST", "/api/sales", Some(json!({"kind": "facture", "client_id": t.client, "lines": many}))).await;
    let id = b["id"].as_str().unwrap();
    let (_, _, body) = t.app.raw("GET", &format!("/api/sales/{id}/pdf"), None, vec![], &t.dg).await;
    let doc = lopdf::Document::load_mem(&body).unwrap();
    assert!(doc.get_pages().len() >= 2);
}

#[sqlx::test]
async fn billing_settings_belong_to_the_direction(pool: PgPool) {
    let t = team(pool).await;
    let (s, b) = t.call(&t.assistante, "GET", "/api/sales/settings", None).await;
    assert_eq!(s, 200);
    assert_eq!(b["payment_days"], 30);
    let new = json!({"company_name": "CIACEMS SARL", "address": "Cocody, Abidjan", "rccm": "CI-ABJ-2020-B-1234", "tax_id": "2012345X",
                     "tax_regime": "Réel simplifié", "bank_name": "SGCI", "bank_account": "CI008 01234 000000000000 12",
                     "payment_days": 15, "quote_validity_days": 45, "default_terms": "Paiement par virement."});
    assert_eq!(t.call(&t.assistante, "PUT", "/api/sales/settings", Some(new.clone())).await.0, 403);
    assert_eq!(t.call(&t.dg, "PUT", "/api/sales/settings", Some(new.clone())).await.0, 204);
    t.app.logged("billing_settings_changed", "Paramètres de facturation").await;
    assert_eq!(t.call(&t.dg, "PUT", "/api/sales/settings", Some(json!({"company_name": "", "payment_days": 15, "quote_validity_days": 45}))).await.0, 422);

    // New documents use them; the company is copied into the invoice when issued.
    let id = t.issued_invoice().await;
    let d = t.doc(&id).await;
    assert_eq!(d["document"]["due_date"], "2027-03-25");
    assert_eq!(d["document"]["company"]["rccm"], "CI-ABJ-2020-B-1234");
    assert_eq!(d["document"]["terms"], "Paiement par virement.");
}

#[sqlx::test]
async fn the_summary_counts_what_is_billed_and_collected(pool: PgPool) {
    let t = team(pool).await;
    let a = t.issued_invoice().await;
    let ttc = t.doc(&a).await["document"]["total_ttc"].as_i64().unwrap();
    t.call(&t.dg, "POST", &format!("/api/sales/{a}/payments"), Some(json!({"amount": 100_000, "paid_on": "2027-03-10", "method": "cheque"}))).await;
    t.draft(&t.dg, "facture").await; // drafts do not count
    let (s, b) = t.call(&t.dg, "GET", "/api/sales/summary", None).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["billed_month"], ttc);
    assert_eq!(b["billed_year"], ttc);
    assert_eq!(b["collected_month"], 100_000);
    assert_eq!(b["outstanding"], ttc - 100_000);
    assert_eq!(b["overdue_count"], 0);
    assert_eq!(t.call(&t.employe, "GET", "/api/sales/summary", None).await.0, 403);
}

#[sqlx::test]
async fn a_credit_note_stays_on_the_client_of_its_invoice(pool: PgPool) {
    let t = team(pool).await;
    let (_, other) = t.call(&t.dg, "POST", "/api/clients", Some(json!({"name": "Orange CI", "kind": "entreprise"}))).await;
    let id = t.issued_invoice().await;
    let (_, b) = t.call(&t.dg, "POST", &format!("/api/sales/{id}/credit-note"), None).await;
    let credit = b["id"].as_str().unwrap();
    let (s, _) = t
        .call(&t.dg, "PUT", &format!("/api/sales/{credit}"), Some(json!({"client_id": other["id"], "lines": lines()})))
        .await;
    assert_eq!(s, 200);
    assert_eq!(t.doc(credit).await["document"]["client_id"], t.client.as_str());
}

#[sqlx::test]
async fn the_rccm_is_in_the_header_and_the_footer(pool: PgPool) {
    let t = team(pool).await;
    let id = t.issued_invoice().await;
    let (_, _, body) = t.app.raw("GET", &format!("/api/sales/{id}/pdf"), None, vec![], &t.dg).await;
    let text = lopdf::Document::load_mem(&body).unwrap().extract_text(&[1]).unwrap_or_default();
    assert_eq!(text.matches("CI-ABJ-03-2024-M-44362").count(), 2, "{text}");
}
