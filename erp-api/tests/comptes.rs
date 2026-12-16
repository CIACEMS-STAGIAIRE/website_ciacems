//! Account administration: e-mail change, permanent deletion.

mod common;

use common::*;
use erp_api::users::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

const IP: &str = "10.0.7.9";

struct Desk {
    app: App,
    admin: String,
    employe: String,
    admin_id: uuid::Uuid,
    employe_id: uuid::Uuid,
}

async fn desk(pool: PgPool) -> Desk {
    let app = App::new(pool, |_| {});
    let admin_id = app.user("cto@ciacems.net", Role::Admin).await;
    let employe_id = app.user("aya@ciacems.net", Role::Employe).await;
    app.user("mireille@ciacems.net", Role::Assistante).await;
    Desk {
        admin: app.sign_in("cto@ciacems.net", GOOD, "10.0.7.1").await,
        employe: app.sign_in("aya@ciacems.net", GOOD, "10.0.7.2").await,
        admin_id,
        employe_id,
        app,
    }
}

impl Desk {
    async fn call(&self, who: &str, method: &str, path: &str, body: Option<Value>) -> (u16, Value) {
        let r = self.app.call(method, path, body, who, IP).await;
        (r.status.as_u16(), r.body)
    }
    fn staff(email: &str) -> Value {
        json!({ "full_name": "Aya Koné", "role": "employe", "email": email })
    }
    async fn email_of(&self, id: uuid::Uuid) -> String {
        sqlx::query_scalar("SELECT email FROM users WHERE id = $1").bind(id).fetch_one(&self.app.state.pool).await.unwrap()
    }
}

#[sqlx::test]
async fn email_modifiable(pool: PgPool) {
    let d = desk(pool).await;
    let path = format!("/api/staff/{}", d.employe_id);

    // Already used, or malformed: nothing changes.
    let (s, b) = d.call(&d.admin, "PUT", &path, Some(Desk::staff("mireille@ciacems.net"))).await;
    assert_eq!((s, b["error"].as_str().unwrap_or_default()), (409, "Un compte existe déjà avec cette adresse email."));
    let (s, b) = d.call(&d.admin, "PUT", &path, Some(Desk::staff("pas-un-email"))).await;
    assert_eq!((s, b["error"].as_str().unwrap_or_default()), (422, "Adresse email invalide."));
    assert_eq!(d.email_of(d.employe_id).await, "aya@ciacems.net");

    // Same address: sessions kept.
    assert_eq!(d.call(&d.admin, "PUT", &path, Some(Desk::staff("aya@ciacems.net"))).await.0, 204);
    assert_eq!(d.call(&d.employe, "GET", "/api/auth/me", None).await.0, 200);

    // Another field refused: the address does not change either, nobody is signed out.
    let mut body = Desk::staff("autre@ciacems.net");
    body["department"] = json!("x".repeat(81));
    assert_eq!(d.call(&d.admin, "PUT", &path, Some(body)).await.0, 422);
    assert_eq!(d.email_of(d.employe_id).await, "aya@ciacems.net");
    assert_eq!(d.call(&d.employe, "GET", "/api/auth/me", None).await.0, 200);

    // New address: normalised, sessions closed, logged.
    let (s, b) = d.call(&d.admin, "PUT", &path, Some(Desk::staff("Nouveau@CIACEMS.net"))).await;
    assert_eq!(s, 204, "{b}");
    assert_eq!(d.email_of(d.employe_id).await, "nouveau@ciacems.net");
    assert_eq!(d.call(&d.employe, "GET", "/api/auth/me", None).await.0, 401);
    // Written in the administrator's name; the account concerned is in the detail.
    let detail: String = sqlx::query_scalar("SELECT detail FROM auth_events WHERE kind = 'email_changed' AND user_id = $1")
        .bind(d.admin_id)
        .fetch_one(&d.app.state.pool)
        .await
        .unwrap();
    assert!(detail.contains("aya@ciacems.net") && detail.contains("nouveau@ciacems.net"), "{detail}");
}

#[sqlx::test]
async fn email_modifie_avant_le_premier_mot_de_passe(pool: PgPool) {
    let d = desk(pool).await;
    let (s, b) = d
        .call(&d.admin, "POST", "/api/admin/users", Some(json!({ "email": "yao@ciacems.net", "full_name": "Yao", "role": "stagiaire" })))
        .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_str().unwrap().parse::<uuid::Uuid>().unwrap();
    let body = json!({ "full_name": "Yao", "role": "stagiaire", "email": "yao.k@ciacems.net" });
    assert_eq!(d.call(&d.admin, "PUT", &format!("/api/staff/{id}"), Some(body)).await.0, 204);
    let (old, fresh): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE used_at IS NOT NULL), count(*) FILTER (WHERE used_at IS NULL AND purpose = 'invite')
         FROM password_tokens WHERE user_id = $1",
    )
    .bind(id)
    .fetch_one(&d.app.state.pool)
    .await
    .unwrap();
    assert_eq!((old, fresh), (1, 1));
    assert_eq!(d.app.emails_to("yao.k@ciacems.net"), 1);
}

impl Desk {
    async fn delete(&self, who: &str, id: uuid::Uuid, name: &str, password: &str) -> (u16, Value) {
        self.call(who, "DELETE", &format!("/api/admin/users/{id}"), Some(json!({ "full_name": name, "password": password }))).await
    }
    async fn exists(&self, id: uuid::Uuid) -> bool {
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1)").bind(id).fetch_one(&self.app.state.pool).await.unwrap()
    }
    async fn count(&self, sql: &'static str, id: uuid::Uuid) -> i64 {
        sqlx::query_scalar(sql).bind(id).fetch_one(&self.app.state.pool).await.unwrap()
    }
}

#[sqlx::test]
async fn suppression_compte_sans_trace(pool: PgPool) {
    let d = desk(pool).await;
    let id = d.employe_id;
    let db = &d.app.state.pool;
    sqlx::query("INSERT INTO attendance (id, user_id, day, check_in, ip_in) VALUES (gen_random_uuid(), $1, current_date, now(), '10.0.0.1')")
        .bind(id).execute(db).await.unwrap();
    let leave: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO leave_requests (id, user_id, kind, start_date, end_date, days) VALUES (gen_random_uuid(), $1, 'maladie', current_date, current_date, 1) RETURNING id",
    )
    .bind(id).fetch_one(db).await.unwrap();
    // The sick note, on disk.
    let note = d.app.state.config.documents_dir.join("conges").join(leave.to_string());
    std::fs::create_dir_all(note.parent().unwrap()).unwrap();
    std::fs::write(&note, b"%PDF").unwrap();
    sqlx::query("INSERT INTO vaults (user_id, pass_salt, pass_wrapped, recovery_salt, recovery_wrapped, pin_hash) VALUES ($1, '', '', '', '', '')")
        .bind(id).execute(db).await.unwrap();
    let vault = d.app.state.config.documents_dir.join("vault").join(id.to_string());
    std::fs::create_dir_all(&vault).unwrap();
    std::fs::write(vault.join("x"), b"secret").unwrap();
    // Accounts this person created keep existing, without author.
    sqlx::query("UPDATE users SET created_by = $1 WHERE email = 'mireille@ciacems.net'").bind(id).execute(db).await.unwrap();

    let (s, b) = d.call(&d.admin, "GET", &format!("/api/admin/users/{id}/traces"), None).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b, json!({ "traces": [], "deletable": true }));
    let (s, b) = d.delete(&d.admin, id, "Test Personne", GOOD).await;
    assert_eq!(s, 204, "{b}");
    assert!(!d.exists(id).await);
    assert_eq!(d.count("SELECT count(*) FROM attendance WHERE user_id = $1", id).await, 0);
    assert_eq!(d.count("SELECT count(*) FROM leave_requests WHERE user_id = $1", id).await, 0);
    assert_eq!(d.count("SELECT count(*) FROM sessions WHERE user_id = $1", id).await, 0);
    assert_eq!(d.count("SELECT count(*) FROM vaults WHERE user_id = $1", id).await, 0);
    assert!(!vault.exists());
    assert!(!note.exists());
    let (user_id, detail): (Option<uuid::Uuid>, Option<String>) =
        sqlx::query_as("SELECT user_id, detail FROM auth_events WHERE kind = 'user_deleted'")
            .fetch_one(db).await.unwrap();
    assert_eq!(user_id, Some(d.admin_id), "the administrator who deleted it");
    assert!(detail.unwrap().contains("aya@ciacems.net"));
    assert_eq!(d.call(&d.employe, "GET", "/api/auth/me", None).await.0, 401);
}

#[sqlx::test]
async fn suppression_bloquee_par_les_traces(pool: PgPool) {
    let d = desk(pool).await;
    let mireille: uuid::Uuid = sqlx::query_scalar("SELECT id FROM users WHERE email = 'mireille@ciacems.net'")
        .fetch_one(&d.app.state.pool).await.unwrap();
    sqlx::query("INSERT INTO expense_orders (id, subject, beneficiary, payment_mode, created_by) VALUES (gen_random_uuid(), 'Essai', 'CIE', 'especes', $1)")
        .bind(mireille).execute(&d.app.state.pool).await.unwrap();
    let (s, b) = d.call(&d.admin, "GET", &format!("/api/admin/users/{mireille}/traces"), None).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b, json!({ "traces": [{ "label": "1 ordre de dépense", "count": 1 }], "deletable": false }));
    let (s, b) = d.delete(&d.admin, mireille, "Test Personne", GOOD).await;
    assert_eq!(
        (s, b["error"].as_str().unwrap_or_default()),
        (409, "Ce compte a laissé des traces à conserver : 1 ordre de dépense. Désactivez-le plutôt.")
    );
    assert!(d.exists(mireille).await);
}

#[sqlx::test]
async fn suppression_mauvais_mot_de_passe(pool: PgPool) {
    let d = desk(pool).await;
    let id = d.employe_id;
    let (s, b) = d.delete(&d.admin, id, "Aya", GOOD).await;
    assert_eq!((s, b["error"].as_str().unwrap_or_default()), (422, "Retapez exactement le nom de la personne."));
    for _ in 0..5 {
        let (s, b) = d.delete(&d.admin, id, " Test Personne ", "mauvais mot de passe").await;
        assert_eq!((s, b["error"].as_str().unwrap_or_default()), (422, "Le mot de passe de votre compte est incorrect."));
    }
    assert_eq!(d.delete(&d.admin, id, "Test Personne", GOOD).await.0, 429);
    assert!(d.exists(id).await);
}

#[sqlx::test]
async fn suppression_de_soi_refusee(pool: PgPool) {
    let d = desk(pool).await;
    let (s, b) = d.delete(&d.admin, d.admin_id, "Test Personne", GOOD).await;
    assert_eq!((s, b["error"].as_str().unwrap_or_default()), (422, "Vous ne pouvez pas supprimer votre propre compte."));
    let dg = d.app.user("dg@ciacems.net", Role::Direction).await;
    let dg_cookie = d.app.sign_in("dg@ciacems.net", GOOD, "10.0.7.5").await;
    assert_eq!(d.delete(&dg_cookie, d.employe_id, "Test Personne", GOOD).await.0, 403);
    assert_eq!(d.call(&dg_cookie, "GET", &format!("/api/admin/users/{dg}/traces"), None).await.0, 403);
    assert!(d.exists(d.employe_id).await);
}

#[sqlx::test]
async fn piece_creee_pendant_la_suppression(pool: PgPool) {
    let d = desk(pool).await;
    let id = d.employe_id;
    // A document is being written by this person while the administrator deletes the account.
    let mut writing = d.app.state.pool.begin().await.unwrap();
    sqlx::query("INSERT INTO expense_orders (id, subject, beneficiary, payment_mode, created_by) VALUES (gen_random_uuid(), 'Essai', 'CIE', 'especes', $1)")
        .bind(id)
        .execute(&mut *writing)
        .await
        .unwrap();
    let (deleted, ()) = tokio::join!(d.delete(&d.admin, id, "Test Personne", GOOD), async {
        tokio::time::sleep(std::time::Duration::from_millis(400)).await;
        writing.commit().await.unwrap();
    });
    assert_eq!(deleted.0, 409, "{}", deleted.1);
    assert!(d.exists(id).await);
    assert_eq!(d.count("SELECT count(*) FROM expense_orders WHERE created_by = $1", id).await, 1);
}
