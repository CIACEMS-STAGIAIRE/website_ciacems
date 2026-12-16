//! « Mes sessions » and the administrator's journal.

mod common;

use axum::http::StatusCode;
use common::*;
use erp_api::users::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

const IP: &str = "10.8.0.1";

async fn sessions(app: &App, who: &str) -> Vec<Value> {
    let r = app.call("GET", "/api/auth/sessions", None, who, IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    r.body["sessions"].as_array().unwrap().clone()
}

fn other_id(list: &[Value]) -> String {
    list.iter().find(|s| s["is_current"] == false).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn alive(app: &App, who: &str) -> bool {
    app.call("GET", "/api/auth/me", None, who, IP).await.status == StatusCode::OK
}

#[sqlx::test]
async fn mes_sessions(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("a@ciacems.net", Role::Employe).await;
    let one = app.sign_in("a@ciacems.net", GOOD, IP).await;
    let _two = app.sign_in("a@ciacems.net", GOOD, IP).await;
    let list = sessions(&app, &one).await;
    assert_eq!(list.len(), 2);
    assert_eq!(list.iter().filter(|s| s["is_current"] == true).count(), 1);
    assert_eq!(list[0]["ip"], IP);
    assert_eq!(list[0]["office_network"], false);
    assert!(list[0]["last_seen_at"].is_string() && list[0]["created_at"].is_string());
}

#[sqlx::test]
async fn fermer_une_session(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("a@ciacems.net", Role::Employe).await;
    let one = app.sign_in("a@ciacems.net", GOOD, IP).await;
    let two = app.sign_in("a@ciacems.net", GOOD, IP).await;
    let list = sessions(&app, &one).await;
    let other = other_id(&list);
    let r = app
        .call(
            "DELETE",
            &format!("/api/auth/sessions/{other}"),
            None,
            &one,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    assert!(!alive(&app, &two).await);
    assert!(alive(&app, &one).await);
    assert_eq!(app.events("session_revoked").await.len(), 1);
    let current = list.iter().find(|s| s["is_current"] == true).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let r = app
        .call(
            "DELETE",
            &format!("/api/auth/sessions/{current}"),
            None,
            &one,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        r.body["error"],
        "Pour fermer cet appareil, déconnectez-vous."
    );
}

#[sqlx::test]
async fn fermer_les_autres(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("a@ciacems.net", Role::Employe).await;
    let one = app.sign_in("a@ciacems.net", GOOD, IP).await;
    let two = app.sign_in("a@ciacems.net", GOOD, IP).await;
    let three = app.sign_in("a@ciacems.net", GOOD, IP).await;
    let r = app
        .call("POST", "/api/auth/sessions/close-others", None, &one, IP)
        .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["closed"], 2);
    assert!(alive(&app, &one).await);
    assert!(!alive(&app, &two).await);
    assert!(!alive(&app, &three).await);
    assert_eq!(
        app.events("sessions_revoked_others").await,
        vec![Some("2 sessions".to_owned())]
    );
}

#[sqlx::test]
async fn fermer_la_session_d_un_autre(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("a@ciacems.net", Role::Employe).await;
    app.user("b@ciacems.net", Role::Employe).await;
    let a = app.sign_in("a@ciacems.net", GOOD, IP).await;
    let b = app.sign_in("b@ciacems.net", GOOD, IP).await;
    let b_id = sessions(&app, &b).await[0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let r = app
        .call(
            "DELETE",
            &format!("/api/auth/sessions/{b_id}"),
            None,
            &a,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert!(alive(&app, &b).await);
}

#[sqlx::test]
async fn journal_reserve_a_l_admin(pool: PgPool) {
    let app = App::new(pool, |_| {});
    for (email, role) in [
        ("dg@ciacems.net", Role::Direction),
        ("awa@ciacems.net", Role::Assistante),
        ("a@ciacems.net", Role::Employe),
    ] {
        app.user(email, role).await;
        let s = app.sign_in(email, GOOD, IP).await;
        assert_eq!(
            app.call("GET", "/api/admin/journal", None, &s, IP)
                .await
                .status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            app.call("GET", "/api/admin/journal/people", None, &s, IP)
                .await
                .status,
            StatusCode::FORBIDDEN
        );
    }
}

async fn journal(app: &App, who: &str, query: &str) -> (StatusCode, Value) {
    let r = app
        .call("GET", &format!("/api/admin/journal{query}"), None, who, IP)
        .await;
    (r.status, r.body)
}

#[sqlx::test]
async fn journal_filtres(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("root@ciacems.net", Role::Admin).await;
    let b_id = app.user("b@ciacems.net", Role::Employe).await;
    let root = app.sign_in("root@ciacems.net", GOOD, IP).await;
    let r = app
        .call(
            "POST",
            "/api/auth/login",
            Some(json!({"email": "b@ciacems.net", "password": "mauvais"})),
            "",
            IP,
        )
        .await;
    assert_ne!(r.status, StatusCode::OK);

    let (st, body) = journal(&app, &root, &format!("?user_id={b_id}")).await;
    assert_eq!(st, StatusCode::OK, "{body:?}");
    let events = body["events"].as_array().unwrap();
    assert!(!events.is_empty());
    assert!(events.iter().all(|e| e["user_id"] == json!(b_id)));
    assert!(events.iter().all(|e| e["person"] == "Test Personne"));

    let (_, body) = journal(&app, &root, "?group=connexions").await;
    let events = body["events"].as_array().unwrap();
    assert!(events.iter().any(|e| e["kind"] == "login_success"));
    assert!(events.iter().all(|e| e["group"] == "connexions"));
    assert!(events.iter().any(|e| e["kind"] == "login_failed"));

    let (st, body) = journal(&app, &root, "?group=foo").await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "Type inconnu.");

    sqlx::query("INSERT INTO auth_events (user_id, kind, ip, detail) VALUES ($1, 'document_deleted', '10.0.0.1', 'Contrat Zébulon — z.pdf')")
        .bind(b_id)
        .execute(&app.state.pool)
        .await
        .unwrap();
    let (_, body) = journal(&app, &root, "?q=z%C3%A9bulon").await;
    assert_eq!(body["events"].as_array().unwrap().len(), 1);
    assert_eq!(body["events"][0]["group"], "documents");

    let tomorrow = (time::OffsetDateTime::now_utc() + time::Duration::days(2)).date();
    let (_, body) = journal(&app, &root, &format!("?from={tomorrow}")).await;
    assert_eq!(body["events"].as_array().unwrap().len(), 0);

    // Pages of 50, newest first.
    sqlx::query("DELETE FROM auth_events")
        .execute(&app.state.pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO auth_events (kind, ip, detail, created_at) SELECT 'logout', '10.0.0.1', n::text, now() - n * interval '1 minute' FROM generate_series(1, 60) n")
        .execute(&app.state.pool)
        .await
        .unwrap();
    let (_, p1) = journal(&app, &root, "?page=1").await;
    assert_eq!(p1["events"].as_array().unwrap().len(), 50);
    assert_eq!(p1["has_more"], true);
    // The admin's own requests above added no line: only the 60 inserted.
    assert_eq!(p1["events"][0]["detail"], "1");
    let (_, p2) = journal(&app, &root, "?page=2").await;
    assert_eq!(p2["events"].as_array().unwrap().len(), 10);
    assert_eq!(p2["has_more"], false);

    let (st, people) = journal(&app, &root, "/people").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(people["people"].as_array().unwrap().len(), 2);
}

#[sqlx::test]
async fn journal_masque_le_coffre(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("root@ciacems.net", Role::Admin).await;
    let root = app.sign_in("root@ciacems.net", GOOD, IP).await;
    sqlx::query("INSERT INTO auth_events (kind, ip, detail) VALUES ('vault_item_added', '10.0.0.1', 'Banque SIB')")
        .execute(&app.state.pool)
        .await
        .unwrap();
    let (_, body) = journal(&app, &root, "?group=coffre").await;
    let events = body["events"].as_array().unwrap();
    assert_eq!(events.len(), 1);
    assert!(events[0]["detail"].is_null());
    assert_eq!(events[0]["kind"], "vault_item_added");
}

#[sqlx::test]
async fn trace_n_echoue_jamais(pool: PgPool) {
    let app = App::new(pool, |_| {});
    let id = app.user("a@ciacems.net", Role::Employe).await;
    let me = erp_api::auth::CurrentUser {
        session_id: uuid::Uuid::new_v4(),
        id,
        email: "a@ciacems.net".into(),
        full_name: "Test Personne".into(),
        role: "employe".into(),
        last_seen_at: time::OffsetDateTime::now_utc(),
    };
    let client = erp_api::security::client::Client {
        ip: "10.0.0.1".parse().unwrap(),
        user_agent: String::new(),
    };
    erp_api::journal::trace(&app.state, &me, &client, "document_deleted", "Pièce").await;
    assert_eq!(
        app.events("document_deleted").await,
        vec![Some("Pièce".to_owned())]
    );
    app.state.pool.close().await;
    // No panic, no error: the action it records has already succeeded.
    erp_api::journal::trace(&app.state, &me, &client, "document_deleted", "Pièce").await;
}

/// Account actions name the administrator who did them; the account concerned is in the detail.
#[sqlx::test]
async fn actions_sur_les_comptes_au_nom_de_l_admin(pool: PgPool) {
    let app = App::new(pool, |_| {});
    let root_id = app.user("root@ciacems.net", Role::Admin).await;
    let root = app.sign_in("root@ciacems.net", GOOD, IP).await;
    let r = app
        .call("POST", "/api/admin/users", Some(json!({"full_name": "Awa Koné", "email": "awa@ciacems.net", "role": "employe"})), &root, IP)
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let awa = r.body["id"].as_str().unwrap().to_owned();
    for action in ["invite", "disable", "enable", "unlock"] {
        let r = app.call("POST", &format!("/api/admin/users/{awa}/{action}"), None, &root, IP).await;
        assert_eq!(r.status, StatusCode::NO_CONTENT, "{action}: {:?}", r.body);
    }
    let (s, b) = journal(&app, &root, &format!("?user_id={root_id}&group=comptes")).await;
    assert_eq!(s, StatusCode::OK);
    let mut kinds: Vec<&str> = b["events"].as_array().unwrap().iter().map(|e| e["kind"].as_str().unwrap()).collect();
    kinds.sort();
    assert_eq!(kinds, ["invite_resent", "user_created", "user_disabled", "user_enabled", "user_unlocked"]);
    for e in b["events"].as_array().unwrap() {
        assert_eq!(e["person"], "Test Personne", "{e}");
        assert!(e["detail"].as_str().unwrap().contains("Awa Koné (awa@ciacems.net)"), "{e}");
    }
    app.logged("user_created", "Awa Koné (awa@ciacems.net) — rôle : employé").await;
}

/// Details read in French on the Journal page.
#[sqlx::test]
async fn details_en_francais(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("b@ciacems.net", Role::Employe).await;
    let r = app.call("POST", "/api/auth/password/forgot", Some(json!({"email": "b@ciacems.net"})), "", IP).await;
    assert!(r.status.is_success(), "{:?}", r.body);
    app.logged("reset_requested", "lien de réinitialisation").await;
    let r = app.call("POST", "/api/auth/login", Some(json!({"email": "b@ciacems.net", "password": GOOD})), "", IP).await;
    let challenge = common::cookie_header(&r.cookies);
    app.call("POST", "/api/auth/code", Some(json!({"code": "000000"})), &challenge, IP).await;
    app.logged("otp_failed", "essai 1").await;
}
