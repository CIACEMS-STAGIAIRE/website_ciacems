//! Lot 2: clients, projects and tasks, staff, attendance, dashboard.

mod common;

use axum::http::StatusCode;
use common::*;
use erp_api::users::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

const IP: &str = "10.1.0.1";

async fn post(app: &App, path: &str, body: Value, s: &str) -> Res {
    app.call("POST", path, Some(body), s, IP).await
}

#[sqlx::test]
async fn clients_are_managed_by_direction_and_assistant(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("awa@ciacems.net", Role::Assistante).await;
    app.user("kone@ciacems.net", Role::Employe).await;
    let awa = app.sign_in("awa@ciacems.net", GOOD, IP).await;
    let kone = app.sign_in("kone@ciacems.net", GOOD, IP).await;

    let r = post(&app, "/api/clients", json!({"name": "Mairie de Cocody", "kind": "administration", "email": "Contact@Mairie.ci"}), &awa).await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let id = r.body["id"].as_str().unwrap().to_owned();
    let r = post(&app, "/api/clients", json!({"name": "mairie de cocody"}), &awa).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let r = post(&app, "/api/clients", json!({"name": "X", "email": "pas-un-email"}), &awa).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);

    let r = app.call("GET", &format!("/api/clients/{id}"), None, &awa, IP).await;
    assert_eq!(r.body["client"]["email"], "contact@mairie.ci");

    let r = app.call("PUT", &format!("/api/clients/{id}"), Some(json!({"name": "Mairie de Cocody", "is_archived": true})), &awa, IP).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let list = app.call("GET", "/api/clients", None, &awa, IP).await;
    assert_eq!(list.body["clients"].as_array().unwrap().len(), 0);
    let list = app.call("GET", "/api/clients?archived=true", None, &awa, IP).await;
    assert_eq!(list.body["clients"].as_array().unwrap().len(), 1);

    assert_eq!(app.call("GET", "/api/clients", None, &kone, IP).await.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn projects_tasks_and_permissions(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("dg@ciacems.net", Role::Direction).await;
    let kone_id = app.user("kone@ciacems.net", Role::Employe).await;
    app.user("yao@ciacems.net", Role::Stagiaire).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, IP).await;
    let kone = app.sign_in("kone@ciacems.net", GOOD, IP).await;
    let yao = app.sign_in("yao@ciacems.net", GOOD, IP).await;

    let client = post(&app, "/api/clients", json!({"name": "SIB"}), &dg).await.body["id"].clone();
    let r = post(&app, "/api/projects", json!({"name": "Portail RH", "client_id": client, "due_date": "2027-03-31"}), &dg).await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let pid = r.body["id"].as_str().unwrap().to_owned();
    let bad = post(&app, "/api/projects", json!({"name": "X", "start_date": "2027-02-01", "due_date": "2027-01-01"}), &dg).await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);

    let t1 = post(&app, &format!("/api/projects/{pid}/tasks"), json!({"title": "Maquettes", "assignee_id": kone_id, "priority": "haute"}), &dg).await;
    assert_eq!(t1.status, StatusCode::CREATED);
    let t1 = t1.body["id"].as_str().unwrap().to_owned();
    let sub = post(&app, &format!("/api/projects/{pid}/tasks"), json!({"title": "Écran de connexion", "parent_id": t1}), &dg).await;
    assert_eq!(sub.status, StatusCode::CREATED);
    post(&app, &format!("/api/projects/{pid}/tasks"), json!({"title": "Ancienne tâche", "due_date": "2020-01-01"}), &dg).await;

    // The employee sees the project through their task and can move its status.
    let list = app.call("GET", "/api/projects", None, &kone, IP).await;
    assert_eq!(list.body["projects"].as_array().unwrap().len(), 1);
    let r = post(&app, &format!("/api/tasks/{t1}/status"), json!({"status": "termine"}), &kone).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let detail = app.call("GET", &format!("/api/projects/{pid}"), None, &kone, IP).await;
    assert_eq!(detail.status, StatusCode::OK, "{:?}", detail.body);
    assert_eq!(detail.body["can_manage"], false);
    assert_eq!(detail.body["project"]["task_count"], 3);
    assert_eq!(detail.body["project"]["done_count"], 1);
    assert_eq!(detail.body["project"]["overdue_count"], 1);

    // …but not edit, delete or create tasks.
    let r = app.call("PUT", &format!("/api/tasks/{t1}"), Some(json!({"title": "Renommée"})), &kone, IP).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert_eq!(app.call("DELETE", &format!("/api/tasks/{t1}"), None, &kone, IP).await.status, StatusCode::FORBIDDEN);
    assert_eq!(post(&app, "/api/projects", json!({"name": "Perso"}), &kone).await.status, StatusCode::FORBIDDEN);

    // The intern has no task there: the project does not exist for them.
    assert_eq!(app.call("GET", &format!("/api/projects/{pid}"), None, &yao, IP).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.call("GET", "/api/projects", None, &yao, IP).await.body["projects"].as_array().unwrap().len(), 0);

    let mine = app.call("GET", "/api/tasks/mine", None, &kone, IP).await;
    assert_eq!(mine.body["tasks"].as_array().unwrap().len(), 0, "finished tasks leave the list");

    // Deleting a task removes its sub-tasks.
    assert_eq!(app.call("DELETE", &format!("/api/tasks/{t1}"), None, &dg, IP).await.status, StatusCode::NO_CONTENT);
    let detail = app.call("GET", &format!("/api/projects/{pid}"), None, &dg, IP).await;
    assert_eq!(detail.body["tasks"].as_array().unwrap().len(), 1);

    app.user("cto@ciacems.net", Role::Admin).await;
    let cto = app.sign_in("cto@ciacems.net", GOOD, IP).await;
    assert_eq!(app.call("DELETE", &format!("/api/projects/{pid}"), None, &cto, IP).await.status, StatusCode::NO_CONTENT);
    app.logged("project_deleted", "Portail RH").await;
}

#[sqlx::test]
async fn attendance_once_a_day_and_day_view(pool: PgPool) {
    let app = App::new(pool, |_| {});
    app.user("dg@ciacems.net", Role::Direction).await;
    app.user("kone@ciacems.net", Role::Employe).await;
    let dg = app.sign_in("dg@ciacems.net", GOOD, IP).await;
    let kone = app.sign_in("kone@ciacems.net", GOOD, IP).await;

    assert_eq!(post(&app, "/api/attendance/check-out", json!({}), &kone).await.status, StatusCode::CONFLICT);
    assert_eq!(post(&app, "/api/attendance/check-in", json!({}), &kone).await.status, StatusCode::OK);
    assert_eq!(post(&app, "/api/attendance/check-in", json!({}), &kone).await.status, StatusCode::CONFLICT);
    let me = app.call("GET", "/api/attendance/me", None, &kone, IP).await;
    assert!(me.body["today"]["check_in"].is_string());
    assert!(me.body["today"]["check_out"].is_null());
    assert_eq!(post(&app, "/api/attendance/check-out", json!({}), &kone).await.status, StatusCode::OK);
    assert_eq!(post(&app, "/api/attendance/check-out", json!({}), &kone).await.status, StatusCode::CONFLICT);

    let day = app.call("GET", "/api/attendance", None, &dg, IP).await;
    let rows = day.body["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["full_name"], "Test Personne");
    assert!(rows[0]["check_out"].is_string());
    assert!(rows[1]["check_in"].is_null(), "the DG has not checked in");
    assert_eq!(app.call("GET", "/api/attendance", None, &kone, IP).await.status, StatusCode::FORBIDDEN);

    let dash = app.call("GET", "/api/dashboard", None, &dg, IP).await;
    assert_eq!(dash.body["present_today"], 1);
    assert_eq!(dash.body["staff_total"], 2);
    assert_eq!(dash.body["hours"].as_array().unwrap().len(), 14);
    assert_eq!(app.call("GET", "/api/dashboard", None, &kone, IP).await.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn attendance_can_be_limited_to_the_office(pool: PgPool) {
    let app = App::new(pool, |c| c.office_ips = vec!["196.47.1.1".parse().unwrap()]);
    app.user("kone@ciacems.net", Role::Employe).await;
    let home = app.sign_in("kone@ciacems.net", GOOD, "41.202.9.9").await;
    let r = app.call("POST", "/api/attendance/check-in", Some(json!({})), &home, "41.202.9.9").await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = app.call("POST", "/api/attendance/check-in", Some(json!({})), &home, "196.47.1.1").await;
    assert_eq!(r.status, StatusCode::OK);
}

#[sqlx::test]
async fn staff_records_and_role_changes(pool: PgPool) {
    let app = App::new(pool, |_| {});
    let admin_id = app.user("cto@ciacems.net", Role::Admin).await;
    let yao_id = app.user("yao@ciacems.net", Role::Stagiaire).await;
    let admin = app.sign_in("cto@ciacems.net", GOOD, IP).await;
    let yao = app.sign_in("yao@ciacems.net", GOOD, IP).await;

    let body = json!({"full_name": "Yao Konan", "role": "employe", "job_title": "Développeur", "contract": "cdd",
                      "start_date": "2026-09-01", "end_date": "2027-08-31"});
    let r = app.call("PUT", &format!("/api/staff/{yao_id}"), Some(body), &admin, IP).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.body);
    app.logged("staff_updated", "Yao Konan").await;
    app.logged("staff_updated", "rôle : stagiaire → employé").await;
    // A new role closes the person's sessions.
    assert_eq!(app.call("GET", "/api/auth/me", None, &yao, IP).await.status, StatusCode::UNAUTHORIZED);

    let list = app.call("GET", "/api/staff", None, &admin, IP).await;
    let yao_row = list.body["staff"].as_array().unwrap().iter().find(|s| s["email"] == "yao@ciacems.net").unwrap().clone();
    assert_eq!(yao_row["role"], "employe");
    assert_eq!(yao_row["start_date"], "2026-09-01");

    let me = json!({"full_name": "CTO", "role": "direction"});
    let r = app.call("PUT", &format!("/api/staff/{admin_id}"), Some(me), &admin, IP).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}
