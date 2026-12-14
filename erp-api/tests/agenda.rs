//! Lot 7: the DG's agenda, kept by the DG and the assistant, with a read-only iCal subscription.

mod common;

use common::*;
use erp_api::users::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

struct Team {
    app: App,
    dg: String,
    assistante: String,
    admin: String,
    employe: String,
}

async fn team(pool: PgPool) -> Team {
    let app = App::new(pool, |_| {});
    app.user("dg@ciacems.net", Role::Direction).await;
    app.user("mireille@ciacems.net", Role::Assistante).await;
    app.user("cto@ciacems.net", Role::Admin).await;
    app.user("aminata@ciacems.net", Role::Employe).await;
    Team {
        dg: app.sign_in("dg@ciacems.net", GOOD, "10.0.8.1").await,
        assistante: app.sign_in("mireille@ciacems.net", GOOD, "10.0.8.2").await,
        admin: app.sign_in("cto@ciacems.net", GOOD, "10.0.8.3").await,
        employe: app.sign_in("aminata@ciacems.net", GOOD, "10.0.8.4").await,
        app,
    }
}

impl Team {
    async fn call(&self, who: &str, method: &str, path: &str, body: Option<Value>) -> (u16, Value) {
        let r = self.app.call(method, path, body, who, "10.0.8.9").await;
        (r.status.as_u16(), r.body)
    }
    async fn add(&self, who: &str, body: Value) -> Value {
        let (s, b) = self.call(who, "POST", "/api/agenda", Some(body)).await;
        assert_eq!(s, 201, "{b}");
        b
    }
}

fn meeting(title: &str, start: &str, end: &str) -> Value {
    json!({"title": title, "starts_at": start, "ends_at": end, "kind": "reunion", "location": "Salle de réunion", "attendees": "M. Yao, Mme Koné", "notes": "Préparer le budget"})
}

#[sqlx::test]
async fn the_assistant_and_the_dg_keep_the_agenda(pool: PgPool) {
    let t = team(pool).await;
    let a = t.add(&t.assistante, meeting("Comité de direction", "2027-01-11T09:00:00Z", "2027-01-11T10:30:00Z")).await;
    let id = a["event"]["id"].as_str().unwrap().to_owned();
    assert_eq!(a["overlaps"].as_array().unwrap().len(), 0);

    let (s, b) = t.call(&t.dg, "GET", "/api/agenda?from=2027-01-11&to=2027-01-17", None).await;
    assert_eq!(s, 200, "{b}");
    let events = b["events"].as_array().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["title"], "Comité de direction");
    assert_eq!(events[0]["location"], "Salle de réunion");
    assert_eq!(events[0]["created_by_name"].is_string(), true);

    // The DG moves it; the assistant sees the change.
    let mut moved = meeting("Comité de direction", "2027-01-12T15:00:00Z", "2027-01-12T16:00:00Z");
    moved["notes"] = json!("Budget 2027");
    assert_eq!(t.call(&t.dg, "PUT", &format!("/api/agenda/{id}"), Some(moved)).await.0, 200);
    let (_, b) = t.call(&t.assistante, "GET", "/api/agenda?from=2027-01-11&to=2027-01-17", None).await;
    assert_eq!(b["events"][0]["starts_at"], "2027-01-12T15:00:00Z");
    assert_eq!(b["events"][0]["notes"], "Budget 2027");

    assert_eq!(t.call(&t.assistante, "DELETE", &format!("/api/agenda/{id}"), None).await.0, 204);
    let (_, b) = t.call(&t.dg, "GET", "/api/agenda?from=2027-01-11&to=2027-01-17", None).await;
    assert!(b["events"].as_array().unwrap().is_empty());
}

#[sqlx::test]
async fn others_see_at_most_busy_slots(pool: PgPool) {
    let t = team(pool).await;
    t.add(&t.dg, meeting("Rendez-vous avec le ministre", "2027-01-11T09:00:00Z", "2027-01-11T10:00:00Z")).await;
    let (s, b) = t.call(&t.admin, "GET", "/api/agenda?from=2027-01-11&to=2027-01-12", None).await;
    assert_eq!(s, 200);
    let e = &b["events"][0];
    assert_eq!(e["title"], "Occupé");
    assert!(e["location"].is_null() && e["notes"].is_null() && e["attendees"].is_null());
    assert_eq!(e["busy_only"], true);
    assert_eq!(t.call(&t.admin, "POST", "/api/agenda", Some(meeting("x", "2027-01-11T11:00:00Z", "2027-01-11T12:00:00Z"))).await.0, 403);
    assert_eq!(t.call(&t.employe, "GET", "/api/agenda?from=2027-01-11&to=2027-01-12", None).await.0, 403);
}

#[sqlx::test]
async fn private_appointments_are_hidden_from_the_assistant(pool: PgPool) {
    let t = team(pool).await;
    let mut private = meeting("Médecin", "2027-01-11T16:00:00Z", "2027-01-11T17:00:00Z");
    private["private"] = json!(true);
    let id = t.add(&t.dg, private).await["event"]["id"].as_str().unwrap().to_owned();
    let (_, b) = t.call(&t.assistante, "GET", "/api/agenda?from=2027-01-11&to=2027-01-12", None).await;
    assert_eq!(b["events"][0]["title"], "Occupé (privé)");
    assert!(b["events"][0]["notes"].is_null());
    // She can neither change nor delete it.
    assert_eq!(t.call(&t.assistante, "DELETE", &format!("/api/agenda/{id}"), None).await.0, 404);
    assert_eq!(
        t.call(&t.assistante, "PUT", &format!("/api/agenda/{id}"), Some(meeting("x", "2027-01-11T16:00:00Z", "2027-01-11T17:00:00Z"))).await.0,
        404
    );
    // Only the direction makes an appointment private.
    let mut mine = meeting("x", "2027-01-13T16:00:00Z", "2027-01-13T17:00:00Z");
    mine["private"] = json!(true);
    let b = t.add(&t.assistante, mine).await;
    assert_eq!(b["event"]["private"], false);
}

#[sqlx::test]
async fn overlaps_are_reported_and_bad_input_refused(pool: PgPool) {
    let t = team(pool).await;
    t.add(&t.dg, meeting("Comité", "2027-01-11T09:00:00Z", "2027-01-11T10:30:00Z")).await;
    let b = t.add(&t.assistante, meeting("Visite client", "2027-01-11T10:00:00Z", "2027-01-11T11:00:00Z")).await;
    assert_eq!(b["overlaps"][0]["title"], "Comité");
    // Back to back is no overlap.
    let b = t.add(&t.assistante, meeting("Appel", "2027-01-11T11:00:00Z", "2027-01-11T11:30:00Z")).await;
    assert!(b["overlaps"].as_array().unwrap().iter().all(|o| o["title"] != "Comité"));

    for bad in [
        meeting("", "2027-01-11T09:00:00Z", "2027-01-11T10:00:00Z"),
        meeting("Fin avant début", "2027-01-11T10:00:00Z", "2027-01-11T09:00:00Z"),
        meeting("Trop long", "2027-01-11T10:00:00Z", "2027-03-11T09:00:00Z"),
        json!({"title": "Type", "starts_at": "2027-01-11T09:00:00Z", "ends_at": "2027-01-11T10:00:00Z", "kind": "fete"}),
    ] {
        assert_eq!(t.call(&t.dg, "POST", "/api/agenda", Some(bad.clone())).await.0, 422, "{bad}");
    }
    // A range is required and limited.
    assert_eq!(t.call(&t.dg, "GET", "/api/agenda?from=2027-01-01&to=2028-06-01", None).await.0, 422);
}

#[sqlx::test]
async fn all_day_events_cover_whole_days(pool: PgPool) {
    let t = team(pool).await;
    let b = t
        .add(&t.assistante, json!({"title": "Mission à Yamoussoukro", "kind": "deplacement", "all_day": true, "starts_at": "2027-01-14T00:00:00Z", "ends_at": "2027-01-15T00:00:00Z"}))
        .await;
    assert_eq!(b["event"]["all_day"], true);
    let (_, b) = t.call(&t.dg, "GET", "/api/agenda?from=2027-01-15&to=2027-01-15", None).await;
    assert_eq!(b["events"].as_array().unwrap().len(), 1, "the 15th is covered");
    let (_, b) = t.call(&t.dg, "GET", "/api/agenda?from=2027-01-16&to=2027-01-16", None).await;
    assert!(b["events"].as_array().unwrap().is_empty());
}

#[sqlx::test]
async fn the_dg_subscribes_from_a_phone(pool: PgPool) {
    let t = team(pool).await;
    t.add(&t.assistante, meeting("Comité; budget, 2027", "2027-01-11T09:00:00Z", "2027-01-11T10:30:00Z")).await;
    assert_eq!(t.call(&t.assistante, "POST", "/api/agenda/feed", None).await.0, 403);
    let (s, b) = t.call(&t.dg, "POST", "/api/agenda/feed", None).await;
    assert_eq!(s, 200, "{b}");
    let url = b["url"].as_str().unwrap().to_owned();
    assert!(url.starts_with("http://localhost:5174/api/agenda/feed/") && url.ends_with(".ics"), "{url}");
    let path = url.trim_start_matches("http://localhost:5174");

    // No session needed: the phone's calendar fetches it alone.
    let (status, headers, body) = t.app.raw("GET", path, None, vec![], "").await;
    assert_eq!(status.as_u16(), 200);
    assert!(headers["content-type"].to_str().unwrap().starts_with("text/calendar"));
    let ics = String::from_utf8(body).unwrap();
    assert!(ics.starts_with("BEGIN:VCALENDAR\r\n"), "{ics}");
    assert!(ics.contains("SUMMARY:Comité\\; budget\\, 2027\r\n"), "{ics}");
    assert!(ics.contains("DTSTART:20270111T090000Z\r\n"), "{ics}");
    assert!(ics.contains("LOCATION:Salle de réunion\r\n"));
    assert!(ics.trim_end().ends_with("END:VCALENDAR"));

    // A new link cancels the old one.
    let (_, b) = t.call(&t.dg, "POST", "/api/agenda/feed", None).await;
    assert_ne!(b["url"], url.as_str());
    assert_eq!(t.app.raw("GET", path, None, vec![], "").await.0.as_u16(), 404);
    assert_eq!(t.app.raw("GET", "/api/agenda/feed/nimportequoi.ics", None, vec![], "").await.0.as_u16(), 404);
}
