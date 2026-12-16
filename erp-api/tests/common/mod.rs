#![allow(dead_code)]
//! Shared helpers for the integration tests.

pub mod fake_drive;

use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use erp_api::{
    admin, auth::handlers::issue_password_token, build_router, config::Config, mail::{Email, Mailer}, state::AppState,
    users::Role,
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

pub const ORIGIN: &str = "http://localhost:5174";
pub const GOOD: &str = "Baobab-Lagune-2026";

pub struct App {
    pub router: Router,
    pub state: AppState,
    pub outbox: Arc<Mutex<Vec<Email>>>,
}

pub struct Res {
    pub status: StatusCode,
    pub body: Value,
    pub cookies: Vec<(String, String)>,
}

impl App {
    pub fn new(pool: PgPool, tweak: impl FnOnce(&mut Config)) -> Self {
        let mut config = Config::for_tests(String::new());
        tweak(&mut config);
        let (mailer, outbox) = Mailer::memory();
        let state = AppState::new(pool, config, mailer).unwrap();
        Self { router: build_router(state.clone()), state, outbox }
    }

    pub async fn call(&self, method: &str, path: &str, body: Option<Value>, cookies: &str, ip: &str) -> Res {
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header(header::ORIGIN, ORIGIN)
            .header(header::COOKIE, cookies);
        if body.is_some() {
            req = req.header(header::CONTENT_TYPE, "application/json");
        }
        let mut req = req.body(Body::from(body.map(|b| b.to_string()).unwrap_or_default())).unwrap();
        let addr: SocketAddr = format!("{ip}:40000").parse().unwrap();
        req.extensions_mut().insert(ConnectInfo(addr));
        let res = self.router.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let cookies = res
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .filter_map(|v| v.split(';').next())
            .filter_map(|kv| kv.split_once('='))
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Res { status, body, cookies }
    }

    /// Raw request: any body and content type; returns status, headers and bytes.
    pub async fn raw(&self, method: &str, path: &str, content_type: Option<&str>, body: Vec<u8>, cookies: &str) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
        let mut req = Request::builder().method(method).uri(path).header(header::ORIGIN, ORIGIN).header(header::COOKIE, cookies);
        if let Some(ct) = content_type {
            req = req.header(header::CONTENT_TYPE, ct);
        }
        let mut req = req.body(Body::from(body)).unwrap();
        req.extensions_mut().insert(ConnectInfo("10.2.0.1:40000".parse::<SocketAddr>().unwrap()));
        let res = self.router.clone().oneshot(req).await.unwrap();
        let (parts, body) = res.into_parts();
        // A body that fails mid-stream (a file that does not decrypt) comes back empty.
        (parts.status, parts.headers, body.collect().await.map(|b| b.to_bytes().to_vec()).unwrap_or_default())
    }

    pub fn last_email_to(&self, to: &str) -> Email {
        self.outbox.lock().unwrap().iter().rev().find(|e| e.to == to).cloned().expect("an email")
    }

    pub fn emails_to(&self, to: &str) -> usize {
        self.outbox.lock().unwrap().iter().filter(|e| e.to == to).count()
    }

    /// Creates an account with a chosen password through the invitation link.
    pub async fn user(&self, email: &str, role: Role) -> uuid::Uuid {
        let id = admin::create_account(&self.state, email, "Test Personne", role, None).await.unwrap();
        let link = issue_password_token(&self.state, id, "invite").await.unwrap();
        let token = link.split("#token=").nth(1).unwrap();
        let r = self.call("POST", "/api/auth/password/set", Some(json!({"token": token, "password": GOOD})), "", "10.0.0.9").await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        id
    }

    /// Details of the journal lines of this kind, oldest first.
    pub async fn events(&self, kind: &str) -> Vec<Option<String>> {
        sqlx::query_scalar("SELECT detail FROM auth_events WHERE kind = $1 ORDER BY id")
            .bind(kind)
            .fetch_all(&self.state.pool)
            .await
            .unwrap()
    }

    /// Asserts a journal line of this kind whose detail contains `needle`.
    pub async fn logged(&self, kind: &str, needle: &str) {
        let all = self.events(kind).await;
        assert!(all.iter().flatten().any(|d| d.contains(needle)), "{kind} sans « {needle} » : {all:?}");
    }

    /// Full sign-in, returns the session cookie header.
    pub async fn sign_in(&self, email: &str, password: &str, ip: &str) -> String {
        let r = self.call("POST", "/api/auth/login", Some(json!({"email": email, "password": password})), "", ip).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        let challenge = cookie_header(&r.cookies);
        let code = code_in(&self.last_email_to(&email.to_lowercase()));
        let r = self.call("POST", "/api/auth/code", Some(json!({"code": code})), &challenge, ip).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        let session: Vec<_> = r.cookies.into_iter().filter(|(k, v)| k == "erp_session" && !v.is_empty()).collect();
        cookie_header(&session)
    }
}

pub fn cookie_header(cookies: &[(String, String)]) -> String {
    cookies.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ")
}

pub fn code_in(email: &Email) -> String {
    email.subject.split_whitespace().next().unwrap().to_owned()
}

