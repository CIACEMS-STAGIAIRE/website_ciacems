//! Document visibility: open filing, private, chosen people, direction, whole team.

mod common;

use axum::http::StatusCode;
use common::*;
use erp_api::users::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const IP: &str = "10.7.0.1";
const PDF: &[u8] = b"%PDF-1.4\n1 0 obj << >> endobj\ntrailer << >>\n%%EOF\n";

fn multipart(fields: &[(&str, &str)]) -> (String, Vec<u8>) {
    let boundary = "----erp-test-boundary";
    let mut body = Vec::new();
    for (k, v) in fields {
        body.extend_from_slice(
            format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n")
                .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"piece.pdf\"\r\nContent-Type: application/pdf\r\n\r\n")
            .as_bytes(),
    );
    body.extend_from_slice(PDF);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

struct Team {
    app: App,
    root: String,
    dg: String,
    awa: String,
    a: String,
    b: String,
    stag: String,
    b_id: Uuid,
    stag_id: Uuid,
}

async fn team(pool: PgPool) -> Team {
    let app = App::new(pool, |_| {});
    app.user("root@ciacems.net", Role::Admin).await;
    app.user("dg@ciacems.net", Role::Direction).await;
    app.user("awa@ciacems.net", Role::Assistante).await;
    app.user("a@ciacems.net", Role::Employe).await;
    let b_id = app.user("b@ciacems.net", Role::Employe).await;
    let stag_id = app.user("stag@ciacems.net", Role::Stagiaire).await;
    Team {
        root: app.sign_in("root@ciacems.net", GOOD, IP).await,
        dg: app.sign_in("dg@ciacems.net", GOOD, IP).await,
        awa: app.sign_in("awa@ciacems.net", GOOD, IP).await,
        a: app.sign_in("a@ciacems.net", GOOD, IP).await,
        b: app.sign_in("b@ciacems.net", GOOD, IP).await,
        stag: app.sign_in("stag@ciacems.net", GOOD, IP).await,
        app,
        b_id,
        stag_id,
    }
}

async fn file(app: &App, who: &str, fields: &[(&str, &str)]) -> (StatusCode, Value) {
    let (ct, body) = multipart(fields);
    let (st, _, out) = app
        .raw("POST", "/api/documents", Some(&ct), body, who)
        .await;
    (st, serde_json::from_slice(&out).unwrap_or(Value::Null))
}

async fn file_ok(app: &App, who: &str, fields: &[(&str, &str)]) -> String {
    let (st, body) = file(app, who, fields).await;
    assert_eq!(st, StatusCode::CREATED, "{body:?}");
    body["id"].as_str().unwrap().to_owned()
}

async fn get(app: &App, who: &str, id: &str) -> (StatusCode, Value) {
    let r = app
        .call("GET", &format!("/api/documents/{id}"), None, who, IP)
        .await;
    (r.status, r.body["document"].clone())
}

async fn get_file(app: &App, who: &str, id: &str) -> StatusCode {
    app.raw(
        "GET",
        &format!("/api/documents/{id}/file"),
        None,
        vec![],
        who,
    )
    .await
    .0
}

async fn listed(app: &App, who: &str, id: &str) -> bool {
    let r = app.call("GET", "/api/documents", None, who, IP).await;
    r.body["documents"]
        .as_array()
        .unwrap()
        .iter()
        .any(|d| d["id"] == id)
}

async fn count_rows(app: &App) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM documents")
        .fetch_one(&app.state.pool)
        .await
        .unwrap()
}

fn count_files(app: &App) -> usize {
    std::fs::read_dir(&app.state.config.documents_dir)
        .map(|d| d.count())
        .unwrap_or(0)
}

#[sqlx::test]
async fn depot_ouvert_a_tous(pool: PgPool) {
    let t = team(pool).await;
    let id = file_ok(&t.app, &t.a, &[]).await;
    assert_eq!(get(&t.app, &t.a, &id).await.1["visibility"], "prive");
    let id = file_ok(&t.app, &t.root, &[]).await;
    assert_eq!(get(&t.app, &t.root, &id).await.1["visibility"], "equipe");
}

#[sqlx::test]
async fn prive_invisible_meme_pour_l_admin(pool: PgPool) {
    let t = team(pool).await;
    let id = file_ok(&t.app, &t.a, &[("visibility", "prive")]).await;
    for who in [&t.b, &t.root, &t.dg] {
        assert!(!listed(&t.app, who, &id).await);
        assert_eq!(get(&t.app, who, &id).await.0, StatusCode::NOT_FOUND);
        assert_eq!(get_file(&t.app, who, &id).await, StatusCode::NOT_FOUND);
    }
    assert!(listed(&t.app, &t.a, &id).await);
    let (st, d) = get(&t.app, &t.a, &id).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(d["is_mine"], true);
    assert_eq!(d["can_edit"], true);
}

#[sqlx::test]
async fn personnes_choisies(pool: PgPool) {
    let t = team(pool).await;
    let b = t.b_id.to_string();
    let id = file_ok(
        &t.app,
        &t.a,
        &[("visibility", "personnes"), ("shared_with", &b)],
    )
    .await;
    assert!(listed(&t.app, &t.b, &id).await);
    let (st, d) = get(&t.app, &t.b, &id).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(d["can_edit"], false);
    assert_eq!(d["is_mine"], false);
    assert_eq!(
        d["shared_with"],
        json!([{"id": b, "full_name": "Test Personne"}])
    );
    assert_eq!(get_file(&t.app, &t.b, &id).await, StatusCode::OK);
    for who in [&t.stag, &t.root] {
        assert!(!listed(&t.app, who, &id).await);
        assert_eq!(get(&t.app, who, &id).await.0, StatusCode::NOT_FOUND);
        assert_eq!(get_file(&t.app, who, &id).await, StatusCode::NOT_FOUND);
    }
}

#[sqlx::test]
async fn retirer_une_personne(pool: PgPool) {
    let t = team(pool).await;
    let b = t.b_id.to_string();
    let id = file_ok(
        &t.app,
        &t.a,
        &[("visibility", "personnes"), ("shared_with", &b)],
    )
    .await;
    let r = t
        .app
        .call(
            "PUT",
            &format!("/api/documents/{id}"),
            Some(json!({"title": "Pièce", "visibility": "personnes", "shared_with": [t.stag_id]})),
            &t.a,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    assert_eq!(get_file(&t.app, &t.b, &id).await, StatusCode::NOT_FOUND);
    assert_eq!(get_file(&t.app, &t.stag, &id).await, StatusCode::OK);
    let r = t
        .app
        .call(
            "PUT",
            &format!("/api/documents/{id}"),
            Some(json!({"title": "Pièce", "visibility": "prive"})),
            &t.a,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM document_shares")
        .fetch_one(&t.app.state.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
    assert_eq!(get_file(&t.app, &t.stag, &id).await, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn personnes_choisies_valides(pool: PgPool) {
    let t = team(pool).await;
    let rows = count_rows(&t.app).await;
    let files = count_files(&t.app);
    let refused = |st: StatusCode, body: Value, msg: &str| {
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{body:?}");
        assert_eq!(body["error"], msg);
    };
    let (st, body) = file(&t.app, &t.a, &[("visibility", "personnes")]).await;
    refused(st, body, "Choisissez au moins une personne.");
    let unknown = Uuid::new_v4().to_string();
    let (st, body) = file(
        &t.app,
        &t.a,
        &[("visibility", "personnes"), ("shared_with", &unknown)],
    )
    .await;
    refused(st, body, "Personne introuvable ou désactivée.");
    sqlx::query("UPDATE users SET is_active = false WHERE id = $1")
        .bind(t.b_id)
        .execute(&t.app.state.pool)
        .await
        .unwrap();
    let b = t.b_id.to_string();
    let (st, body) = file(
        &t.app,
        &t.a,
        &[("visibility", "personnes"), ("shared_with", &b)],
    )
    .await;
    refused(st, body, "Personne introuvable ou désactivée.");
    let many: Vec<String> = (0..51).map(|_| Uuid::new_v4().to_string()).collect();
    let mut fields = vec![("visibility", "personnes")];
    fields.extend(many.iter().map(|u| ("shared_with", u.as_str())));
    let (st, body) = file(&t.app, &t.a, &fields).await;
    refused(st, body, "50 personnes au plus.");
    assert_eq!(count_rows(&t.app).await, rows);
    assert_eq!(count_files(&t.app), files);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM document_shares")
        .fetch_one(&t.app.state.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test]
async fn qui_modifie(pool: PgPool) {
    let t = team(pool).await;
    let edit = |id: &str, vis: &str| {
        (
            format!("/api/documents/{id}"),
            json!({"title": "Modifié", "visibility": vis}),
        )
    };
    let b = t.b_id.to_string();
    let shared = file_ok(
        &t.app,
        &t.a,
        &[("visibility", "personnes"), ("shared_with", &b)],
    )
    .await;
    let (p, body) = edit(&shared, "personnes");
    let mut body = body;
    body["shared_with"] = json!([t.b_id]);
    assert_eq!(
        t.app.call("PUT", &p, Some(body), &t.b, IP).await.status,
        StatusCode::FORBIDDEN
    );

    let team_doc = file_ok(&t.app, &t.a, &[("visibility", "equipe")]).await;
    let (p, body) = edit(&team_doc, "equipe");
    assert_eq!(
        t.app.call("PUT", &p, Some(body), &t.awa, IP).await.status,
        StatusCode::NO_CONTENT
    );
    let dir_doc = file_ok(&t.app, &t.a, &[("visibility", "direction")]).await;
    let (p, body) = edit(&dir_doc, "direction");
    assert_eq!(
        t.app.call("PUT", &p, Some(body), &t.awa, IP).await.status,
        StatusCode::NO_CONTENT
    );
    let private = file_ok(&t.app, &t.a, &[("visibility", "prive")]).await;
    let (p, body) = edit(&private, "prive");
    assert_eq!(
        t.app.call("PUT", &p, Some(body), &t.awa, IP).await.status,
        StatusCode::NOT_FOUND
    );
    let awa_doc = file_ok(&t.app, &t.awa, &[("visibility", "equipe")]).await;
    let (p, body) = edit(&awa_doc, "equipe");
    assert_eq!(
        t.app.call("PUT", &p, Some(body), &t.a, IP).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(get(&t.app, &t.a, &awa_doc).await.1["can_edit"], false);
    assert_eq!(get(&t.app, &t.awa, &team_doc).await.1["can_edit"], true);
    // Only the author makes a document private or reserved to chosen people.
    let (p, body) = edit(&team_doc, "prive");
    let r = t.app.call("PUT", &p, Some(body), &t.awa, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{:?}", r.body);
    assert_eq!(get(&t.app, &t.a, &team_doc).await.1["visibility"], "equipe");
}

#[sqlx::test]
async fn direction_inchangee(pool: PgPool) {
    let t = team(pool).await;
    let id = file_ok(&t.app, &t.awa, &[("visibility", "direction")]).await;
    for who in [&t.root, &t.dg, &t.awa] {
        assert!(listed(&t.app, who, &id).await);
        assert_eq!(get_file(&t.app, who, &id).await, StatusCode::OK);
    }
    for who in [&t.a, &t.b, &t.stag] {
        assert!(!listed(&t.app, who, &id).await);
        assert_eq!(get(&t.app, who, &id).await.0, StatusCode::NOT_FOUND);
    }
}

#[sqlx::test]
async fn suppression_admin_seulement_si_visible(pool: PgPool) {
    let t = team(pool).await;
    let team_doc = file_ok(&t.app, &t.a, &[("visibility", "equipe")]).await;
    assert_eq!(
        t.app
            .call(
                "DELETE",
                &format!("/api/documents/{team_doc}"),
                None,
                &t.root,
                IP
            )
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    let private = file_ok(&t.app, &t.a, &[("visibility", "prive")]).await;
    assert_eq!(
        t.app
            .call(
                "DELETE",
                &format!("/api/documents/{private}"),
                None,
                &t.root,
                IP
            )
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert!(t.app.state.config.documents_dir.join(&private).exists());
    assert_eq!(
        t.app
            .call(
                "DELETE",
                &format!("/api/documents/{private}"),
                None,
                &t.a,
                IP
            )
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    let r = t
        .app
        .call(
            "PUT",
            &format!("/api/documents/{private}"),
            Some(json!({"title": "Pièce", "visibility": "prive", "is_archived": true})),
            &t.a,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn filtre_mes_documents(pool: PgPool) {
    let t = team(pool).await;
    let mine = file_ok(&t.app, &t.a, &[("visibility", "equipe")]).await;
    file_ok(&t.app, &t.b, &[("visibility", "equipe")]).await;
    let all = t.app.call("GET", "/api/documents", None, &t.a, IP).await;
    assert_eq!(all.body["documents"].as_array().unwrap().len(), 2);
    let r = t
        .app
        .call("GET", "/api/documents?mine=true", None, &t.a, IP)
        .await;
    let docs = r.body["documents"].as_array().unwrap();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0]["id"], mine);
}

#[sqlx::test]
async fn destinataires(pool: PgPool) {
    let t = team(pool).await;
    sqlx::query("UPDATE users SET is_active = false WHERE id = $1")
        .bind(t.b_id)
        .execute(&t.app.state.pool)
        .await
        .unwrap();
    let r = t
        .app
        .call("GET", "/api/documents/destinataires", None, &t.stag, IP)
        .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let people = r.body["people"].as_array().unwrap();
    assert_eq!(people.len(), 4, "admin, DG, assistante, A");
    assert!(
        people
            .iter()
            .all(|p| p["id"] != json!(t.stag_id) && p["id"] != json!(t.b_id))
    );
    assert!(people[0]["full_name"].is_string());
    assert!(people[0].get("job_title").is_some());
}

#[sqlx::test]
async fn compteur_sans_les_prives(pool: PgPool) {
    let t = team(pool).await;
    let b = t.b_id.to_string();
    file_ok(&t.app, &t.a, &[("visibility", "prive")]).await;
    file_ok(
        &t.app,
        &t.a,
        &[("visibility", "personnes"), ("shared_with", &b)],
    )
    .await;
    assert_eq!(
        erp_api::modules::documents::recent_count(&t.app.state)
            .await
            .unwrap(),
        0
    );
    file_ok(&t.app, &t.a, &[("visibility", "equipe")]).await;
    file_ok(&t.app, &t.awa, &[("visibility", "direction")]).await;
    assert_eq!(
        erp_api::modules::documents::recent_count(&t.app.state)
            .await
            .unwrap(),
        2
    );
}

#[sqlx::test]
async fn personne_desactivee_ne_bloque_pas(pool: PgPool) {
    let t = team(pool).await;
    let (b, s) = (t.b_id.to_string(), t.stag_id.to_string());
    let id = file_ok(&t.app, &t.a, &[("visibility", "personnes"), ("shared_with", &b), ("shared_with", &s)]).await;
    sqlx::query("UPDATE users SET is_active = false WHERE id = $1").bind(t.b_id).execute(&t.app.state.pool).await.unwrap();
    // The deactivated person no longer shows among the chosen people.
    let d = get(&t.app, &t.a, &id).await.1;
    assert_eq!(d["shared_with"], json!([{"id": s, "full_name": "Test Personne"}]));
    // An older copy of the list, still holding them, does not block archiving.
    let r = t
        .app
        .call(
            "PUT",
            &format!("/api/documents/{id}"),
            Some(json!({"title": "Pièce", "visibility": "personnes", "shared_with": [t.b_id, t.stag_id], "is_archived": true})),
            &t.a,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    // A deactivated person newly added is still refused.
    let other = file_ok(&t.app, &t.a, &[("visibility", "personnes"), ("shared_with", &s)]).await;
    let r = t
        .app
        .call("PUT", &format!("/api/documents/{other}"), Some(json!({"title": "Pièce", "visibility": "personnes", "shared_with": [t.b_id, t.stag_id]})), &t.a, IP)
        .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn actions_tracees(pool: PgPool) {
    let t = team(pool).await;
    let id = file_ok(&t.app, &t.a, &[("title", "Contrat SIB"), ("visibility", "prive")]).await;
    t.app.logged("document_uploaded", "Contrat SIB — Privé").await;
    let path = format!("/api/documents/{id}");
    let r = t.app.call("PUT", &path, Some(json!({"title": "Contrat SIB", "visibility": "equipe"})), &t.a, IP).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    t.app.logged("document_updated", "visibilité : Privé → Équipe").await;
    let r = t.app.call("PUT", &path, Some(json!({"title": "Contrat SIB", "visibility": "equipe", "is_archived": true})), &t.a, IP).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    t.app.logged("document_archived", "Contrat SIB").await;
    let r = t.app.call("PUT", &path, Some(json!({"title": "Contrat SIB", "visibility": "equipe", "is_archived": false})), &t.a, IP).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    t.app.logged("document_restored", "Contrat SIB").await;
    assert_eq!(t.app.call("DELETE", &path, None, &t.root, IP).await.status, StatusCode::NO_CONTENT);
    t.app.logged("document_deleted", "Contrat SIB — piece.pdf").await;
}
