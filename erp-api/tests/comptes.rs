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

    // New address: normalised, sessions closed, logged.
    let (s, b) = d.call(&d.admin, "PUT", &path, Some(Desk::staff("Nouveau@CIACEMS.net"))).await;
    assert_eq!(s, 204, "{b}");
    assert_eq!(d.email_of(d.employe_id).await, "nouveau@ciacems.net");
    assert_eq!(d.call(&d.employe, "GET", "/api/auth/me", None).await.0, 401);
    let detail: String = sqlx::query_scalar("SELECT detail FROM auth_events WHERE kind = 'email_changed' AND user_id = $1")
        .bind(d.employe_id)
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
