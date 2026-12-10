//! Lot 3: weekly activity reports and documents.

mod common;

use axum::http::{StatusCode, header};
use common::*;
use erp_api::users::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

const IP: &str = "10.3.0.1";

async fn put(app: &App, path: &str, body: Value, s: &str) -> Res {
    app.call("PUT", path, Some(body), s, IP).await
}

#[sqlx::test]
async fn weekly_report_flow(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("dg@ciacems.net", Role::Direction).await;
    let kone_id = app.user("kone@ciacems.net", Role::Employe).await;
    app.user("yao@ciacems.net", Role::Stagiaire).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, IP).await;
    let kone = app.sign_in("kone@ciacems.net", GOOD, IP).await;
    let yao = app.sign_in("yao@ciacems.net", GOOD, IP).await;

    // A task finished this week shows up as context of the report.
    let pid = app.call("POST", "/api/projects", Some(json!({"name": "Portail"})), &dg, IP).await.body["id"].clone();
    let tid = app
        .call("POST", &format!("/api/projects/{}/tasks", pid.as_str().unwrap()), Some(json!({"title": "Maquettes", "assignee_id": kone_id})), &dg, IP)
        .await
        .body["id"]
        .clone();
    app.call("POST", &format!("/api/tasks/{}/status", tid.as_str().unwrap()), Some(json!({"status": "termine"})), &kone, IP).await;

    let mine = app.call("GET", "/api/reports/mine", None, &kone, IP).await;
    assert_eq!(mine.status, StatusCode::OK, "{:?}", mine.body);
    assert!(mine.body["report"].is_null());
    assert_eq!(mine.body["tasks_done"][0]["title"], "Maquettes");
    let week = mine.body["week_start"].as_str().unwrap().to_owned();

    // Draft, then hand-in; an empty hand-in is refused.
    let r = put(&app, "/api/reports/mine", json!({"week_start": week, "summary": "", "submit": true}), &kone).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = put(&app, "/api/reports/mine", json!({"week_start": week, "summary": "Maquettes livrées"}), &kone).await;
    assert_eq!(r.body["status"], "brouillon");
    let r = put(&app, "/api/reports/mine", json!({"week_start": week, "summary": "Maquettes livrées", "blockers": "Accès VPN", "submit": true}), &kone).await;
    assert_eq!(r.body["status"], "soumis");
    let rid = r.body["id"].as_str().unwrap().to_owned();
    // Locked once handed in.
    let r = put(&app, "/api/reports/mine", json!({"week_start": week, "summary": "changé"}), &kone).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    // A future week is refused.
    let r = put(&app, "/api/reports/mine", json!({"week_start": "2099-01-05", "summary": "x"}), &kone).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Privacy: other staff cannot read it nor the team view.
    assert_eq!(app.call("GET", &format!("/api/reports/{rid}"), None, &yao, IP).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.call("GET", "/api/reports", None, &kone, IP).await.status, StatusCode::FORBIDDEN);
    assert_eq!(app.call("POST", &format!("/api/reports/{rid}/review"), Some(json!({"decision": "valide"})), &kone, IP).await.status, StatusCode::FORBIDDEN);

    // Direction: team view, then send back with a comment.
    let team = app.call("GET", "/api/reports", None, &dg, IP).await;
    let rows = team.body["rows"].as_array().unwrap();
    assert_eq!(rows[0]["status"], "soumis");
    assert!(rows.iter().any(|r| r["status"].is_null()), "Yao has not handed in");
    assert_eq!(app.call("GET", "/api/dashboard", None, &dg, IP).await.body["reports_pending"], 1);
    let r = app.call("POST", &format!("/api/reports/{rid}/review"), Some(json!({"decision": "a_revoir"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "a comment is required");
    let r = app.call("POST", &format!("/api/reports/{rid}/review"), Some(json!({"decision": "a_revoir", "comment": "Détaillez le VPN"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);

    // The author edits (still « à revoir ») then hands in again; the direction validates.
    let r = put(&app, "/api/reports/mine", json!({"week_start": week, "summary": "Maquettes livrées, VPN demandé à l'IT"}), &kone).await;
    assert_eq!(r.body["status"], "a_revoir");
    let r = put(&app, "/api/reports/mine", json!({"week_start": week, "summary": "Maquettes livrées, VPN demandé à l'IT", "submit": true}), &kone).await;
    assert_eq!(r.body["status"], "soumis");
    let r = app.call("POST", &format!("/api/reports/{rid}/review"), Some(json!({"decision": "valide"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = app.call("POST", &format!("/api/reports/{rid}/review"), Some(json!({"decision": "valide"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let got = app.call("GET", &format!("/api/reports/{rid}"), None, &kone, IP).await;
    assert_eq!(got.body["report"]["status"], "valide");
    assert!(got.body["report"]["review_comment"].is_null(), "the old « à revoir » note is cleared on validation");
}

fn multipart(fields: &[(&str, &str)], file: Option<(&str, &[u8])>) -> (String, Vec<u8>) {
    let boundary = "----erp-test-boundary";
    let mut body = Vec::new();
    for (k, v) in fields {
        body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n").as_bytes());
    }
    if let Some((name, bytes)) = file {
        body.extend_from_slice(
            format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes(),
        );
        body.extend_from_slice(bytes);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

const PDF: &[u8] = b"%PDF-1.4\n1 0 obj << >> endobj\ntrailer << >>\n%%EOF\n";

#[sqlx::test]
async fn documents_upload_permissions_and_download(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("awa@ciacems.net", Role::Assistante).await;
    app.user("kone@ciacems.net", Role::Employe).await;
    app.user("root@ciacems.net", Role::Admin).await;
    let awa = app.sign_in("awa@ciacems.net", GOOD, IP).await;
    let kone = app.sign_in("kone@ciacems.net", GOOD, IP).await;
    let root = app.sign_in("root@ciacems.net", GOOD, IP).await;

    // Team document, PDF.
    let (ct, body) = multipart(&[("title", "Contrat SIB 2027"), ("category", "contrat"), ("reference", "CT-2027-004")], Some(("contrat signé é.pdf", PDF)));
    let (st, _, out) = app.raw("POST", "/api/documents", Some(&ct), body, &awa).await;
    assert_eq!(st, StatusCode::CREATED, "{}", String::from_utf8_lossy(&out));
    let team_doc = serde_json::from_slice::<Value>(&out).unwrap()["id"].as_str().unwrap().to_owned();

    // Direction-only mail.
    let (ct, body) = multipart(&[("category", "courrier_entrant"), ("visibility", "direction")], Some(("lettre-impots.pdf", PDF)));
    let (st, _, out) = app.raw("POST", "/api/documents", Some(&ct), body, &awa).await;
    assert_eq!(st, StatusCode::CREATED);
    let secret = serde_json::from_slice::<Value>(&out).unwrap()["id"].as_str().unwrap().to_owned();

    // Refused: wrong content for the extension, unknown type, employee upload, too big.
    let (ct, body) = multipart(&[], Some(("facture.pdf", b"MZ\x90\x00 not a pdf")));
    assert_eq!(app.raw("POST", "/api/documents", Some(&ct), body, &awa).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    let (ct, body) = multipart(&[], Some(("script.html", b"<script>alert(1)</script>")));
    assert_eq!(app.raw("POST", "/api/documents", Some(&ct), body, &awa).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    let (ct, body) = multipart(&[], Some(("note.txt", b"bonjour")));
    assert_eq!(app.raw("POST", "/api/documents", Some(&ct), body, &kone).await.0, StatusCode::FORBIDDEN);
    let big = [b"%PDF-1.4\n".as_slice(), &vec![b'a'; 1024 * 1024 + 10]].concat();
    let (ct, body) = multipart(&[], Some(("gros.pdf", &big)));
    assert_eq!(app.raw("POST", "/api/documents", Some(&ct), body, &awa).await.0, StatusCode::UNPROCESSABLE_ENTITY);

    // Listing and search.
    let list = app.call("GET", "/api/documents", None, &kone, IP).await;
    let docs = list.body["documents"].as_array().unwrap();
    assert_eq!(docs.len(), 1, "employees only see team documents");
    assert_eq!(docs[0]["title"], "Contrat SIB 2027");
    assert_eq!(app.call("GET", "/api/documents", None, &awa, IP).await.body["documents"].as_array().unwrap().len(), 2);
    assert_eq!(app.call("GET", "/api/documents?q=ct-2027", None, &awa, IP).await.body["documents"].as_array().unwrap().len(), 1);
    assert_eq!(app.call("GET", "/api/documents?q=100%25", None, &awa, IP).await.body["documents"].as_array().unwrap().len(), 0);
    assert_eq!(app.call("GET", "/api/documents?category=courrier_entrant", None, &awa, IP).await.body["documents"].as_array().unwrap().len(), 1);
    assert_eq!(app.call("GET", &format!("/api/documents/{secret}"), None, &kone, IP).await.status, StatusCode::NOT_FOUND);

    // Download: same bytes, safe headers.
    let (st, h, bytes) = app.raw("GET", &format!("/api/documents/{team_doc}/file"), None, vec![], &kone).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(bytes, PDF);
    assert_eq!(h[header::CONTENT_TYPE], "application/pdf");
    assert_eq!(h[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    let cd = h[header::CONTENT_DISPOSITION].to_str().unwrap();
    assert!(cd.starts_with("inline;") && cd.contains("filename*=UTF-8''contrat%20sign%C3%A9%20%C3%A9.pdf"), "{cd}");
    let (_, h, _) = app.raw("GET", &format!("/api/documents/{team_doc}/file?download=true"), None, vec![], &kone).await;
    assert!(h[header::CONTENT_DISPOSITION].to_str().unwrap().starts_with("attachment;"));
    assert_eq!(h[header::CONTENT_TYPE], "application/octet-stream");
    assert_eq!(app.raw("GET", &format!("/api/documents/{secret}/file"), None, vec![], &kone).await.0, StatusCode::NOT_FOUND);

    // Archive (assistant), delete (admin only).
    let r = app.call("PUT", &format!("/api/documents/{team_doc}"), Some(json!({"title": "Contrat SIB 2027", "category": "contrat", "is_archived": true})), &awa, IP).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert_eq!(app.call("GET", "/api/documents", None, &kone, IP).await.body["documents"].as_array().unwrap().len(), 0);
    assert_eq!(app.call("DELETE", &format!("/api/documents/{secret}"), None, &awa, IP).await.status, StatusCode::FORBIDDEN);
    assert_eq!(app.call("DELETE", &format!("/api/documents/{secret}"), None, &root, IP).await.status, StatusCode::NO_CONTENT);
    assert!(!app.state.config.documents_dir.join(&secret).exists(), "file removed from disk");
}
