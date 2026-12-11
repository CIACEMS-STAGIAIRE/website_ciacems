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
