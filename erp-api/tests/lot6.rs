//! Lot 6: on-site attendance (position or office network), leave requests.

mod common;

use axum::http::StatusCode;
use common::*;
use erp_api::{config::Config, geo::OfficeGeo, users::Role};
use serde_json::json;
use sqlx::PgPool;

const LAT: f64 = 5.394526880723851;
const LON: f64 = -3.978074779567175;
const OFFICE_IP: &str = "10.6.0.1";
const HOME_IP: &str = "10.6.0.2";

fn on_site(c: &mut Config) {
    c.office_geo = Some(OfficeGeo { lat: LAT, lon: LON, radius_m: 50.0, max_accuracy_m: 100.0 });
    c.office_ips = vec![OFFICE_IP.parse().unwrap()];
}

/// Latitude `m` metres north of the office.
fn north(m: f64) -> f64 {
    LAT + m / 111_195.0
}

async fn employee(app: &App, email: &str, role: Role, ip: &str) -> String {
    app.user(email, role).await;
    app.sign_in(email, GOOD, ip).await
}

async fn method_in(pool: &PgPool, email: &str) -> (Option<String>, Option<f64>) {
    sqlx::query_as("SELECT a.method_in, a.distance_in FROM attendance a JOIN users u ON u.id = a.user_id WHERE u.email = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn checkin_from_office_network_without_position(pool: PgPool) {
    let app = App::new(pool.clone(), on_site);
    let s = employee(&app, "awa@ciacems.net", Role::Employe, OFFICE_IP).await;
    let r = app.call("POST", "/api/attendance/check-in", None, &s, OFFICE_IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(method_in(&pool, "awa@ciacems.net").await.0.as_deref(), Some("reseau"));
}

#[sqlx::test]
async fn checkin_near_office(pool: PgPool) {
    let app = App::new(pool.clone(), on_site);
    let s = employee(&app, "awa@ciacems.net", Role::Employe, HOME_IP).await;
    let pos = json!({"lat": north(30.0), "lon": LON, "accuracy": 20.0});
    let r = app.call("POST", "/api/attendance/check-in", Some(pos), &s, HOME_IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let (method, distance) = method_in(&pool, "awa@ciacems.net").await;
    assert_eq!(method.as_deref(), Some("position"));
    assert!((distance.unwrap() - 30.0).abs() < 1.0);
    // Departure: same rule.
    let pos = json!({"lat": north(10.0), "lon": LON, "accuracy": 15.0});
    let r = app.call("POST", "/api/attendance/check-out", Some(pos), &s, HOME_IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
}

#[sqlx::test]
async fn checkin_too_far(pool: PgPool) {
    let app = App::new(pool, on_site);
    let s = employee(&app, "awa@ciacems.net", Role::Employe, HOME_IP).await;
    let pos = json!({"lat": north(500.0), "lon": LON, "accuracy": 20.0});
    let r = app.call("POST", "/api/attendance/check-in", Some(pos), &s, HOME_IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"], "Vous êtes à 500 m du cabinet : le pointage n'est possible que sur place.");
}

#[sqlx::test]
async fn checkin_imprecise(pool: PgPool) {
    let app = App::new(pool, on_site);
    let s = employee(&app, "awa@ciacems.net", Role::Employe, HOME_IP).await;
    let pos = json!({"lat": north(5.0), "lon": LON, "accuracy": 300.0});
    let r = app.call("POST", "/api/attendance/check-in", Some(pos), &s, HOME_IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        r.body["error"],
        "Position trop imprécise (± 300 m) : activez la localisation précise ou connectez-vous au Wi-Fi du cabinet."
    );
}

#[sqlx::test]
async fn checkin_without_position_outside(pool: PgPool) {
    let app = App::new(pool, on_site);
    let s = employee(&app, "awa@ciacems.net", Role::Employe, HOME_IP).await;
    for body in [None, Some(json!({}))] {
        let r = app.call("POST", "/api/attendance/check-in", body, &s, HOME_IP).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(r.body["error"], "Autorisez la localisation pour pointer, ou connectez-vous au réseau du cabinet.");
    }
}

#[sqlx::test]
async fn invalid_coordinates_rejected(pool: PgPool) {
    let app = App::new(pool, on_site);
    let s = employee(&app, "awa@ciacems.net", Role::Employe, HOME_IP).await;
    for pos in [json!({"lat": 999.0, "lon": LON, "accuracy": 10.0}), json!({"lat": LAT, "lon": LON, "accuracy": -1.0}), json!({"lat": LAT, "lon": LON})] {
        let r = app.call("POST", "/api/attendance/check-in", Some(pos), &s, HOME_IP).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(r.body["error"], "Position invalide.");
    }
}

#[sqlx::test]
async fn checkin_free_when_unconfigured(pool: PgPool) {
    let app = App::new(pool.clone(), |_| {});
    let s = employee(&app, "awa@ciacems.net", Role::Employe, HOME_IP).await;
    let r = app.call("POST", "/api/attendance/check-in", None, &s, HOME_IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(method_in(&pool, "awa@ciacems.net").await.0.as_deref(), Some("libre"));
}

#[sqlx::test]
async fn me_reports_geo_and_network(pool: PgPool) {
    let app = App::new(pool, on_site);
    let s = employee(&app, "awa@ciacems.net", Role::Employe, HOME_IP).await;
    let r = app.call("GET", "/api/attendance/me", None, &s, HOME_IP).await;
    assert_eq!(r.body["geo_required"], true);
    assert_eq!(r.body["office_network"], false);
    let r = app.call("GET", "/api/attendance/me", None, &s, OFFICE_IP).await;
    assert_eq!(r.body["office_network"], true);
}

#[sqlx::test]
async fn my_ip_admin_only(pool: PgPool) {
    let app = App::new(pool, on_site);
    let e = employee(&app, "awa@ciacems.net", Role::Employe, HOME_IP).await;
    let a = employee(&app, "dt@ciacems.net", Role::Admin, HOME_IP).await;
    assert_eq!(app.call("GET", "/api/attendance/my-ip", None, &e, HOME_IP).await.status, StatusCode::FORBIDDEN);
    let r = app.call("GET", "/api/attendance/my-ip", None, &a, "10.6.0.77").await;
    assert_eq!(r.body["ip"], "10.6.0.77");
}

// ---------------------------------------------------------------------------
// Leave requests
// ---------------------------------------------------------------------------

use serde_json::Value;
use time::macros::date;

const IP: &str = "10.6.0.9";

/// Leave tests run on a fixed "today": 15 February 2027, module live since 1 January 2027.
fn leave_cfg(c: &mut Config) {
    c.leave_start_date = Some(date!(2027 - 01 - 01));
    c.today_override = Some(date!(2027 - 02 - 15));
}

struct Team {
    dt: String,
    dg: String,
    awa: String,
    assistante: String,
}

/// DT (admin), DG (direction), an employee and the assistant, all signed in.
async fn team(app: &App) -> Team {
    Team {
        dt: employee(app, "dt@ciacems.net", Role::Admin, IP).await,
        dg: employee(app, "dg@ciacems.net", Role::Direction, IP).await,
        awa: employee(app, "awa@ciacems.net", Role::Employe, IP).await,
        assistante: employee(app, "mireille@ciacems.net", Role::Assistante, IP).await,
    }
}

fn leave(kind: &str, start: &str, end: &str) -> Value {
    json!({"kind": kind, "start_date": start, "start_pm": false, "end_date": end, "end_am": false, "reason": "Raison"})
}

async fn ask(app: &App, s: &str, body: Value) -> String {
    let r = app.call("POST", "/api/leaves", Some(body), s, IP).await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    r.body["request"]["id"].as_str().unwrap().to_owned()
}

async fn user_id(pool: &PgPool, email: &str) -> String {
    let (id,): (uuid::Uuid,) = sqlx::query_as("SELECT id FROM users WHERE email = $1").bind(email).fetch_one(pool).await.unwrap();
    id.to_string()
}

#[sqlx::test]
async fn employee_request_reaches_both_deciders(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let (dt0, dg0, as0) = (app.emails_to("dt@ciacems.net"), app.emails_to("dg@ciacems.net"), app.emails_to("mireille@ciacems.net"));
    let r = app.call("POST", "/api/leaves", Some(leave("permission", "2027-03-01", "2027-03-02")), &t.awa, IP).await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    assert_eq!(r.body["request"]["days"], 2.0);
    assert_eq!(r.body["request"]["status"], "en_attente");
    assert_eq!(app.emails_to("dt@ciacems.net"), dt0 + 1);
    assert_eq!(app.emails_to("dg@ciacems.net"), dg0 + 1);
    assert_eq!(app.emails_to("mireille@ciacems.net"), as0);
    assert!(app.last_email_to("dg@ciacems.net").subject.contains("Demande de congé"));
    let _ = t.assistante;
}

#[sqlx::test]
async fn admin_request_visible_to_direction_only(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let other_admin = employee(&app, "admin2@ciacems.net", Role::Admin, IP).await;
    let dt0 = app.emails_to("admin2@ciacems.net");
    let id = ask(&app, &t.dt, leave("conge_paye", "2027-03-01", "2027-03-05")).await;
    assert_eq!(app.emails_to("admin2@ciacems.net"), dt0, "another admin is not told");
    let path = format!("/api/leaves/{id}");
    for s in [&t.assistante, &t.awa, &other_admin] {
        assert_eq!(app.call("GET", &path, None, s, IP).await.status, StatusCode::NOT_FOUND);
    }
    assert_eq!(app.call("GET", &path, None, &t.dg, IP).await.status, StatusCode::OK);
    assert_eq!(app.call("GET", &path, None, &t.dt, IP).await.status, StatusCode::OK);
    let todo = app.call("GET", "/api/leaves?vue=a_traiter", None, &t.dg, IP).await;
    assert!(todo.body["requests"].as_array().unwrap().iter().any(|r| r["id"] == id.as_str()));
    let all = app.call("GET", "/api/leaves?vue=toutes", None, &other_admin, IP).await;
    assert!(all.body["requests"].as_array().unwrap().is_empty());
}

#[sqlx::test]
async fn direction_leave_is_declared(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let dt0 = app.emails_to("dt@ciacems.net");
    let r = app.call("POST", "/api/leaves", Some(leave("conge_paye", "2027-03-01", "2027-03-01")), &t.dg, IP).await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    assert_eq!(r.body["request"]["status"], "acceptee");
    assert_eq!(app.emails_to("dt@ciacems.net"), dt0 + 1);
    let id = r.body["request"]["id"].as_str().unwrap();
    assert_eq!(app.call("GET", &format!("/api/leaves/{id}"), None, &t.dt, IP).await.status, StatusCode::OK);
    assert_eq!(app.call("GET", &format!("/api/leaves/{id}"), None, &t.assistante, IP).await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn one_decision_closes(pool: PgPool) {
    let app = App::new(pool.clone(), leave_cfg);
    let t = team(&app).await;
    let id = ask(&app, &t.awa, leave("permission", "2027-03-01", "2027-03-01")).await;
    let awa0 = app.emails_to("awa@ciacems.net");
    let dt0 = app.emails_to("dt@ciacems.net");
    let r = app.call("POST", &format!("/api/leaves/{id}/accept"), Some(json!({})), &t.dg, IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(app.emails_to("awa@ciacems.net"), awa0 + 1);
    assert_eq!(app.emails_to("dt@ciacems.net"), dt0 + 1, "the other decider is told");
    let r = app.call("GET", &format!("/api/leaves/{id}"), None, &t.dt, IP).await;
    assert_eq!(r.body["request"]["status"], "acceptee");
    assert_eq!(r.body["request"]["decided_by"], user_id(&pool, "dg@ciacems.net").await.as_str());
    let actions: Vec<_> = r.body["events"].as_array().unwrap().iter().map(|e| e["action"].as_str().unwrap().to_owned()).collect();
    assert_eq!(actions, ["demande", "acceptee"]);
    app.logged("leave_accepted", "Permission exceptionnelle le 1er mars 2027").await;
}

#[sqlx::test]
async fn second_decision_conflicts(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let id = ask(&app, &t.awa, leave("permission", "2027-03-01", "2027-03-01")).await;
    assert_eq!(app.call("POST", &format!("/api/leaves/{id}/accept"), Some(json!({})), &t.dg, IP).await.status, StatusCode::OK);
    let r = app.call("POST", &format!("/api/leaves/{id}/refuse"), Some(json!({"comment": "Non"})), &t.dt, IP).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"], "Cette demande a déjà été traitée.");
}

#[sqlx::test]
async fn cannot_decide_own(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let id = ask(&app, &t.dt, leave("permission", "2027-03-01", "2027-03-01")).await;
    assert_eq!(app.call("POST", &format!("/api/leaves/{id}/accept"), Some(json!({})), &t.dt, IP).await.status, StatusCode::FORBIDDEN);
    // An employee cannot decide at all.
    let id = ask(&app, &t.awa, leave("permission", "2027-03-08", "2027-03-08")).await;
    assert_eq!(app.call("POST", &format!("/api/leaves/{id}/accept"), Some(json!({})), &t.assistante, IP).await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn refuse_requires_comment(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let id = ask(&app, &t.awa, leave("permission", "2027-03-01", "2027-03-01")).await;
    let r = app.call("POST", &format!("/api/leaves/{id}/refuse"), Some(json!({"comment": "  "})), &t.dg, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = app.call("POST", &format!("/api/leaves/{id}/refuse"), Some(json!({"comment": "Période chargée"})), &t.dg, IP).await;
    assert_eq!(r.status, StatusCode::OK);
    app.logged("leave_refused", "le 1er mars 2027 ; motif : Période chargée").await;
}

#[sqlx::test]
async fn request_validation(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let mut no_reason = leave("permission", "2027-03-01", "2027-03-01");
    no_reason["reason"] = json!("");
    assert_eq!(app.call("POST", "/api/leaves", Some(no_reason), &t.awa, IP).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = app.call("POST", "/api/leaves", Some(leave("conge_paye", "2027-03-06", "2027-03-07")), &t.awa, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"], "Aucun jour ouvré dans cette période.");
    let r = app.call("POST", "/api/leaves", Some(leave("vacances", "2027-03-01", "2027-03-01")), &t.awa, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = app.call("POST", "/api/leaves", Some(leave("conge_paye", "2027-03-05", "2027-03-01")), &t.awa, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn overlapping_request_conflicts(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    ask(&app, &t.awa, leave("permission", "2027-03-01", "2027-03-02")).await;
    let r = app.call("POST", "/api/leaves", Some(leave("maladie", "2027-03-02", "2027-03-03")), &t.awa, IP).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    // Another person on the same days is fine.
    ask(&app, &t.assistante, leave("permission", "2027-03-01", "2027-03-02")).await;
}

#[sqlx::test]
async fn trainee_paid_leave_refused(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let s = employee(&app, "stagiaire@ciacems.net", Role::Stagiaire, IP).await;
    let r = app.call("POST", "/api/leaves", Some(leave("conge_paye", "2027-03-01", "2027-03-01")), &s, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"], "Les stagiaires n'acquièrent pas de congés payés : choisissez un autre type.");
    ask(&app, &s, leave("maladie", "2027-03-01", "2027-03-01")).await;
}

#[sqlx::test]
async fn cancel_rules(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let pending = ask(&app, &t.awa, leave("permission", "2027-03-01", "2027-03-01")).await;
    assert_eq!(app.call("POST", &format!("/api/leaves/{pending}/cancel"), None, &t.awa, IP).await.status, StatusCode::OK);
    // Accepted and already started (today = 15 February 2027): too late.
    let past = ask(&app, &t.awa, leave("maladie", "2027-02-10", "2027-02-11")).await;
    app.call("POST", &format!("/api/leaves/{past}/accept"), Some(json!({})), &t.dg, IP).await;
    assert_eq!(app.call("POST", &format!("/api/leaves/{past}/cancel"), None, &t.awa, IP).await.status, StatusCode::CONFLICT);
    // Accepted, in the future: allowed, and the deciders are told.
    let future = ask(&app, &t.awa, leave("permission", "2027-04-05", "2027-04-05")).await;
    app.call("POST", &format!("/api/leaves/{future}/accept"), Some(json!({})), &t.dt, IP).await;
    let dg0 = app.emails_to("dg@ciacems.net");
    assert_eq!(app.call("POST", &format!("/api/leaves/{future}/cancel"), None, &t.awa, IP).await.status, StatusCode::OK);
    assert_eq!(app.emails_to("dg@ciacems.net"), dg0 + 1);
    app.logged("leave_cancelled", "le 5 avril 2027").await;
    // Only the requester cancels.
    let other = ask(&app, &t.awa, leave("permission", "2027-04-12", "2027-04-12")).await;
    assert_eq!(app.call("POST", &format!("/api/leaves/{other}/cancel"), None, &t.dg, IP).await.status, StatusCode::FORBIDDEN);
}

fn multipart_file(name: &str, bytes: &[u8]) -> (String, Vec<u8>) {
    let boundary = "----erp-test-boundary";
    let mut body = format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").into_bytes();
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

#[sqlx::test]
async fn attachment_same_visibility(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let id = ask(&app, &t.awa, leave("maladie", "2027-03-01", "2027-03-02")).await;
    let pdf = b"%PDF-1.4\n1 0 obj<<>>endobj\ntrailer<<>>\n%%EOF\n";
    let (ct, body) = multipart_file("certificat.pdf", pdf);
    let path = format!("/api/leaves/{id}/attachment");
    let (status, _, _) = app.raw("POST", &path, Some(&ct), body, &t.awa).await;
    assert_eq!(status, StatusCode::OK);
    let (ct2, exe) = multipart_file("virus.exe", b"MZ\x90\x00");
    assert_eq!(app.raw("POST", &path, Some(&ct2), exe, &t.awa).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(app.raw("GET", &path, None, vec![], &t.assistante).await.0, StatusCode::NOT_FOUND);
    let (status, headers, bytes) = app.raw("GET", &path, None, vec![], &t.dg).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bytes, pdf);
    assert!(headers["content-disposition"].to_str().unwrap().starts_with("attachment"));
    let r = app.call("GET", &format!("/api/leaves/{id}"), None, &t.awa, IP).await;
    assert_eq!(r.body["request"]["attachment_name"], "certificat.pdf");
}

// ---------------------------------------------------------------------------
// Balances, adjustments, public holidays
// ---------------------------------------------------------------------------

async fn set_start(pool: &PgPool, email: &str, day: &str) {
    sqlx::query("UPDATE users SET start_date = $2::date WHERE email = $1").bind(email).bind(day).execute(pool).await.unwrap();
}

async fn adjust(app: &App, s: &str, user: &str, days: f64) -> StatusCode {
    app.call("POST", "/api/leaves/adjustments", Some(json!({"user_id": user, "days": days, "reason": "Solde au 1er janvier 2027"})), s, IP).await.status
}

#[sqlx::test]
async fn balance_accrual_and_taken(pool: PgPool) {
    let app = App::new(pool.clone(), leave_cfg);
    let t = team(&app).await;
    set_start(&pool, "awa@ciacems.net", "2020-06-01").await;
    // Live since 1 January 2027, today 15 February: one full month.
    let b = app.call("GET", "/api/leaves/balance", None, &t.awa, IP).await;
    assert_eq!(b.body["accrued"], 2.2);
    assert_eq!(b.body["missing_start_date"], false);
    let awa = user_id(&pool, "awa@ciacems.net").await;
    assert_eq!(adjust(&app, &t.dt, &awa, 5.0).await, StatusCode::CREATED);
    let id = ask(&app, &t.awa, leave("conge_paye", "2027-03-01", "2027-03-02")).await;
    let b = app.call("GET", "/api/leaves/balance", None, &t.awa, IP).await;
    assert_eq!(b.body["pending"], 2.0);
    assert_eq!(b.body["balance"], 7.2);
    app.call("POST", &format!("/api/leaves/{id}/accept"), Some(json!({})), &t.dg, IP).await;
    let b = app.call("GET", "/api/leaves/balance", None, &t.awa, IP).await;
    assert_eq!(b.body["taken"], 2.0);
    assert_eq!(b.body["adjustments"], 5.0);
    assert_eq!(b.body["balance"], 5.2);
}

#[sqlx::test]
async fn balance_without_start_date(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let b = app.call("GET", "/api/leaves/balance", None, &t.awa, IP).await;
    assert_eq!(b.status, StatusCode::OK);
    assert_eq!(b.body["accrued"], 0.0);
    assert_eq!(b.body["missing_start_date"], true);
}

#[sqlx::test]
async fn adjustment_rules(pool: PgPool) {
    let app = App::new(pool.clone(), leave_cfg);
    let t = team(&app).await;
    let (dt, dg, awa) = (user_id(&pool, "dt@ciacems.net").await, user_id(&pool, "dg@ciacems.net").await, user_id(&pool, "awa@ciacems.net").await);
    assert_eq!(adjust(&app, &t.dt, &dt, 3.0).await, StatusCode::FORBIDDEN, "not for oneself");
    assert_eq!(adjust(&app, &t.awa, &awa, 3.0).await, StatusCode::FORBIDDEN);
    assert_eq!(adjust(&app, &t.assistante, &awa, 3.0).await, StatusCode::FORBIDDEN);
    assert_eq!(adjust(&app, &t.dg, &dt, 3.0).await, StatusCode::CREATED, "the DG sets the CTO's balance");
    assert_eq!(adjust(&app, &t.dt, &dg, 3.0).await, StatusCode::CREATED, "the CTO sets the DG's balance");
    for bad in [1.3, 0.0, 61.0] {
        assert_eq!(adjust(&app, &t.dg, &awa, bad).await, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    }
    assert_eq!(adjust(&app, &t.dg, &awa, -1.5).await, StatusCode::CREATED);
    let list = app.call("GET", &format!("/api/leaves/adjustments?user_id={awa}"), None, &t.dt, IP).await;
    assert_eq!(list.body["adjustments"].as_array().unwrap().len(), 1);
    assert_eq!(list.body["adjustments"][0]["days"], -1.5);
    app.logged("leave_balance_adjusted", "-1,5 jour — Solde au 1er janvier 2027").await;
    let hidden = app.call("GET", &format!("/api/leaves/adjustments?user_id={awa}"), None, &t.assistante, IP).await;
    assert_eq!(hidden.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn balances_list_follows_visibility(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let other_admin = employee(&app, "admin2@ciacems.net", Role::Admin, IP).await;
    employee(&app, "stagiaire@ciacems.net", Role::Stagiaire, IP).await;
    let emails = |r: &common::Res| -> Vec<String> { r.body["balances"].as_array().unwrap().iter().map(|b| b["email"].as_str().unwrap().to_owned()).collect() };
    let dg = app.call("GET", "/api/leaves/balances", None, &t.dg, IP).await;
    let dg = emails(&dg);
    assert!(dg.contains(&"dt@ciacems.net".to_owned()) && dg.contains(&"awa@ciacems.net".to_owned()));
    assert!(!dg.contains(&"stagiaire@ciacems.net".to_owned()));
    let admin2 = app.call("GET", "/api/leaves/balances", None, &other_admin, IP).await;
    let admin2 = emails(&admin2);
    assert!(!admin2.contains(&"dt@ciacems.net".to_owned()), "an admin does not see another admin's balance");
    assert!(admin2.contains(&"dg@ciacems.net".to_owned()));
    assert_eq!(app.call("GET", "/api/leaves/balances", None, &t.awa, IP).await.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn holidays_admin_only(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let list = app.call("GET", "/api/holidays?year=2027", None, &t.awa, IP).await;
    assert_eq!(list.body["holidays"].as_array().unwrap().len(), 10);
    let tabaski = json!({"day": "2027-03-03", "label": "Aïd el-Fitr"});
    assert_eq!(app.call("POST", "/api/holidays", Some(tabaski.clone()), &t.awa, IP).await.status, StatusCode::FORBIDDEN);
    assert_eq!(app.call("POST", "/api/holidays", Some(tabaski.clone()), &t.dg, IP).await.status, StatusCode::FORBIDDEN);
    assert_eq!(app.call("POST", "/api/holidays", Some(tabaski.clone()), &t.dt, IP).await.status, StatusCode::CREATED);
    assert_eq!(app.call("POST", "/api/holidays", Some(tabaski), &t.dt, IP).await.status, StatusCode::CONFLICT);
    // Mon 1 → Fri 5 March 2027 with the new holiday on Wednesday: 4 days.
    let r = app.call("POST", "/api/leaves", Some(leave("sans_solde", "2027-03-01", "2027-03-05")), &t.awa, IP).await;
    assert_eq!(r.body["request"]["days"], 4.0);
    assert_eq!(app.call("DELETE", "/api/holidays/2027-03-03", None, &t.dt, IP).await.status, StatusCode::NO_CONTENT);
    let list = app.call("GET", "/api/holidays?year=2027", None, &t.awa, IP).await;
    assert_eq!(list.body["holidays"].as_array().unwrap().len(), 10);
    app.logged("holiday_added", "2027-03-03 — Aïd el-Fitr").await;
    app.logged("holiday_removed", "2027-03-03 — Aïd el-Fitr").await;
}

#[sqlx::test]
async fn over_balance_flag(pool: PgPool) {
    let app = App::new(pool.clone(), leave_cfg);
    let t = team(&app).await;
    set_start(&pool, "awa@ciacems.net", "2020-06-01").await;
    let id = ask(&app, &t.awa, leave("conge_paye", "2027-03-01", "2027-03-05")).await;
    let r = app.call("GET", &format!("/api/leaves/{id}"), None, &t.dg, IP).await;
    assert_eq!(r.body["request"]["over_balance"], 2.8);
    let r = app.call("GET", &format!("/api/leaves/{id}"), None, &t.awa, IP).await;
    assert!(r.body["request"].get("over_balance").is_none());
}

// ---------------------------------------------------------------------------
// Leave in attendance, dashboard and calendar
// ---------------------------------------------------------------------------

async fn accepted(app: &App, who: &str, decider: &str, body: Value) -> String {
    let id = ask(app, who, body).await;
    let r = app.call("POST", &format!("/api/leaves/{id}/accept"), Some(json!({})), decider, IP).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    id
}

fn row_of<'a>(day: &'a common::Res, email_name: &str) -> &'a Value {
    day.body["rows"].as_array().unwrap().iter().find(|r| r["user_id"] == email_name).expect("row")
}

#[sqlx::test]
async fn attendance_shows_leave(pool: PgPool) {
    let app = App::new(pool.clone(), leave_cfg);
    let t = team(&app).await;
    accepted(&app, &t.awa, &t.dg, leave("permission", "2027-03-01", "2027-03-02")).await;
    accepted(&app, &t.dt, &t.dg, leave("conge_paye", "2027-03-01", "2027-03-01")).await;
    let (awa, dt) = (user_id(&pool, "awa@ciacems.net").await, user_id(&pool, "dt@ciacems.net").await);
    let dg_view = app.call("GET", "/api/attendance?day=2027-03-01", None, &t.dg, IP).await;
    assert_eq!(row_of(&dg_view, &awa)["leave_kind"], "permission");
    assert_eq!(row_of(&dg_view, &dt)["leave_kind"], "conge_paye");
    let as_view = app.call("GET", "/api/attendance?day=2027-03-01", None, &t.assistante, IP).await;
    assert!(row_of(&as_view, &dt)["leave_kind"].is_null(), "the CTO's leave stays hidden from the assistant");
    assert!(row_of(&as_view, &awa)["leave_kind"].is_null(), "the assistant does not see an employee's leave either");
    let other_day = app.call("GET", "/api/attendance?day=2027-03-03", None, &t.dg, IP).await;
    assert!(row_of(&other_day, &awa)["leave_kind"].is_null());
}

#[sqlx::test]
async fn dashboard_counts_to_decide(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    ask(&app, &t.awa, leave("permission", "2027-03-01", "2027-03-01")).await;
    ask(&app, &t.dt, leave("permission", "2027-03-08", "2027-03-08")).await;
    // Today is 15 February 2027: the assistant is on accepted leave.
    accepted(&app, &t.assistante, &t.dt, leave("maladie", "2027-02-15", "2027-02-16")).await;
    let dg = app.call("GET", "/api/dashboard", None, &t.dg, IP).await;
    assert_eq!(dg.body["leaves_to_decide"], 2);
    assert_eq!(dg.body["on_leave_today"], 1);
    let dt = app.call("GET", "/api/dashboard", None, &t.dt, IP).await;
    assert_eq!(dt.body["leaves_to_decide"], 1);
}

#[sqlx::test]
async fn calendar_follows_visibility(pool: PgPool) {
    let app = App::new(pool, leave_cfg);
    let t = team(&app).await;
    let other_admin = employee(&app, "admin2@ciacems.net", Role::Admin, IP).await;
    accepted(&app, &t.dt, &t.dg, leave("conge_paye", "2027-03-01", "2027-03-02")).await;
    ask(&app, &t.awa, leave("permission", "2027-03-30", "2027-04-02")).await;
    ask(&app, &t.awa, leave("permission", "2027-05-03", "2027-05-03")).await;
    let names = |r: &common::Res| -> Vec<String> {
        r.body["people"].as_array().unwrap().iter().map(|p| p["user_name"].as_str().unwrap().to_owned() + "|" + p["role"].as_str().unwrap()).collect()
    };
    let dg = app.call("GET", "/api/leaves/calendar?month=2027-03", None, &t.dg, IP).await;
    assert_eq!(dg.status, StatusCode::OK, "{:?}", dg.body);
    let dg_names = names(&dg);
    assert!(dg_names.iter().any(|n| n.ends_with("|admin")), "the DG sees the CTO's leave");
    assert!(dg_names.iter().any(|n| n.ends_with("|employe")), "a request overlapping the month is listed");
    let items: usize = dg.body["people"].as_array().unwrap().iter().map(|p| p["items"].as_array().unwrap().len()).sum();
    assert_eq!(items, 2, "May is not in March");
    let a2 = app.call("GET", "/api/leaves/calendar?month=2027-03", None, &other_admin, IP).await;
    assert!(!names(&a2).iter().any(|n| n.ends_with("|admin")));
    assert_eq!(app.call("GET", "/api/leaves/calendar?month=2027-03", None, &t.awa, IP).await.status, StatusCode::FORBIDDEN);
    assert_eq!(app.call("GET", "/api/leaves/calendar?month=mars", None, &t.dg, IP).await.status, StatusCode::UNPROCESSABLE_ENTITY);
}
