//! Lot 4: personal shortcuts and the direction's vault.

mod common;

use std::time::Duration;

use axum::http::StatusCode;
use common::*;
use erp_api::users::Role;
use serde_json::json;
use sqlx::PgPool;

const IP: &str = "10.4.0.1";
const PHRASE: &str = "le baobab garde nos secrets";
const PIN: &str = "482913";

async fn setup_vault(app: &App, s: &str) -> String {
    let r = app
        .call("POST", "/api/vault/setup", Some(json!({"account_password": GOOD, "passphrase": PHRASE, "pin": PIN})), s, IP)
        .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    r.body["recovery_code"].as_str().unwrap().to_owned()
}

async fn state(app: &App, s: &str) -> String {
    app.call("GET", "/api/vault", None, s, IP).await.body["state"].as_str().unwrap().to_owned()
}

#[sqlx::test]
async fn vault_lifecycle(pool: PgPool) {
    let app = App::new(pool.clone(), |_| {});
    app.user("dg@ciacems.net", Role::Direction).await;
    app.user("cto@ciacems.net", Role::Admin).await;
    app.user("kone@ciacems.net", Role::Employe).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, IP).await;
    let cto = app.sign_in("cto@ciacems.net", GOOD, IP).await;
    let kone = app.sign_in("kone@ciacems.net", GOOD, IP).await;

    // Only the direction and the administrator have a vault.
    assert_eq!(app.call("GET", "/api/vault", None, &kone, IP).await.status, StatusCode::FORBIDDEN);
    let st = app.call("GET", "/api/vault", None, &dg, IP).await;
    assert_eq!(st.body["configured"], true);
    assert_eq!(st.body["initialized"], false);

    // Creation rules.
    let bad = |body| app.call("POST", "/api/vault/setup", Some(body), &dg, IP);
    let r = bad(json!({"account_password": GOOD, "passphrase": PHRASE, "pin": "123456"})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = bad(json!({"account_password": GOOD, "passphrase": "court", "pin": PIN})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = bad(json!({"account_password": "pas le bon mot de passe", "passphrase": PHRASE, "pin": PIN})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = bad(json!({"account_password": GOOD, "passphrase": GOOD, "pin": PIN})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let code = setup_vault(&app, &dg).await;
    assert_eq!(code.len(), 29);
    assert_eq!(state(&app, &dg).await, "open");
    assert_eq!(app.call("POST", "/api/vault/setup", Some(json!({"account_password": GOOD, "passphrase": PHRASE, "pin": PIN})), &dg, IP).await.status, StatusCode::CONFLICT);

    // Items: the list never carries the password; revealing it is a separate, logged call.
    let r = app
        .call(
            "POST",
            "/api/vault/items",
            Some(json!({"kind": "acces", "title": "Banque Atlantique", "username": "ciacems-dg", "password": "S3cret-Banque!", "url": "https://www.banqueatlantique.net"})),
            &dg,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let item = r.body["id"].as_str().unwrap().to_owned();
    let list = app.call("GET", "/api/vault/items", None, &dg, IP).await;
    assert_eq!(list.body["items"][0]["title"], "Banque Atlantique");
    assert_eq!(list.body["items"][0]["has_password"], true);
    assert!(list.body["items"][0].get("password").is_none());
    let secret = app.call("POST", &format!("/api/vault/items/{item}/secret"), None, &dg, IP).await;
    assert_eq!(secret.body["password"], "S3cret-Banque!");
    let bad_url = app.call("POST", "/api/vault/items", Some(json!({"kind": "acces", "title": "x", "url": "javascript:alert(1)"})), &dg, IP).await;
    assert_eq!(bad_url.status, StatusCode::UNPROCESSABLE_ENTITY);
    // Editing without a password keeps it.
    let r = app.call("PUT", &format!("/api/vault/items/{item}"), Some(json!({"kind": "acces", "title": "Banque Atlantique CI"})), &dg, IP).await;
    assert_eq!(r.body["has_password"], true);

    // Nothing readable in the database.
    let raw: Vec<u8> = sqlx::query_scalar("SELECT ciphertext FROM vault_items").fetch_one(&pool).await.unwrap();
    let raw = String::from_utf8_lossy(&raw);
    assert!(!raw.contains("Banque") && !raw.contains("S3cret"));

    // Other people see nothing, even the administrator.
    assert_eq!(app.call("POST", &format!("/api/vault/items/{item}/secret"), None, &cto, IP).await.status, StatusCode::LOCKED);
    setup_vault(&app, &cto).await;
    assert_eq!(app.call("POST", &format!("/api/vault/items/{item}/secret"), None, &cto, IP).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.call("GET", "/api/vault/items", None, &cto, IP).await.body["items"].as_array().unwrap().len(), 0);

    // Lock, then reopen with the PIN.
    app.call("POST", "/api/vault/lock", None, &dg, IP).await;
    assert_eq!(state(&app, &dg).await, "pin");
    assert_eq!(app.call("GET", "/api/vault/items", None, &dg, IP).await.status, StatusCode::LOCKED);
    assert_eq!(app.call("POST", "/api/vault/unlock-pin", Some(json!({"pin": "000111"})), &dg, IP).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(app.call("POST", "/api/vault/unlock-pin", Some(json!({"pin": PIN})), &dg, IP).await.status, StatusCode::NO_CONTENT);
    assert_eq!(app.call("GET", "/api/vault/items", None, &dg, IP).await.status, StatusCode::OK);

    // Three wrong PINs: the passphrase is required again.
    app.call("POST", "/api/vault/lock", None, &dg, IP).await;
    for _ in 0..3 {
        app.call("POST", "/api/vault/unlock-pin", Some(json!({"pin": "000111"})), &dg, IP).await;
    }
    assert_eq!(state(&app, &dg).await, "locked");
    assert_eq!(app.call("POST", "/api/vault/unlock-pin", Some(json!({"pin": PIN})), &dg, IP).await.status, StatusCode::LOCKED);
    // Right passphrase, wrong PIN: refused.
    let r = app.call("POST", "/api/vault/unlock", Some(json!({"passphrase": PHRASE, "pin": "000111"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = app.call("POST", "/api/vault/unlock", Some(json!({"passphrase": PHRASE, "pin": PIN})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    assert_eq!(state(&app, &dg).await, "open");

    // A new sign-in session starts locked; signing out forgets the vault.
    let dg2 = app.sign_in("dg@ciacems.net", GOOD, "10.4.0.2").await;
    assert_eq!(state(&app, &dg2).await, "locked");
    app.call("POST", "/api/auth/logout", None, &dg, IP).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, "10.4.0.3").await;
    assert_eq!(state(&app, &dg).await, "locked");

    // Journal.
    app.call("POST", "/api/vault/unlock", Some(json!({"passphrase": PHRASE, "pin": PIN})), &dg, IP).await;
    let ev = app.call("GET", "/api/vault/events", None, &dg, IP).await;
    let kinds: Vec<&str> = ev.body["events"].as_array().unwrap().iter().map(|e| e["kind"].as_str().unwrap()).collect();
    for k in ["vault_created", "vault_reveal", "vault_pin_failed", "vault_opened", "vault_unlock_failed"] {
        assert!(kinds.contains(&k), "{k} missing in {kinds:?}");
    }

    // Five wrong passphrases in a row lock it, and the owner is told.
    app.call("POST", "/api/vault/lock", None, &dg2, IP).await;
    let mut last = StatusCode::OK;
    for _ in 0..5 {
        last = app.call("POST", "/api/vault/unlock", Some(json!({"passphrase": "mauvaise phrase secrete", "pin": PIN})), &dg2, IP).await.status;
    }
    assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
    assert!(app.last_email_to("dg@ciacems.net").subject.contains("bloqué"));
    // Even the right passphrase waits, and open sessions were closed.
    let r = app.call("POST", "/api/vault/unlock", Some(json!({"passphrase": PHRASE, "pin": PIN})), &dg2, IP).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(state(&app, &dg).await, "locked");
}

#[sqlx::test]
async fn vault_recovery_and_settings(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("dg@ciacems.net", Role::Direction).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, IP).await;
    let first_code = setup_vault(&app, &dg).await;
    app.call("POST", "/api/vault/items", Some(json!({"kind": "note", "title": "Code coffre agence", "notes": "4471"})), &dg, IP).await;

    // Change the PIN.
    let r = app.call("POST", "/api/vault/pin", Some(json!({"current_pin": "000111", "new_pin": "735142"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = app.call("POST", "/api/vault/pin", Some(json!({"current_pin": PIN, "new_pin": "735142"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    app.call("POST", "/api/vault/lock", None, &dg, IP).await;
    assert_eq!(app.call("POST", "/api/vault/unlock-pin", Some(json!({"pin": "735142"})), &dg, IP).await.status, StatusCode::NO_CONTENT);

    // Change the passphrase: a new recovery code replaces the old one.
    let r = app
        .call("POST", "/api/vault/passphrase", Some(json!({"current_passphrase": PHRASE, "new_passphrase": "une autre phrase bien longue"})), &dg, IP)
        .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let second_code = r.body["recovery_code"].as_str().unwrap().to_owned();
    assert_ne!(first_code, second_code);

    // Recovery with the old code fails, with the new one (typed loosely) it works.
    let r = app
        .call("POST", "/api/vault/recover", Some(json!({"recovery_code": first_code, "new_passphrase": "phrase de secours numero un", "new_pin": "246813"})), &dg, IP)
        .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let typed = second_code.to_lowercase().replace('-', " ");
    let r = app
        .call("POST", "/api/vault/recover", Some(json!({"recovery_code": typed, "new_passphrase": "phrase de secours numero un", "new_pin": "246813"})), &dg, IP)
        .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert!(app.last_email_to("dg@ciacems.net").subject.contains("clé de secours"));
    // Contents survived.
    let list = app.call("GET", "/api/vault/items", None, &dg, IP).await;
    assert_eq!(list.body["items"][0]["notes"], "4471");
    app.call("POST", "/api/vault/lock", None, &dg, IP).await;
    assert_eq!(app.call("POST", "/api/vault/unlock-pin", Some(json!({"pin": "246813"})), &dg, IP).await.status, StatusCode::NO_CONTENT);

    // Erasing needs the account password and the word EFFACER.
    let r = app.call("POST", "/api/vault/reset", Some(json!({"account_password": GOOD, "confirm": "oui"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = app.call("POST", "/api/vault/reset", Some(json!({"account_password": GOOD, "confirm": "EFFACER"})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let st = app.call("GET", "/api/vault", None, &dg, IP).await;
    assert_eq!(st.body["initialized"], false);
}

#[sqlx::test]
async fn vault_locks_itself_when_idle(pool: PgPool) {
    let app = App::new(pool, |c| c.vault_idle = Duration::from_millis(600));
    app.user("dg@ciacems.net", Role::Direction).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, IP).await;
    setup_vault(&app, &dg).await;
    assert_eq!(app.call("GET", "/api/vault/items", None, &dg, IP).await.status, StatusCode::OK);
    tokio::time::sleep(Duration::from_millis(900)).await;
    assert_eq!(app.call("GET", "/api/vault/items", None, &dg, IP).await.status, StatusCode::LOCKED);
    assert_eq!(state(&app, &dg).await, "pin");
}

#[sqlx::test]
async fn vault_needs_the_server_key(pool: PgPool) {
    let app = App::new(pool, |c| c.vault_key = None);
    app.user("dg@ciacems.net", Role::Direction).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, IP).await;
    assert_eq!(app.call("GET", "/api/vault", None, &dg, IP).await.body["configured"], false);
    let r = app.call("POST", "/api/vault/setup", Some(json!({"account_password": GOOD, "passphrase": PHRASE, "pin": PIN})), &dg, IP).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
}

#[sqlx::test]
async fn shortcuts_are_personal(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("dg@ciacems.net", Role::Direction).await;
    app.user("cto@ciacems.net", Role::Admin).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, IP).await;
    let cto = app.sign_in("cto@ciacems.net", GOOD, IP).await;

    let a = app.call("POST", "/api/shortcuts", Some(json!({"label": "e-Impôts", "url": "www.e-impots.gouv.ci"})), &dg, IP).await;
    assert_eq!(a.status, StatusCode::CREATED);
    assert_eq!(a.body["url"], "https://www.e-impots.gouv.ci");
    let b = app.call("POST", "/api/shortcuts", Some(json!({"label": "Webmail", "url": "https://mail.hostinger.com"})), &dg, IP).await;
    let bad = app.call("POST", "/api/shortcuts", Some(json!({"label": "x", "url": "javascript:alert(1)"})), &dg, IP).await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);

    let (ida, idb) = (a.body["id"].as_str().unwrap(), b.body["id"].as_str().unwrap());
    app.call("POST", "/api/shortcuts/order", Some(json!({"ids": [idb, ida]})), &dg, IP).await;
    let list = app.call("GET", "/api/shortcuts", None, &dg, IP).await;
    assert_eq!(list.body["shortcuts"][0]["label"], "Webmail");

    // Someone else's shortcuts are out of reach.
    assert_eq!(app.call("GET", "/api/shortcuts", None, &cto, IP).await.body["shortcuts"].as_array().unwrap().len(), 0);
    assert_eq!(app.call("DELETE", &format!("/api/shortcuts/{ida}"), None, &cto, IP).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.call("DELETE", &format!("/api/shortcuts/{ida}"), None, &dg, IP).await.status, StatusCode::NO_CONTENT);
}
