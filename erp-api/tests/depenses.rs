//! Dépenses et caisse, lot 1: expense orders, their PDF and the parapheur.

mod common;

use common::*;
use erp_api::users::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use time::macros::date;

struct Office {
    app: App,
    dg: String,
    assistante: String,
    admin: String,
    employe: String,
    dg_id: uuid::Uuid,
    assistante_id: uuid::Uuid,
}

async fn office(pool: PgPool) -> Office {
    let app = App::new(pool, |c| c.today_override = Some(date!(2027 - 03 - 10)));
    let dg_id = app.user("dg@ciacems.net", Role::Direction).await;
    let assistante_id = app.user("mireille@ciacems.net", Role::Assistante).await;
    app.user("cto@ciacems.net", Role::Admin).await;
    app.user("aya@ciacems.net", Role::Employe).await;
    Office {
        dg: app.sign_in("dg@ciacems.net", GOOD, "10.0.9.1").await,
        assistante: app.sign_in("mireille@ciacems.net", GOOD, "10.0.9.2").await,
        admin: app.sign_in("cto@ciacems.net", GOOD, "10.0.9.3").await,
        employe: app.sign_in("aya@ciacems.net", GOOD, "10.0.9.4").await,
        dg_id,
        assistante_id,
        app,
    }
}

impl Office {
    async fn call(&self, who: &str, method: &str, path: &str, body: Option<Value>) -> (u16, Value) {
        let r = self.app.call(method, path, body, who, "10.0.9.9").await;
        (r.status.as_u16(), r.body)
    }
    async fn settings(&self) -> Value {
        let (s, b) = self
            .call(&self.assistante, "GET", "/api/depenses/parametres", None)
            .await;
        assert_eq!(s, 200, "{b}");
        b
    }
    /// Id of a structure or category by name.
    async fn id_of(&self, list: &str, name: &str) -> String {
        let s = self.settings().await;
        s[list]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["name"] == name)
            .unwrap_or_else(|| panic!("{name} absent"))["id"]
            .as_str()
            .unwrap()
            .to_owned()
    }
    async fn set_initials(
        &self,
        user: uuid::Uuid,
        full_name: &str,
        role: &str,
        initials: &str,
    ) -> u16 {
        let body = json!({ "full_name": full_name, "role": role, "initials": initials });
        self.call(
            &self.admin,
            "PUT",
            &format!("/api/staff/{user}"),
            Some(body),
        )
        .await
        .0
    }
}

// ---------------------------------------------------------------------------------------
// Task 1: settings.

#[sqlx::test]
async fn parametres_initiaux(pool: PgPool) {
    let o = office(pool).await;
    let s = o.settings().await;
    let names: Vec<&str> = s["structures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["CIACEMS", "CPDK", "CPMT", "Tingrela"]);
    assert_eq!(s["categories"].as_array().unwrap().len(), 11);
    assert_eq!(s["categories"][0]["name"], "Loyer");
    assert_eq!(s["next_number"], json!({ "year": 2027, "n": 1 }));
}

#[sqlx::test]
async fn admin_fixe_le_numero_de_depart(pool: PgPool) {
    let o = office(pool).await;
    assert_eq!(
        o.call(
            &o.admin,
            "PUT",
            "/api/depenses/numero",
            Some(json!({ "next": 46 }))
        )
        .await
        .0,
        204
    );
    assert_eq!(o.settings().await["next_number"]["n"], 46);
    assert_eq!(
        o.call(
            &o.assistante,
            "PUT",
            "/api/depenses/numero",
            Some(json!({ "next": 50 }))
        )
        .await
        .0,
        403
    );
    assert_eq!(
        o.call(
            &o.admin,
            "PUT",
            "/api/depenses/numero",
            Some(json!({ "next": 0 }))
        )
        .await
        .0,
        422
    );
}

#[sqlx::test]
async fn admin_gere_les_structures(pool: PgPool) {
    let o = office(pool).await;
    let (s, b) = o
        .call(
            &o.admin,
            "POST",
            "/api/depenses/structures",
            Some(json!({ "name": "Bingerville" })),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let id = b["structure"]["id"].as_str().unwrap().to_owned();
    let (s, _) = o
        .call(
            &o.admin,
            "PUT",
            &format!("/api/depenses/structures/{id}"),
            Some(json!({ "name": "Bingerville 2", "active": false })),
        )
        .await;
    assert_eq!(s, 204);
    let found = o.settings().await["structures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["id"] == id.as_str())
        .cloned()
        .unwrap();
    assert_eq!(found["name"], "Bingerville 2");
    assert_eq!(found["active"], false);
    assert_eq!(
        o.call(
            &o.admin,
            "POST",
            "/api/depenses/structures",
            Some(json!({ "name": "CPDK" }))
        )
        .await
        .0,
        409
    );
    assert_eq!(
        o.call(
            &o.assistante,
            "POST",
            "/api/depenses/structures",
            Some(json!({ "name": "X" }))
        )
        .await
        .0,
        403
    );
    let (s, _) = o
        .call(
            &o.admin,
            "POST",
            "/api/depenses/categories",
            Some(json!({ "name": "Carburant" })),
        )
        .await;
    assert_eq!(s, 201);
}

#[sqlx::test]
async fn initiales_du_personnel(pool: PgPool) {
    let o = office(pool).await;
    assert_eq!(
        o.set_initials(o.assistante_id, "Mireille Kouamé", "assistante", "mk")
            .await,
        204
    );
    let stored: Option<String> = sqlx::query_scalar("SELECT initials FROM users WHERE id = $1")
        .bind(o.assistante_id)
        .fetch_one(&o.app.state.pool)
        .await
        .unwrap();
    assert_eq!(stored.as_deref(), Some("MK"));
    assert_eq!(
        o.set_initials(o.assistante_id, "Mireille Kouamé", "assistante", "M")
            .await,
        422
    );
    assert_eq!(
        o.set_initials(o.assistante_id, "Mireille Kouamé", "assistante", "MKOU5")
            .await,
        422
    );
}

#[sqlx::test]
async fn employe_exclu(pool: PgPool) {
    let o = office(pool).await;
    assert_eq!(
        o.call(&o.employe, "GET", "/api/depenses/parametres", None)
            .await
            .0,
        403
    );
    let _ = (&o.dg, o.dg_id);
}

// ---------------------------------------------------------------------------------------
// Task 2: drafts.

impl Office {
    /// A two-line order: internet for CIACEMS, a tax for Tingrela.
    async fn body(&self) -> Value {
        json!({
            "subject": "Dépenses de fonctionnement mars",
            "beneficiary": "Orange CI et DGI",
            "payment_mode": "especes",
            "urgent": false,
            "lines": [
                { "label": "Internet mars", "structure_id": self.id_of("structures", "CIACEMS").await,
                  "category_id": self.id_of("categories", "Internet et téléphone").await, "amount": 30000 },
                { "label": "Impôt synthétique", "structure_id": self.id_of("structures", "Tingrela").await,
                  "category_id": self.id_of("categories", "Impôts et taxes").await, "amount": 120000 },
            ]
        })
    }
    async fn draft(&self) -> Value {
        let body = self.body().await;
        let (s, b) = self
            .call(&self.assistante, "POST", "/api/depenses", Some(body))
            .await;
        assert_eq!(s, 201, "{b}");
        b["order"].clone()
    }
}

fn id(order: &Value) -> String {
    order["id"].as_str().unwrap().to_owned()
}

#[sqlx::test]
async fn brouillon_cree_et_relu(pool: PgPool) {
    let o = office(pool).await;
    let d = o.draft().await;
    assert_eq!(d["etat"], "brouillon");
    assert_eq!(d["number"], Value::Null);
    assert_eq!(d["total"], 150000);
    assert_eq!(d["lines"][1]["structure"], "Tingrela");
    assert_eq!(d["lines"][0]["category"], "Internet et téléphone");
    assert_eq!(d["created_by_name"], "Test Personne");
    let (s, b) = o
        .call(&o.dg, "GET", &format!("/api/depenses/{}", id(&d)), None)
        .await;
    assert_eq!(s, 200);
    assert_eq!(b["order"]["total"], 150000);
    assert_eq!(
        o.call(&o.admin, "GET", &format!("/api/depenses/{}", id(&d)), None)
            .await
            .0,
        403
    );
    assert_eq!(o.call(&o.admin, "GET", "/api/depenses", None).await.0, 403);
}

#[sqlx::test]
async fn lignes_et_montants_valides(pool: PgPool) {
    let o = office(pool).await;
    let base = o.body().await;
    let refused = |mutate: &dyn Fn(&mut Value)| {
        let mut b = base.clone();
        mutate(&mut b);
        b
    };
    let line = base["lines"][0].clone();
    let cases: Vec<(Value, &str)> = vec![
        (
            refused(&|b| b["lines"] = json!([])),
            "Ajoutez au moins une ligne.",
        ),
        (
            refused(&|b| b["lines"] = json!(vec![line.clone(); 31])),
            "30 lignes au plus par ordre de dépense.",
        ),
        (
            refused(&|b| b["lines"][0]["amount"] = json!(0)),
            "Montant invalide.",
        ),
        (
            refused(&|b| b["lines"][0]["amount"] = json!(1_000_000_000_000i64)),
            "Montant invalide.",
        ),
    ];
    for (body, message) in cases {
        let (s, b) = o
            .call(&o.assistante, "POST", "/api/depenses", Some(body))
            .await;
        assert_eq!(
            (s, b["error"].as_str().unwrap_or_default()),
            (422, message),
            "{b}"
        );
    }
    let cpmt = o.id_of("structures", "CPMT").await;
    o.call(
        &o.admin,
        "PUT",
        &format!("/api/depenses/structures/{cpmt}"),
        Some(json!({ "name": "CPMT", "active": false })),
    )
    .await;
    let body = refused(&|b| b["lines"][0]["structure_id"] = json!(cpmt));
    let (s, b) = o
        .call(&o.assistante, "POST", "/api/depenses", Some(body))
        .await;
    assert_eq!(
        (s, b["error"].as_str().unwrap_or_default()),
        (422, "Structure inconnue ou désactivée.")
    );
}

#[sqlx::test]
async fn seule_l_assistante_ecrit(pool: PgPool) {
    let o = office(pool).await;
    let d = o.draft().await;
    let body = o.body().await;
    assert_eq!(
        o.call(&o.dg, "POST", "/api/depenses", Some(body.clone()))
            .await
            .0,
        403
    );
    assert_eq!(
        o.call(
            &o.dg,
            "PUT",
            &format!("/api/depenses/{}", id(&d)),
            Some(body)
        )
        .await
        .0,
        403
    );
    assert_eq!(
        o.call(&o.dg, "DELETE", &format!("/api/depenses/{}", id(&d)), None)
            .await
            .0,
        403
    );
}

#[sqlx::test]
async fn modifier_et_supprimer_un_brouillon(pool: PgPool) {
    let o = office(pool).await;
    let d = o.draft().await;
    let mut body = o.body().await;
    body["lines"] = json!([body["lines"][1].clone()]);
    body["advanced_by"] = json!(o.assistante_id);
    let (s, b) = o
        .call(
            &o.assistante,
            "PUT",
            &format!("/api/depenses/{}", id(&d)),
            Some(body),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["order"]["lines"].as_array().unwrap().len(), 1);
    assert_eq!(b["order"]["total"], 120000);
    assert_eq!(b["order"]["advanced_by_name"], "Test Personne");
    assert_eq!(
        o.call(
            &o.assistante,
            "DELETE",
            &format!("/api/depenses/{}", id(&d)),
            None
        )
        .await
        .0,
        204
    );
    assert_eq!(
        o.call(
            &o.assistante,
            "GET",
            &format!("/api/depenses/{}", id(&d)),
            None
        )
        .await
        .0,
        404
    );
}

#[sqlx::test]
async fn liste_filtree(pool: PgPool) {
    let o = office(pool).await;
    o.draft().await;
    let mut other = o.body().await;
    other["subject"] = json!("Recharge CIE");
    other["beneficiary"] = json!("CIE");
    other["lines"] = json!([{ "label": "Recharge compteur", "structure_id": o.id_of("structures", "CPDK").await,
                               "category_id": o.id_of("categories", "Électricité et eau").await, "amount": 25000 }]);
    assert_eq!(
        o.call(&o.assistante, "POST", "/api/depenses", Some(other))
            .await
            .0,
        201
    );
    let (_, b) = o
        .call(&o.dg, "GET", "/api/depenses?etat=brouillon", None)
        .await;
    assert_eq!(b["orders"].as_array().unwrap().len(), 2);
    let (_, b) = o.call(&o.dg, "GET", "/api/depenses?q=CIE", None).await;
    assert_eq!(b["orders"].as_array().unwrap().len(), 1);
    assert_eq!(b["orders"][0]["subject"], "Recharge CIE");
    assert_eq!(b["orders"][0]["structures"], json!(["CPDK"]));
    let (_, b) = o
        .call(&o.dg, "GET", "/api/depenses?q=synthétique", None)
        .await;
    assert_eq!(b["orders"].as_array().unwrap().len(), 1);
    let (_, b) = o
        .call(&o.dg, "GET", "/api/depenses?etat=a_payer", None)
        .await;
    assert_eq!(b["orders"].as_array().unwrap().len(), 0);
}
