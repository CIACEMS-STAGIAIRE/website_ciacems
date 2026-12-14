//! End-to-end tests of authentication against a real PostgreSQL database.
//! `#[sqlx::test]` creates a fresh database per test from DATABASE_URL.

mod common;

use std::net::SocketAddr;

use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use common::*;
use erp_api::users::Role;
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt;

#[sqlx::test]
async fn full_sign_in_with_email_code(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("awa@ciacems.net", Role::Assistante).await;

    let session = app.sign_in("Awa@CIACEMS.net", GOOD, "10.0.0.1").await;
    let me = app.call("GET", "/api/auth/me", None, &session, "10.0.0.1").await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body["user"]["role"], "assistante");

    let out = app.call("POST", "/api/auth/logout", None, &session, "10.0.0.1").await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);
    let me = app.call("GET", "/api/auth/me", None, &session, "10.0.0.1").await;
    assert_eq!(me.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn password_alone_gives_no_session(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("kone@ciacems.net", Role::Employe).await;
    let r = app.call("POST", "/api/auth/login", Some(json!({"email": "kone@ciacems.net", "password": GOOD})), "", "10.0.0.1").await;
    assert_eq!(r.body["status"], "code_required");
    assert!(r.cookies.iter().all(|(k, _)| k != "erp_session"));
}

#[sqlx::test]
async fn wrong_codes_burn_the_challenge(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("kone@ciacems.net", Role::Employe).await;
    let r = app.call("POST", "/api/auth/login", Some(json!({"email": "kone@ciacems.net", "password": GOOD})), "", "10.0.0.1").await;
    let challenge = cookie_header(&r.cookies);
    let good = code_in(&app.last_email_to("kone@ciacems.net"));
    let wrong = if good == "000000" { "111111" } else { "000000" };
    for _ in 0..4 {
        let r = app.call("POST", "/api/auth/code", Some(json!({"code": wrong})), &challenge, "10.0.0.1").await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let r = app.call("POST", "/api/auth/code", Some(json!({"code": wrong})), &challenge, "10.0.0.1").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    // Even the right code no longer works.
    let r = app.call("POST", "/api/auth/code", Some(json!({"code": good})), &challenge, "10.0.0.1").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn three_attempts_per_minute_per_account_from_any_ip(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("dg@ciacems.net", Role::Direction).await;
    for (i, ip) in ["10.0.1.1", "10.0.1.2", "10.0.1.3"].iter().enumerate() {
        let r = app.call("POST", "/api/auth/login", Some(json!({"email": "dg@ciacems.net", "password": "mauvais-mot-de-passe"})), "", ip).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "attempt {i}");
    }
    // 4th attempt, from yet another IP and with the right password: refused.
    let r = app.call("POST", "/api/auth/login", Some(json!({"email": "dg@ciacems.net", "password": GOOD})), "", "10.0.1.4").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
}

#[sqlx::test]
async fn failures_from_one_ip_are_blocked_across_accounts(pool: PgPool) {
    let app = App::new(pool, |_| {});
    for i in 0..3 {
        let r = app
            .call("POST", "/api/auth/login", Some(json!({"email": format!("x{i}@ciacems.net"), "password": "nope-nope-nope"})), "", "10.0.2.1")
            .await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    }
    let r = app.call("POST", "/api/auth/login", Some(json!({"email": "x9@ciacems.net", "password": "nope"})), "", "10.0.2.1").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    // A colleague behind another IP is not affected.
    app.user("awa@ciacems.net", Role::Assistante).await;
    app.sign_in("awa@ciacems.net", GOOD, "10.0.2.2").await;
}

#[sqlx::test]
async fn successful_logins_do_not_block_a_shared_office_ip(pool: PgPool) {
    let app = App::new(pool, |_| {});
    for n in 0..5 {
        let email = format!("p{n}@ciacems.net");
        app.user(&email, Role::Employe).await;
        app.sign_in(&email, GOOD, "196.47.1.1").await;
    }
}

#[sqlx::test]
async fn account_locks_after_repeated_failures(pool: PgPool) {
    // Loosen the per-minute limits so the lockout itself is exercised.
    let app = App::new(pool.clone(), |c| {
        c.limits.login_per_account_per_minute = 100;
        c.limits.login_failures_per_ip_per_minute = 100;
        c.limits.lockout_threshold = 5;
    });
    app.user("dg@ciacems.net", Role::Direction).await;
    for i in 0..5 {
        let ip = format!("10.0.3.{i}");
        let r = app.call("POST", "/api/auth/login", Some(json!({"email": "dg@ciacems.net", "password": "faux-faux-faux"})), "", &ip).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    }
    assert!(app.last_email_to("dg@ciacems.net").subject.contains("verrouillé"));
    let r = app.call("POST", "/api/auth/login", Some(json!({"email": "dg@ciacems.net", "password": GOOD})), "", "10.0.3.99").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    let locked: (i32,) = sqlx::query_as("SELECT lock_level FROM users WHERE email = 'dg@ciacems.net'").fetch_one(&pool).await.unwrap();
    assert_eq!(locked.0, 1);
}

#[sqlx::test]
async fn unknown_and_known_accounts_answer_the_same(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("awa@ciacems.net", Role::Assistante).await;
    let a = app.call("POST", "/api/auth/login", Some(json!({"email": "awa@ciacems.net", "password": "mauvais-12345"})), "", "10.0.4.1").await;
    let b = app.call("POST", "/api/auth/login", Some(json!({"email": "personne@ciacems.net", "password": "mauvais-12345"})), "", "10.0.4.2").await;
    assert_eq!(a.status, b.status);
    assert_eq!(a.body, b.body);

    let a = app.call("POST", "/api/auth/password/forgot", Some(json!({"email": "awa@ciacems.net"})), "", "10.0.4.3").await;
    let b = app.call("POST", "/api/auth/password/forgot", Some(json!({"email": "personne@ciacems.net"})), "", "10.0.4.4").await;
    assert_eq!(a.status, StatusCode::ACCEPTED);
    assert_eq!((a.status, a.body), (b.status, b.body));
    assert_eq!(app.emails_to("personne@ciacems.net"), 0);
}

#[sqlx::test]
async fn reset_link_works_once_and_closes_sessions(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("awa@ciacems.net", Role::Assistante).await;
    let old_session = app.sign_in("awa@ciacems.net", GOOD, "10.0.5.1").await;

    app.call("POST", "/api/auth/password/forgot", Some(json!({"email": "awa@ciacems.net"})), "", "10.0.5.1").await;
    let mail = app.last_email_to("awa@ciacems.net");
    assert!(mail.body.contains("http://localhost:5174/reinitialiser#token="));
    let token = mail.body.split("#token=").nth(1).unwrap().split_whitespace().next().unwrap().to_owned();

    let weak = app.call("POST", "/api/auth/password/set", Some(json!({"token": token, "password": "court"})), "", "10.0.5.1").await;
    assert_eq!(weak.status, StatusCode::UNPROCESSABLE_ENTITY);
    let new_password = "Nouveau-Mot-De-Passe-77";
    let ok = app.call("POST", "/api/auth/password/set", Some(json!({"token": token, "password": new_password})), "", "10.0.5.1").await;
    assert_eq!(ok.status, StatusCode::OK);
    let again = app.call("POST", "/api/auth/password/set", Some(json!({"token": token, "password": new_password})), "", "10.0.5.1").await;
    assert_eq!(again.status, StatusCode::UNPROCESSABLE_ENTITY);

    let me = app.call("GET", "/api/auth/me", None, &old_session, "10.0.5.1").await;
    assert_eq!(me.status, StatusCode::UNAUTHORIZED);
    app.sign_in("awa@ciacems.net", new_password, "10.0.5.2").await;
}

#[sqlx::test]
async fn change_password_requires_the_current_one(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("kone@ciacems.net", Role::Employe).await;
    let phone = app.sign_in("kone@ciacems.net", GOOD, "10.0.6.1").await;
    let laptop = app.sign_in("kone@ciacems.net", GOOD, "10.0.6.2").await;

    let bad = app
        .call("POST", "/api/auth/password/change", Some(json!({"current_password": "faux", "new_password": "Autre-Mot-De-Passe-88"})), &laptop, "10.0.6.2")
        .await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
    let ok = app
        .call("POST", "/api/auth/password/change", Some(json!({"current_password": GOOD, "new_password": "Autre-Mot-De-Passe-88"})), &laptop, "10.0.6.2")
        .await;
    assert_eq!(ok.status, StatusCode::OK, "{:?}", ok.body);
    assert_eq!(app.call("GET", "/api/auth/me", None, &laptop, "10.0.6.2").await.status, StatusCode::OK);
    assert_eq!(app.call("GET", "/api/auth/me", None, &phone, "10.0.6.1").await.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn only_the_admin_creates_accounts(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("cto@ciacems.net", Role::Admin).await;
    app.user("dg@ciacems.net", Role::Direction).await;
    let admin = app.sign_in("cto@ciacems.net", GOOD, "10.0.7.1").await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, "10.0.7.2").await;
    let body = json!({"email": "stagiaire@ciacems.net", "full_name": "Yao Stagiaire", "role": "stagiaire"});

    let r = app.call("POST", "/api/admin/users", Some(body.clone()), &dg, "10.0.7.2").await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = app.call("POST", "/api/admin/users", Some(body.clone()), &admin, "10.0.7.1").await;
    assert_eq!(r.status, StatusCode::CREATED);
    assert!(app.last_email_to("stagiaire@ciacems.net").body.contains("/bienvenue#token="));
    let r = app.call("POST", "/api/admin/users", Some(body), &admin, "10.0.7.1").await;
    assert_eq!(r.status, StatusCode::CONFLICT);

    let list = app.call("GET", "/api/admin/users", None, &admin, "10.0.7.1").await;
    assert_eq!(list.body["users"].as_array().unwrap().len(), 3);

    // Disabling closes the account's sessions at once.
    let dg_id = list.body["users"].as_array().unwrap().iter().find(|u| u["email"] == "dg@ciacems.net").unwrap()["id"].as_str().unwrap().to_owned();
    let r = app.call("POST", &format!("/api/admin/users/{dg_id}/disable"), None, &admin, "10.0.7.1").await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert_eq!(app.call("GET", "/api/auth/me", None, &dg, "10.0.7.2").await.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn writes_from_another_origin_are_refused(pool: PgPool) {
    let app = App::new(pool, |_| {});
    let mut req = Request::builder()
        .method("POST")
        .uri("/api/auth/login")
        .header(header::ORIGIN, "https://evil.example")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({"email": "a@b.co", "password": "x"}).to_string()))
        .unwrap();
    req.extensions_mut().insert(ConnectInfo("10.0.8.1:1".parse::<SocketAddr>().unwrap()));
    let res = app.router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn link_tells_its_account_without_using_it(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("awa@ciacems.net", Role::Assistante).await;
    app.call("POST", "/api/auth/password/forgot", Some(json!({"email": "awa@ciacems.net"})), "", "10.0.5.1").await;
    let mail = app.last_email_to("awa@ciacems.net");
    let token = mail.body.split("#token=").nth(1).unwrap().split_whitespace().next().unwrap().to_owned();

    // The page needs the account email so the browser files the new password under it.
    let info = app.call("POST", "/api/auth/password/token", Some(json!({"token": token})), "", "10.0.5.1").await;
    assert_eq!(info.status, StatusCode::OK);
    assert_eq!(info.body["email"], "awa@ciacems.net");

    // Asking does not use the link up.
    let ok = app.call("POST", "/api/auth/password/set", Some(json!({"token": token, "password": "Nouveau-Mot-De-Passe-77"})), "", "10.0.5.1").await;
    assert_eq!(ok.status, StatusCode::OK);

    // A used or unknown link tells nothing.
    let used = app.call("POST", "/api/auth/password/token", Some(json!({"token": token})), "", "10.0.5.1").await;
    assert_eq!(used.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(used.body.get("email").is_none());
    let unknown = app.call("POST", "/api/auth/password/token", Some(json!({"token": "inconnu"})), "", "10.0.5.1").await;
    assert_eq!(unknown.status, StatusCode::UNPROCESSABLE_ENTITY);
}
