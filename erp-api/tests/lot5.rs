//! Lot 5: encrypted files in the vault, and the signature book (parapheur).

mod common;

use axum::http::StatusCode;
use common::*;
use erp_api::users::Role;
use lopdf::{Document, Object, Stream, dictionary};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;

const IP: &str = "10.5.0.1";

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

fn json_of(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap_or(Value::Null)
}

/// A small real PDF with `pages` pages, the second one rotated.
fn pdf(pages: usize) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" });
    let mut kids = Vec::new();
    for i in 0..pages {
        let content = doc.add_object(Stream::new(dictionary! {}, format!("BT /F1 24 Tf 72 700 Td (Page {}) Tj ET", i + 1).into_bytes()));
        let mut page = dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Contents" => content,
            "Resources" => dictionary! { "Font" => dictionary! { "F1" => font } },
        };
        if i == 1 {
            page.set("Rotate", 90);
        }
        kids.push(Object::Reference(doc.add_object(page)));
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => pages as i64, "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()] }),
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog);
    let mut out = Vec::new();
    doc.save_to(&mut out).unwrap();
    out
}

// ---------------------------------------------------------------------------------------

#[sqlx::test]
async fn vault_files_are_encrypted_and_private(pool: PgPool) {
    let app = App::new(pool.clone(), |_| {});
    app.user("dg@ciacems.net", Role::Direction).await;
    app.user("cto@ciacems.net", Role::Admin).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, IP).await;
    let cto = app.sign_in("cto@ciacems.net", GOOD, IP).await;
    let r = app.call("POST", "/api/vault/setup", Some(json!({"account_password": GOOD, "passphrase": "le baobab garde nos secrets", "pin": "482913"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let item = app.call("POST", "/api/vault/items", Some(json!({"kind": "note", "title": "Carte bancaire"})), &dg, IP).await.body["id"]
        .as_str()
        .unwrap()
        .to_owned();

    // A file larger than one chunk, with a recognisable pattern.
    let mut content = b"%PDF-1.4\n".to_vec();
    content.extend((0..200_000u32).map(|i| b"CIACEMS-SECRET-"[(i % 15) as usize]));
    let (ct, body) = multipart(&[], Some(("carte recto é.pdf", &content)));
    let (status, _, bytes) = app.raw("POST", &format!("/api/vault/items/{item}/files"), Some(&ct), body, &dg).await;
    assert_eq!(status, StatusCode::CREATED, "{:?}", json_of(&bytes));
    let file = json_of(&bytes);
    let fid = file["id"].as_str().unwrap().to_owned();
    assert_eq!(file["name"], "carte recto é.pdf");
    assert_eq!(file["size"], content.len());

    // On disk and in the database, nothing readable.
    let user: (uuid::Uuid,) = sqlx::query_as("SELECT id FROM users WHERE email = 'dg@ciacems.net'").fetch_one(&pool).await.unwrap();
    let path = app.state.config.documents_dir.join("vault").join(user.0.to_string()).join(&fid);
    let stored = std::fs::read(&path).unwrap();
    assert!(!stored.windows(15).any(|w| w == b"CIACEMS-SECRET-"));
    assert!(!stored.windows(8).any(|w| w == b"%PDF-1.4"));
    let meta: (Vec<u8>,) = sqlx::query_as("SELECT meta FROM vault_attachments").fetch_one(&pool).await.unwrap();
    assert!(!String::from_utf8_lossy(&meta.0).contains("carte"));

    // Listed with the item, downloaded decrypted, always as an attachment.
    let list = app.call("GET", "/api/vault/items", None, &dg, IP).await;
    assert_eq!(list.body["items"][0]["files"][0]["name"], "carte recto é.pdf");
    let (status, headers, bytes) = app.raw("GET", &format!("/api/vault/files/{fid}"), None, vec![], &dg).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bytes, content);
    assert!(headers["content-disposition"].to_str().unwrap().starts_with("attachment;"));
    assert_eq!(headers["content-type"], "application/octet-stream");

    // Another person, or a locked vault: no access.
    let (status, _, _) = app.raw("GET", &format!("/api/vault/files/{fid}"), None, vec![], &cto).await;
    assert_ne!(status, StatusCode::OK);
    app.call("POST", "/api/vault/lock", None, &dg, IP).await;
    let (status, _, _) = app.raw("GET", &format!("/api/vault/files/{fid}"), None, vec![], &dg).await;
    assert_eq!(status, StatusCode::LOCKED);
    let r = app.call("POST", "/api/vault/unlock-pin", Some(json!({"pin": "482913"})), &dg, IP).await;
    assert!(r.status.is_success(), "{:?}", r.body);

    // A tampered file does not come out.
    let mut tampered = stored.clone();
    tampered[100] ^= 1;
    std::fs::write(&path, &tampered).unwrap();
    let (status, _, bytes) = app.raw("GET", &format!("/api/vault/files/{fid}"), None, vec![], &dg).await;
    assert!(status != StatusCode::OK || bytes != content);
    std::fs::write(&path, &stored).unwrap();

    // Refused types; deleting the item removes its files.
    let (ct, body) = multipart(&[], Some(("virus.exe", b"MZ\x90\x00")));
    let (status, _, _) = app.raw("POST", &format!("/api/vault/items/{item}/files"), Some(&ct), body, &dg).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = app.call("DELETE", &format!("/api/vault/items/{item}"), None, &dg, IP).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert!(!path.exists());
    let n: (i64,) = sqlx::query_as("SELECT count(*) FROM vault_attachments").fetch_one(&pool).await.unwrap();
    assert_eq!(n.0, 0);
}

#[sqlx::test]
async fn parapheur_sign_refuse_and_new_version(pool: PgPool) {
    let app = App::new(pool.clone(), |_| {});
    let dg_id = app.user("dg@ciacems.net", Role::Direction).await;
    app.user("cto@ciacems.net", Role::Admin).await;
    app.user("assistante@ciacems.net", Role::Assistante).await;
    app.user("kone@ciacems.net", Role::Employe).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, IP).await;
    let cto = app.sign_in("cto@ciacems.net", GOOD, IP).await;
    let asst = app.sign_in("assistante@ciacems.net", GOOD, IP).await;
    let kone = app.sign_in("kone@ciacems.net", GOOD, IP).await;

    // Signers: the direction and the administrators only.
    let signers = app.call("GET", "/api/signatures/signers", None, &asst, IP).await;
    assert_eq!(signers.body["signers"].as_array().unwrap().len(), 2);
    assert_eq!(app.call("GET", "/api/signatures", None, &kone, IP).await.status, StatusCode::FORBIDDEN);

    // Submitting: PDF only, readable, to a member of the direction.
    let original = pdf(3);
    let dg_s = dg_id.to_string();
    let submit = |fields: Vec<(&'static str, String)>, file: (&'static str, Vec<u8>)| {
        let f: Vec<(&str, &str)> = fields.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let (ct, body) = multipart(&f, Some((file.0, &file.1)));
        let asst = asst.clone();
        let app = &app;
        async move { app.raw("POST", "/api/signatures", Some(&ct), body, &asst).await }
    };
    let (status, _, b) = submit(vec![("signer_id", dg_s.clone())], ("lettre.docx", b"PK\x03\x04".to_vec())).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", json_of(&b));
    let (status, _, _) = submit(vec![("signer_id", dg_s.clone())], ("faux.pdf", b"%PDF-1.4 n'importe quoi".to_vec())).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let kone_id: (uuid::Uuid,) = sqlx::query_as("SELECT id FROM users WHERE email = 'kone@ciacems.net'").fetch_one(&pool).await.unwrap();
    let (status, _, _) = submit(vec![("signer_id", kone_id.0.to_string())], ("p.pdf", original.clone())).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _, b) = submit(
        vec![
            ("signer_id", dg_s.clone()),
            ("title", "Proposition commerciale — Le Don de Soi".into()),
            ("category", "devis".into()),
            ("urgent", "true".into()),
            ("due_date", "2026-12-20".into()),
        ],
        ("proposition.pdf", original.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{:?}", json_of(&b));
    let req = json_of(&b)["request"].clone();
    let id = req["id"].as_str().unwrap().to_owned();
    assert!(req["reference"].as_str().unwrap().starts_with("P-"));
    assert_eq!(req["pages"], 3);
    assert_eq!(req["status"], "en_attente");
    assert!(app.last_email_to("dg@ciacems.net").subject.contains("[Urgent]"));
    let (status, _, b) = submit(vec![("signer_id", dg_s.clone()), ("title", "Bon de commande".into())], ("bc.pdf", pdf(1))).await;
    assert_eq!(status, StatusCode::CREATED);
    let id2 = json_of(&b)["request"]["id"].as_str().unwrap().to_owned();
    let (_, _, b) = submit(vec![("signer_id", dg_s.clone()), ("title", "Convention de stage".into())], ("cs.pdf", pdf(2))).await;
    let id3 = json_of(&b)["request"]["id"].as_str().unwrap().to_owned();

    // The DG's list and dashboard.
    let mine = app.call("GET", "/api/signatures?vue=a_signer&status=en_attente", None, &dg, IP).await;
    assert_eq!(mine.body["requests"].as_array().unwrap().len(), 3);
    assert_eq!(mine.body["requests"][0]["id"], id.as_str(), "urgent first");
    assert_eq!(app.call("GET", "/api/dashboard", None, &dg, IP).await.body["to_sign"], 3);
    let (status, headers, bytes) = app.raw("GET", &format!("/api/signatures/{id}/file"), None, vec![], &dg).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["content-type"], "application/pdf");
    assert_eq!(bytes, original);

    // Only the designated signer decides, with the account password.
    let r = app.call("POST", "/api/signatures/sign", Some(json!({"ids": [id], "password": GOOD})), &cto, IP).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = app.call("POST", &format!("/api/signatures/{id2}/refuse"), Some(json!({"comment": "Non"})), &asst, IP).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = app.call("POST", "/api/signatures/sign", Some(json!({"ids": [id], "password": "mauvais mot de passe"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = app.call("POST", &format!("/api/signatures/{id2}/refuse"), Some(json!({"comment": "  "})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Signing two at once.
    let r = app.call("POST", "/api/signatures/sign", Some(json!({"ids": [id, id3], "password": GOOD, "comment": "Bon pour accord"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["signed"].as_array().unwrap().len(), 2);
    let detail = app.call("GET", &format!("/api/signatures/{id}"), None, &asst, IP).await;
    assert_eq!(detail.body["request"]["status"], "signe");
    let actions: Vec<&str> = detail.body["events"].as_array().unwrap().iter().map(|e| e["action"].as_str().unwrap()).collect();
    assert_eq!(actions, ["soumis", "signe"]);
    assert!(app.last_email_to("assistante@ciacems.net").subject.starts_with("Signé"));

    // The signed copy starts with the original, unchanged, and has one more page.
    let (status, _, signed) = app.raw("GET", &format!("/api/signatures/{id}/signed"), None, vec![], &asst).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(&signed[..original.len()], &original[..]);
    assert_eq!(hex::encode(Sha256::digest(&signed)), detail.body["request"]["signed_sha256"].as_str().unwrap());
    let doc = Document::load_mem(&signed).unwrap();
    assert_eq!(doc.get_pages().len(), 4);
    // Filed in Documents.
    let doc_id = detail.body["request"]["document_id"].as_str().unwrap();
    let d = app.call("GET", &format!("/api/documents/{doc_id}"), None, &asst, IP).await;
    assert_eq!(d.body["document"]["file_name"], "proposition (signé).pdf");
    assert_eq!(d.body["document"]["visibility"], "direction");

    // Signed twice: refused. Cancelled after signing: refused.
    let r = app.call("POST", "/api/signatures/sign", Some(json!({"ids": [id], "password": GOOD})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(app.call("POST", &format!("/api/signatures/{id}/cancel"), None, &asst, IP).await.status, StatusCode::CONFLICT);

    // Refusal, then a new version, then signature.
    let r = app.call("POST", &format!("/api/signatures/{id2}/refuse"), Some(json!({"comment": "Le montant est faux."})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert!(app.last_email_to("assistante@ciacems.net").body.contains("Le montant est faux."));
    let (ct, body) = multipart(&[("note", "Montant corrigé")], Some(("bc-v2.pdf", &pdf(2))));
    let (status, _, b) = app.raw("POST", &format!("/api/signatures/{id2}/version"), Some(&ct), body, &asst).await;
    assert_eq!(status, StatusCode::OK, "{:?}", json_of(&b));
    assert_eq!(json_of(&b)["request"]["version"], 2);
    app.logged("signature_refused", "Bon de commande").await;
    app.logged("signature_new_version", "Bon de commande").await;
    assert_eq!(json_of(&b)["request"]["status"], "en_attente");
    let r = app.call("POST", "/api/signatures/sign", Some(json!({"ids": [id2], "password": GOOD})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(app.call("GET", "/api/dashboard", None, &dg, IP).await.body["to_sign"], 0);
}

#[sqlx::test]
async fn parapheur_cancel(pool: PgPool) {
    let app = App::new(pool.clone(), |_| {});
    let dg_id = app.user("dg@ciacems.net", Role::Direction).await;
    app.user("assistante@ciacems.net", Role::Assistante).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, IP).await;
    let asst = app.sign_in("assistante@ciacems.net", GOOD, IP).await;
    let (ct, body) = multipart(&[("signer_id", &dg_id.to_string())], Some(("note.pdf", &pdf(1))));
    let (status, _, b) = app.raw("POST", "/api/signatures", Some(&ct), body, &asst).await;
    assert_eq!(status, StatusCode::CREATED);
    let id = json_of(&b)["request"]["id"].as_str().unwrap().to_owned();
    assert_eq!(json_of(&b)["request"]["title"], "note");
    assert_eq!(app.call("POST", &format!("/api/signatures/{id}/cancel"), None, &dg, IP).await.status, StatusCode::FORBIDDEN);
    assert_eq!(app.call("POST", &format!("/api/signatures/{id}/cancel"), None, &asst, IP).await.status, StatusCode::NO_CONTENT);
    app.logged("signature_requested", "note").await;
    app.logged("signature_cancelled", "note").await;
    let r = app.call("POST", "/api/signatures/sign", Some(json!({"ids": [id], "password": GOOD})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
}
