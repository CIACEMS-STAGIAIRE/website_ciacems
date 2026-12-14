//! The bell: what is waiting for each person, computed from the data.

mod common;

use common::*;
use erp_api::users::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use time::macros::date;
use uuid::Uuid;

struct Office {
    app: App,
    dg: (Uuid, String),
    assistante: (Uuid, String),
    aya: (Uuid, String),
}

async fn office(pool: PgPool) -> Office {
    let app = App::new(pool, |c| c.today_override = Some(date!(2027 - 03 - 10)));
    let dg = app.user("dg@ciacems.net", Role::Direction).await;
    let assistante = app.user("mireille@ciacems.net", Role::Assistante).await;
    let aya = app.user("aya@ciacems.net", Role::Employe).await;
    Office {
        dg: (dg, app.sign_in("dg@ciacems.net", GOOD, "10.0.7.1").await),
        assistante: (assistante, app.sign_in("mireille@ciacems.net", GOOD, "10.0.7.2").await),
        aya: (aya, app.sign_in("aya@ciacems.net", GOOD, "10.0.7.3").await),
        app,
    }
}

impl Office {
    async fn bell(&self, who: &str) -> Value {
        let r = self.app.call("GET", "/api/notifications", None, who, "10.0.7.9").await;
        assert_eq!(r.status.as_u16(), 200, "{}", r.body);
        r.body
    }
    async fn sql(&self, q: &'static str, ids: &[Uuid]) {
        let mut query = sqlx::query(q);
        for id in ids {
            query = query.bind(id);
        }
        query.execute(&self.app.state.pool).await.unwrap();
    }
}

fn kinds(b: &Value) -> Vec<String> {
    b["items"].as_array().unwrap().iter().map(|i| i["kind"].as_str().unwrap().to_owned()).collect()
}

fn item<'a>(b: &'a Value, kind: &str) -> &'a Value {
    b["items"].as_array().unwrap().iter().find(|i| i["kind"] == kind).unwrap_or_else(|| panic!("no {kind} in {b}"))
}

#[sqlx::test]
async fn nothing_waiting_means_an_empty_bell(pool: PgPool) {
    let o = office(pool).await;
    let b = o.bell(&o.aya.1).await;
    assert_eq!(b["count"], 0);
    assert!(b["items"].as_array().unwrap().is_empty());
    assert_eq!(o.app.call("GET", "/api/notifications", None, "", "10.0.7.9").await.status.as_u16(), 401);
}

#[sqlx::test]
async fn the_dg_sees_what_to_sign_decide_and_read(pool: PgPool) {
    let o = office(pool).await;
    // A certificate sent to the parapheur, urgent.
    let (s, l) = {
        let r = o
            .app
            .call(
                "POST",
                "/api/letters",
                Some(json!({"template": "lettre", "fields": {"recipient_name": "M. le Maire", "subject": "Visite", "body": "Texte."}})),
                &o.assistante.1,
                "10.0.7.9",
            )
            .await;
        (r.status.as_u16(), r.body)
    };
    assert_eq!(s, 201);
    let id = l["letter"]["id"].as_str().unwrap();
    o.app.call("POST", &format!("/api/letters/{id}/validate"), None, &o.assistante.1, "10.0.7.9").await;
    let r = o.app.call("POST", &format!("/api/letters/{id}/parapheur"), Some(json!({"urgent": true})), &o.assistante.1, "10.0.7.9").await;
    assert_eq!(r.status.as_u16(), 201, "{}", r.body);
    let request_id = r.body["request"]["id"].as_str().unwrap().to_owned();

    // A leave request and a submitted report from Aya.
    o.sql(
        "INSERT INTO leave_requests (id, user_id, kind, start_date, end_date, days) VALUES (gen_random_uuid(), $1, 'conge_paye', '2027-04-05', '2027-04-09', 5)",
        &[o.aya.0],
    )
    .await;
    o.sql("INSERT INTO activity_reports (id, user_id, week_start, summary, status, submitted_at) VALUES (gen_random_uuid(), $1, '2027-03-01', 'Fait.', 'soumis', now())", &[o.aya.0])
        .await;

    let b = o.bell(&o.dg.1).await;
    assert_eq!(kinds(&b), ["a_signer", "conges_a_traiter", "rapports_a_lire"]);
    let sign = item(&b, "a_signer");
    assert_eq!(sign["urgent"], true);
    assert_eq!(sign["to"], format!("/parapheur?demande={request_id}"));
    assert!(sign["title"].as_str().unwrap().starts_with("À signer : Lettre — Visite"), "{sign}");
    assert_eq!(item(&b, "conges_a_traiter")["title"], "1 demande de congé à traiter");
    assert_eq!(item(&b, "rapports_a_lire")["to"], "/rapports");
    assert_eq!(b["count"], 3, "everything here calls for an action");

    // The employee does not decide leaves nor read others' reports.
    assert!(!kinds(&o.bell(&o.aya.1).await).iter().any(|k| k == "conges_a_traiter" || k == "rapports_a_lire"));
}

#[sqlx::test]
async fn people_hear_back_about_their_own_things(pool: PgPool) {
    let o = office(pool).await;
    let aya = o.aya.0;
    let p = Uuid::new_v4();
    o.sql("INSERT INTO projects (id, name) VALUES ($1, 'Mairie')", &[p]).await;
    o.sql("INSERT INTO tasks (id, project_id, title, assignee_id, due_date) VALUES (gen_random_uuid(), $1, 'Câblage', $2, '2027-03-08')", &[p, aya]).await;
    o.sql("INSERT INTO tasks (id, project_id, title, assignee_id, due_date) VALUES (gen_random_uuid(), $1, 'Plan', $2, '2027-03-20')", &[p, aya]).await;
    o.sql(
        "INSERT INTO activity_reports (id, user_id, week_start, summary, status, review_comment) VALUES (gen_random_uuid(), $1, '2027-03-01', 'Fait.', 'a_revoir', 'Précisez les heures.')",
        &[aya],
    )
    .await;
    o.sql(
        "INSERT INTO leave_requests (id, user_id, kind, start_date, end_date, days, status, decided_by, decided_at)
         VALUES (gen_random_uuid(), $1, 'permission', '2027-03-15', '2027-03-15', 1, 'acceptee', $2, now())",
        &[aya, o.dg.0],
    )
    .await;
    let b = o.bell(&o.aya.1).await;
    assert_eq!(kinds(&b), ["rapport_a_revoir", "taches_en_retard", "conge_decide"]);
    assert_eq!(item(&b, "taches_en_retard")["title"], "1 tâche en retard");
    assert_eq!(item(&b, "rapport_a_revoir")["detail"], "Précisez les heures.");
    assert_eq!(item(&b, "rapport_a_revoir")["to"], "/rapports?vue=mien&semaine=2027-03-01");
    let leave = item(&b, "conge_decide");
    assert_eq!(leave["title"], "Demande acceptée : permission du 15 mars 2027");
    assert_eq!(leave["action"], false, "news, not a task");
    assert!(leave["at"].is_string());
    assert_eq!(b["count"], 2);
}

#[sqlx::test]
async fn the_assistant_hears_back_from_the_parapheur_and_sees_the_next_appointment(pool: PgPool) {
    let o = office(pool).await;
    let r = o
        .app
        .call(
            "POST",
            "/api/letters",
            Some(json!({"template": "lettre", "fields": {"recipient_name": "M. le Maire", "subject": "Visite", "body": "Texte."}})),
            &o.assistante.1,
            "10.0.7.9",
        )
        .await;
    let id = r.body["letter"]["id"].as_str().unwrap().to_owned();
    o.app.call("POST", &format!("/api/letters/{id}/validate"), None, &o.assistante.1, "10.0.7.9").await;
    let r = o.app.call("POST", &format!("/api/letters/{id}/parapheur"), Some(json!({})), &o.assistante.1, "10.0.7.9").await;
    let request = r.body["request"]["id"].as_str().unwrap().to_owned();
    o.sql("UPDATE signature_requests SET status = 'refuse', decided_at = '2027-03-09T10:00:00Z', decision_comment = 'Corriger l''adresse.'", &[]).await;

    // Today's appointments: one past, one to come, one tomorrow; the clock is fixed by the test.
    for (title, a, z) in [
        ("Passé", "2027-03-10T08:00:00Z", "2027-03-10T09:00:00Z"),
        ("Comité", "2027-03-10T15:00:00Z", "2027-03-10T16:00:00Z"),
        ("Demain", "2027-03-11T09:00:00Z", "2027-03-11T10:00:00Z"),
    ] {
        let r = o.app.call("POST", "/api/agenda", Some(json!({"title": title, "starts_at": a, "ends_at": z})), &o.dg.1, "10.0.7.9").await;
        assert_eq!(r.status.as_u16(), 201);
    }
    let r = o.app.call("GET", "/api/notifications?now=2027-03-10T12:00:00Z", None, &o.assistante.1, "10.0.7.9").await;
    let b = r.body;
    assert_eq!(kinds(&b), ["parapheur_refuse", "agenda"]);
    let refused = item(&b, "parapheur_refuse");
    assert_eq!(refused["to"], format!("/parapheur?demande={request}"));
    assert_eq!(refused["detail"], "Corriger l'adresse.");
    assert_eq!(refused["action"], true, "a refused document has to be fixed");
    let next = item(&b, "agenda");
    assert_eq!(next["title"], "Prochain rendez-vous : 15:00 · Comité");
    assert_eq!(next["action"], false);
    assert_eq!(b["count"], 1);
}
