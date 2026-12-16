//! Lot 7: letters, certificates and mission orders from CIACEMS templates.

mod common;

use common::*;
use erp_api::users::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use time::macros::date;

struct Office {
    app: App,
    dg: String,
    assistante: String,
    admin: String,
    employe: String,
    aya: uuid::Uuid,
}

async fn office(pool: PgPool) -> Office {
    let app = App::new(pool, |c| c.today_override = Some(date!(2027 - 03 - 10)));
    app.user("dg@ciacems.net", Role::Direction).await;
    app.user("mireille@ciacems.net", Role::Assistante).await;
    app.user("cto@ciacems.net", Role::Admin).await;
    let aya = app.user("aya@ciacems.net", Role::Employe).await;
    Office {
        dg: app.sign_in("dg@ciacems.net", GOOD, "10.0.9.1").await,
        assistante: app.sign_in("mireille@ciacems.net", GOOD, "10.0.9.2").await,
        admin: app.sign_in("cto@ciacems.net", GOOD, "10.0.9.3").await,
        employe: app.sign_in("aya@ciacems.net", GOOD, "10.0.9.4").await,
        aya,
        app,
    }
}

impl Office {
    async fn call(&self, who: &str, method: &str, path: &str, body: Option<Value>) -> (u16, Value) {
        let r = self.app.call(method, path, body, who, "10.0.9.9").await;
        (r.status.as_u16(), r.body)
    }
    async fn draft(&self, body: Value) -> Value {
        let (s, b) = self.call(&self.assistante, "POST", "/api/letters", Some(body)).await;
        assert_eq!(s, 201, "{b}");
        b["letter"].clone()
    }
    async fn validate(&self, id: &str) -> Value {
        let (s, b) = self.call(&self.assistante, "POST", &format!("/api/letters/{id}/validate"), None).await;
        assert_eq!(s, 200, "{b}");
        b["letter"].clone()
    }
    async fn pdf_text(&self, id: &str) -> String {
        let (s, h, body) = self.app.raw("GET", &format!("/api/letters/{id}/pdf"), None, vec![], &self.assistante).await;
        assert_eq!(s, 200);
        assert_eq!(h["content-type"], "application/pdf");
        let doc = lopdf::Document::load_mem(&body).expect("a valid PDF");
        let pages: Vec<u32> = doc.get_pages().keys().copied().collect();
        // Lines wrap in the PDF: compare words, not lines.
        doc.extract_text(&pages).unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

fn work_certificate(aya: uuid::Uuid) -> Value {
    json!({
        "template": "attestation_travail",
        "subject_user_id": aya,
        "fields": {
            "civility": "Mme", "person_name": "KOUASSI Aya Mireille", "job_title": "Ingénieure réseaux",
            "department": "Infrastructure", "contract": "cdi", "start_date": "2024-03-01"
        }
    })
}

fn letter() -> Value {
    json!({
        "template": "lettre",
        "fields": {
            "recipient_name": "Monsieur le Directeur général", "recipient_org": "SODECI",
            "recipient_address": "Plateau, Abidjan", "subject": "Proposition de partenariat",
            "salutation": "Monsieur le Directeur général,",
            "body": "Nous avons l'honneur de vous proposer un partenariat.\n\nNous restons à votre disposition."
        }
    })
}

fn mission_order() -> Value {
    json!({
        "template": "ordre_mission",
        "fields": {
            "person_name": "KOUASSI Aya Mireille", "job_title": "Ingénieure réseaux", "destination": "Yamoussoukro",
            "purpose": "Installation du réseau de la mairie", "departure_date": "2027-03-15", "return_date": "2027-03-18",
            "transport": "Véhicule de service"
        }
    })
}

#[sqlx::test]
async fn a_certificate_goes_from_draft_to_numbered(pool: PgPool) {
    let o = office(pool).await;
    let l = o.draft(work_certificate(o.aya)).await;
    let id = l["id"].as_str().unwrap().to_owned();
    assert_eq!(l["status"], "brouillon");
    assert!(l["number"].is_null());
    assert_eq!(l["title"], "Attestation de travail — KOUASSI Aya Mireille");

    let text = o.pdf_text(&id).await;
    assert!(text.contains("BROUILLON"), "{text}");
    assert!(text.contains("ATTESTATION DE TRAVAIL"), "{text}");
    assert!(text.contains("KOUASSI Aya Mireille"), "{text}");
    assert!(text.contains("1er mars 2024"), "{text}");
    assert!(text.contains("COULIBALY Gninhoyo"), "the manager signs: {text}");
    assert!(text.contains("RCCM CI-ABJ-03-2024-M-44362"), "{text}");

    // The draft can still change.
    let mut changed = work_certificate(o.aya);
    changed["fields"]["job_title"] = json!("Cheffe de projet réseaux");
    let (s, b) = o.call(&o.assistante, "PUT", &format!("/api/letters/{id}"), Some(changed.clone())).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["letter"]["fields"]["job_title"], "Cheffe de projet réseaux");

    let l = o.validate(&id).await;
    assert_eq!(l["status"], "valide");
    assert_eq!(l["number"], "001/2027/CIACEMS/DG/ATT");
    assert_eq!(l["issue_date"], "2027-03-10");
    let text = o.pdf_text(&id).await;
    assert!(!text.contains("BROUILLON"), "{text}");
    assert!(text.contains("001/2027/CIACEMS/DG/ATT"), "{text}");
    assert!(text.contains("10 mars 2027"), "{text}");

    // Validated: frozen.
    assert_eq!(o.call(&o.assistante, "PUT", &format!("/api/letters/{id}"), Some(changed)).await.0, 409);
    assert_eq!(o.call(&o.assistante, "DELETE", &format!("/api/letters/{id}"), None).await.0, 409);
    assert_eq!(o.call(&o.assistante, "POST", &format!("/api/letters/{id}/validate"), None).await.0, 409);
}

#[sqlx::test]
async fn each_series_has_its_numbers(pool: PgPool) {
    let o = office(pool).await;
    let stage = o
        .draft(json!({"template": "attestation_stage", "fields": {"civility": "M.", "person_name": "YAO Kouamé", "school": "INP-HB", "department": "Développement", "start_date": "2026-09-01", "end_date": "2027-02-28"}}))
        .await;
    let att = o.draft(work_certificate(o.aya)).await;
    let lettre = o.draft(letter()).await;
    let om = o.draft(mission_order()).await;
    assert_eq!(o.validate(att["id"].as_str().unwrap()).await["number"], "001/2027/CIACEMS/DG/ATT");
    assert_eq!(o.validate(stage["id"].as_str().unwrap()).await["number"], "002/2027/CIACEMS/DG/ATT");
    assert_eq!(o.validate(lettre["id"].as_str().unwrap()).await["number"], "001/2027/CIACEMS/DG");
    assert_eq!(o.validate(om["id"].as_str().unwrap()).await["number"], "001/2027/CIACEMS/DG/OM");

    let text = o.pdf_text(stage["id"].as_str().unwrap()).await;
    assert!(text.contains("ATTESTATION DE STAGE"), "{text}");
    assert!(text.contains("INP-HB"), "{text}");
    assert!(text.contains("28 février 2027"), "{text}");
    let text = o.pdf_text(om["id"].as_str().unwrap()).await;
    assert!(text.contains("ORDRE DE MISSION"), "{text}");
    assert!(text.contains("Yamoussoukro"), "{text}");
    let text = o.pdf_text(lettre["id"].as_str().unwrap()).await;
    assert!(text.contains("Proposition de partenariat"), "{text}");
    assert!(text.contains("SODECI"), "{text}");

    // The register: newest first, filtered by template, year or text.
    let (_, b) = o.call(&o.dg, "GET", "/api/letters?template=attestation_stage", None).await;
    assert_eq!(b["letters"].as_array().unwrap().len(), 1);
    let (_, b) = o.call(&o.dg, "GET", "/api/letters?q=aya", None).await;
    assert_eq!(b["letters"].as_array().unwrap().len(), 2, "certificate and mission order");
    let (_, b) = o.call(&o.dg, "GET", "/api/letters?year=2027", None).await;
    assert_eq!(b["letters"].as_array().unwrap().len(), 4);
    let (_, b) = o.call(&o.dg, "GET", "/api/letters?year=2026", None).await;
    assert!(b["letters"].as_array().unwrap().is_empty());
}

#[sqlx::test]
async fn only_the_office_writes_letters(pool: PgPool) {
    let o = office(pool).await;
    assert_eq!(o.call(&o.employe, "GET", "/api/letters", None).await.0, 403);
    assert_eq!(o.call(&o.employe, "POST", "/api/letters", Some(letter())).await.0, 403);
    let (s, _) = o.call(&o.admin, "POST", "/api/letters", Some(letter())).await;
    assert_eq!(s, 201);
    let (s, _) = o.call(&o.dg, "POST", "/api/letters", Some(letter())).await;
    assert_eq!(s, 201);
}

#[sqlx::test]
async fn incomplete_or_wrong_letters_are_refused(pool: PgPool) {
    let o = office(pool).await;
    let mut no_body = letter();
    no_body["fields"]["body"] = json!("  ");
    let mut back_first = mission_order();
    back_first["fields"]["return_date"] = json!("2027-03-14");
    let mut bad_date = work_certificate(o.aya);
    bad_date["fields"]["start_date"] = json!("01/03/2024");
    let mut unknown = letter();
    unknown["fields"]["salary"] = json!("1 000 000");
    let mut wrong_template = letter();
    wrong_template["template"] = json!("note_de_service");
    for bad in [no_body, back_first, bad_date, unknown, wrong_template] {
        let (s, b) = o.call(&o.assistante, "POST", "/api/letters", Some(bad.clone())).await;
        assert_eq!(s, 422, "{bad} → {b}");
    }
}

#[sqlx::test]
async fn a_validated_document_goes_to_the_parapheur(pool: PgPool) {
    let o = office(pool).await;
    let l = o.draft(work_certificate(o.aya)).await;
    let id = l["id"].as_str().unwrap().to_owned();
    // A draft does not go to signature.
    assert_eq!(o.call(&o.assistante, "POST", &format!("/api/letters/{id}/parapheur"), Some(json!({}))).await.0, 409);
    o.validate(&id).await;
    let (s, b) = o.call(&o.assistante, "POST", &format!("/api/letters/{id}/parapheur"), Some(json!({"urgent": true}))).await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["request"]["title"], "Attestation de travail — KOUASSI Aya Mireille (001/2027/CIACEMS/DG/ATT)");
    assert_eq!(b["request"]["category"], "rh");
    assert_eq!(b["request"]["urgent"], true);
    let (_, b) = o.call(&o.assistante, "GET", &format!("/api/letters/{id}"), None).await;
    assert_eq!(b["letter"]["signature_status"], "en_attente");
    o.app.logged("letter_validated", "001/2027/CIACEMS/DG/ATT").await;
    o.app.logged("letter_to_parapheur", "001/2027/CIACEMS/DG/ATT").await;
    let draft = o.draft(work_certificate(o.aya)).await;
    let did = draft["id"].as_str().unwrap();
    assert_eq!(o.call(&o.assistante, "DELETE", &format!("/api/letters/{did}"), None).await.0, 204);
    o.app.logged("letter_deleted", "Attestation de travail").await;
    assert!(b["letter"]["signature_request_id"].is_string());
    // Only once.
    assert_eq!(o.call(&o.assistante, "POST", &format!("/api/letters/{id}/parapheur"), Some(json!({}))).await.0, 409);
    // The DG has it to sign.
    let (_, b) = o.call(&o.dg, "GET", "/api/signatures?vue=a_signer&status=en_attente", None).await;
    assert_eq!(b["requests"].as_array().unwrap().len(), 1);
}
