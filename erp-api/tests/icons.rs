//! Logos of the shortcuts (« Mes applications »): fetched by the server from the site itself.

mod common;

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;

use axum::{
    Router,
    extract::{Request, State},
    http::header,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use common::*;
use erp_api::users::Role;
use serde_json::json;
use sqlx::PgPool;

/// 1×1 transparent PNG.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00,
    0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63,
    0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60,
    0x82,
];
/// Start of an .ico file (reserved 0, type 1, one image).
const ICO: &[u8] = &[0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x10, 0x10, 0x00, 0x00, 0x01, 0x00, 0x20, 0x00, 0x68, 0x04];

/// A fake web site on 127.0.0.1; counts the requests it receives.
async fn site(hits: Arc<AtomicUsize>) -> String {
    async fn count(State(hits): State<Arc<AtomicUsize>>, req: Request, next: Next) -> Response {
        hits.fetch_add(1, Ordering::SeqCst);
        next.run(req).await
    }
    let app = Router::new()
        // A page that declares its icon (upper-case tag, attributes in any order).
        .route(
            "/declared",
            get(|| async {
                ([(header::CONTENT_TYPE, "text/html")], r#"<html><head><title>X</title><LINK href="/static/logo.png" REL="icon" sizes="192x192"></head></html>"#)
            }),
        )
        .route("/static/logo.png", get(|| async { ([(header::CONTENT_TYPE, "image/png")], PNG).into_response() }))
        // A page without a declared icon: /favicon.ico is used.
        .route("/plain", get(|| async { ([(header::CONTENT_TYPE, "text/html")], "<html><body>Bonjour</body></html>") }))
        .route("/favicon.ico", get(|| async { ([(header::CONTENT_TYPE, "image/x-icon")], ICO).into_response() }))
        .layer(middleware::from_fn_with_state(hits, count));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

async fn shortcut(app: &App, cookie: &str, url: &str) -> String {
    let r = app.call("POST", "/api/shortcuts", Some(json!({"label": "Site", "url": url})), cookie, "10.0.9.1").await;
    assert_eq!(r.status.as_u16(), 201, "{}", r.body);
    r.body["id"].as_str().unwrap().to_owned()
}

#[sqlx::test]
async fn declared_icon_is_fetched_and_served(pool: PgPool) {
    let app = App::new(pool, |c| c.allow_private_fetch = true);
    app.user("dg@ciacems.net", Role::Direction).await;
    let me = app.sign_in("dg@ciacems.net", GOOD, "10.0.9.1").await;
    let base = site(Arc::new(AtomicUsize::new(0))).await;
    let id = shortcut(&app, &me, &format!("{base}/declared")).await;

    let r = app.call("POST", &format!("/api/shortcuts/{id}/icon"), None, &me, "10.0.9.1").await;
    assert_eq!(r.status.as_u16(), 200, "{}", r.body);
    assert_eq!(r.body["has_icon"], true);

    let (status, headers, bytes) = app.raw("GET", &format!("/api/shortcuts/{id}/icon"), None, vec![], &me).await;
    assert_eq!(status.as_u16(), 200);
    assert_eq!(headers[header::CONTENT_TYPE], "image/png");
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(bytes, PNG);

    // The list tells the interface there is a logo.
    let list = app.call("GET", "/api/shortcuts", None, &me, "10.0.9.1").await;
    assert_eq!(list.body["shortcuts"][0]["has_icon"], true);
    assert!(list.body["shortcuts"][0]["icon_version"].as_i64().is_some());
}

#[sqlx::test]
async fn favicon_ico_is_the_fallback_and_is_fetched_on_creation(pool: PgPool) {
    let app = App::new(pool, |c| c.allow_private_fetch = true);
    app.user("dg@ciacems.net", Role::Direction).await;
    let me = app.sign_in("dg@ciacems.net", GOOD, "10.0.9.1").await;
    let base = site(Arc::new(AtomicUsize::new(0))).await;
    shortcut(&app, &me, &format!("{base}/plain")).await;

    // Fetched in the background after creation, without asking.
    let mut has_icon = false;
    for _ in 0..50 {
        let list = app.call("GET", "/api/shortcuts", None, &me, "10.0.9.1").await;
        if list.body["shortcuts"][0]["has_icon"] == true {
            has_icon = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(has_icon, "the logo should be fetched after creation");
    let id = app.call("GET", "/api/shortcuts", None, &me, "10.0.9.1").await.body["shortcuts"][0]["id"].as_str().unwrap().to_owned();
    let (_, headers, bytes) = app.raw("GET", &format!("/api/shortcuts/{id}/icon"), None, vec![], &me).await;
    assert_eq!(headers[header::CONTENT_TYPE], "image/x-icon");
    assert_eq!(bytes, ICO);
}

#[sqlx::test]
async fn internal_addresses_are_never_fetched(pool: PgPool) {
    // Default configuration: the server refuses to connect to private or loopback addresses.
    let app = App::new(pool, |_| {});
    app.user("dg@ciacems.net", Role::Direction).await;
    let me = app.sign_in("dg@ciacems.net", GOOD, "10.0.9.1").await;
    let hits = Arc::new(AtomicUsize::new(0));
    let base = site(hits.clone()).await;
    let id = shortcut(&app, &me, &format!("{base}/declared")).await;

    let r = app.call("POST", &format!("/api/shortcuts/{id}/icon"), None, &me, "10.0.9.1").await;
    assert_eq!(r.status.as_u16(), 200);
    assert_eq!(r.body["has_icon"], false);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(hits.load(Ordering::SeqCst), 0, "no request may reach an internal address");
    let (status, _, _) = app.raw("GET", &format!("/api/shortcuts/{id}/icon"), None, vec![], &me).await;
    assert_eq!(status.as_u16(), 404);
}

#[sqlx::test]
async fn icons_are_private_to_their_owner(pool: PgPool) {
    let app = App::new(pool, |c| c.allow_private_fetch = true);
    app.user("dg@ciacems.net", Role::Direction).await;
    app.user("cto@ciacems.net", Role::Admin).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, "10.0.9.1").await;
    let cto = app.sign_in("cto@ciacems.net", GOOD, "10.0.9.2").await;
    let base = site(Arc::new(AtomicUsize::new(0))).await;
    let id = shortcut(&app, &dg, &format!("{base}/declared")).await;
    app.call("POST", &format!("/api/shortcuts/{id}/icon"), None, &dg, "10.0.9.1").await;

    let (status, _, _) = app.raw("GET", &format!("/api/shortcuts/{id}/icon"), None, vec![], &cto).await;
    assert_eq!(status.as_u16(), 404);
    let r = app.call("POST", &format!("/api/shortcuts/{id}/icon"), None, &cto, "10.0.9.2").await;
    assert_eq!(r.status.as_u16(), 404);
}
