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
    o.app.logged("expense_settings_changed", "prochain numéro : 46").await;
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
    o.app.logged("expense_settings_changed", "structure ajoutée : Bingerville").await;
    o.app.logged("expense_settings_changed", "structure modifiée : Bingerville 2").await;
    o.app.logged("expense_settings_changed", "catégorie ajoutée : Carburant").await;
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
        (
            refused(&|b| {
                b["lines"][0]["amount"] = json!(999_999_999_999i64);
                b["lines"][1]["amount"] = json!(999_999_999_999i64);
            }),
            "Total trop élevé : 999 999 999 999 FCFA au plus par ordre de dépense.",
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
    o.app.logged("expense_created", "brouillon — Dépenses de fonctionnement mars").await;
    o.app.logged("expense_deleted", "brouillon — Dépenses de fonctionnement mars").await;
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

// ---------------------------------------------------------------------------------------
// Task 3: supporting documents.

fn multipart(file_name: &str, bytes: &[u8]) -> (String, Vec<u8>) {
    let boundary = "----erp-test-boundary";
    let mut body = Vec::new();
    body.extend_from_slice(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\nContent-Type: application/octet-stream\r\n\r\n")
            .as_bytes(),
    );
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

const PDF: &[u8] = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n";

impl Office {
    async fn attach(&self, order: &str, name: &str, bytes: &[u8]) -> (u16, Value) {
        let (ct, body) = multipart(name, bytes);
        let (s, _, out) = self.app.raw("POST", &format!("/api/depenses/{order}/pieces"), Some(&ct), body, &self.assistante).await;
        (s.as_u16(), serde_json::from_slice(&out).unwrap_or(Value::Null))
    }
}

#[sqlx::test]
async fn piece_jointe_aller_retour(pool: PgPool) {
    let o = office(pool).await;
    let d = id(&o.draft().await);
    let (s, b) = o.attach(&d, "facture CIE é.pdf", PDF).await;
    assert_eq!(s, 201, "{b}");
    let pid = b["attachment"]["id"].as_str().unwrap().to_owned();
    assert_eq!(b["attachment"]["file_name"], "facture CIE é.pdf");
    let (_, order) = o.call(&o.dg, "GET", &format!("/api/depenses/{d}"), None).await;
    assert_eq!(order["order"]["attachments"][0]["mime"], "application/pdf");
    let (s, h, bytes) = o.app.raw("GET", &format!("/api/depenses/{d}/pieces/{pid}"), None, vec![], &o.dg).await;
    assert_eq!(s.as_u16(), 200);
    assert_eq!(bytes, PDF);
    assert!(h["cache-control"].to_str().unwrap().contains("no-store"));
    let seen: i64 = sqlx::query_scalar("SELECT count(*) FROM auth_events WHERE kind = 'depense_piece_ouverte' AND user_id = $1")
        .bind(o.dg_id)
        .fetch_one(&o.app.state.pool)
        .await
        .unwrap();
    assert_eq!(seen, 1);
    let (s, _, _) = o.app.raw("GET", &format!("/api/depenses/{d}/pieces/{pid}"), None, vec![], &o.admin).await;
    assert_eq!(s.as_u16(), 403);
    assert_eq!(o.call(&o.dg, "DELETE", &format!("/api/depenses/{d}/pieces/{pid}"), None).await.0, 403);
    assert_eq!(o.call(&o.assistante, "DELETE", &format!("/api/depenses/{d}/pieces/{pid}"), None).await.0, 204);
    o.app.logged("expense_attachment_deleted", "facture CIE é.pdf").await;
    let (s, _, _) = o.app.raw("GET", &format!("/api/depenses/{d}/pieces/{pid}"), None, vec![], &o.dg).await;
    assert_eq!(s.as_u16(), 404);
}

#[sqlx::test]
async fn piece_deguisee_refusee(pool: PgPool) {
    let o = office(pool).await;
    let d = id(&o.draft().await);
    let (s, b) = o.attach(&d, "facture.pdf", b"MZ\x90\x00").await;
    assert_eq!((s, b["error"].as_str().unwrap_or_default()), (422, "Joignez un PDF, une photo JPEG ou PNG."));
    let (s, _) = o.attach(&d, "notes.docx", b"PK\x03\x04rest").await;
    assert_eq!(s, 422);
}

#[sqlx::test]
async fn pas_de_piece_sur_un_od_signe(pool: PgPool) {
    let o = office(pool).await;
    let d = id(&o.draft().await);
    o.send_and_sign(&d).await;
    assert_eq!(o.attach(&d, "recu.pdf", PDF).await.0, 409);
}


// ---------------------------------------------------------------------------------------
// Task 4: the PDF.

impl Office {
    async fn pdf(&self, order: &str) -> (usize, String) {
        let (s, h, body) = self.app.raw("GET", &format!("/api/depenses/{order}/pdf"), None, vec![], &self.assistante).await;
        assert_eq!(s.as_u16(), 200);
        assert_eq!(h["content-type"], "application/pdf");
        let doc = lopdf::Document::load_mem(&body).expect("a valid PDF");
        let pages: Vec<u32> = doc.get_pages().keys().copied().collect();
        let text = doc.extract_text(&pages).unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ");
        (pages.len(), text)
    }
    async fn draft_with(&self, lines: Value) -> String {
        let mut body = self.body().await;
        body["lines"] = lines;
        let (s, b) = self.call(&self.assistante, "POST", "/api/depenses", Some(body)).await;
        assert_eq!(s, 201, "{b}");
        id(&b["order"])
    }
}

#[sqlx::test]
async fn pdf_du_brouillon(pool: PgPool) {
    let o = office(pool).await;
    let d = id(&o.draft().await);
    o.attach(&d, "facture-orange.pdf", PDF).await;
    let (_, text) = o.pdf(&d).await;
    for want in [
        "ORDRE DE DÉPENSE",
        "BROUILLON",
        "Abidjan, le 10 mars 2027",
        "Objet : Dépenses de fonctionnement mars",
        "Bénéficiaire : Orange CI et DGI",
        "Tingrela",
        "150 000",
        "cent cinquante mille francs CFA",
        "Mode de paiement prévu : Espèces",
        "facture-orange.pdf",
        "Préparé par : Test Personne",
        "Le Directeur Général",
    ] {
        assert!(text.contains(want), "« {want} » absent de : {text}");
    }
    assert!(!text.contains("Avancé par"));
}

#[sqlx::test]
async fn total_en_lettres(pool: PgPool) {
    let o = office(pool).await;
    let line = o.body().await["lines"][0].clone();
    let mut big = line.clone();
    big["amount"] = json!(999_999_999_999i64);
    let d = o.draft_with(json!([big])).await;
    let (_, text) = o.pdf(&d).await;
    let words = erp_api::modules::sales::money::in_words(999_999_999_999);
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(text.contains(&words), "« {words} » absent de : {text}");
    assert!(text.contains("999 999 999 999"));
}

#[sqlx::test]
async fn pdf_sur_plusieurs_pages(pool: PgPool) {
    let o = office(pool).await;
    let line = o.body().await["lines"][0].clone();
    let lines: Vec<Value> = (1..=30)
        .map(|n| {
            let mut l = line.clone();
            l["label"] = json!(format!("Fourniture numéro {n} avec un libellé assez long pour remplir la colonne"));
            l
        })
        .collect();
    let d = o.draft_with(json!(lines)).await;
    let (pages, text) = o.pdf(&d).await;
    assert!(pages >= 2, "{pages} page(s)");
    assert!(text.contains("Fourniture numéro 30"));
}

#[sqlx::test]
async fn pdf_interdit_a_l_admin(pool: PgPool) {
    let o = office(pool).await;
    let d = id(&o.draft().await);
    let (s, _, _) = o.app.raw("GET", &format!("/api/depenses/{d}/pdf"), None, vec![], &o.admin).await;
    assert_eq!(s.as_u16(), 403);
}

#[sqlx::test]
#[ignore = "écrit un PDF d'exemple pour un contrôle visuel"]
async fn exemple_visuel(pool: PgPool) {
    let o = office(pool).await;
    let mut body = o.body().await;
    body["advanced_by"] = json!(o.assistante_id);
    let (_, b) = o.call(&o.assistante, "POST", "/api/depenses", Some(body)).await;
    let d = id(&b["order"]);
    o.attach(&d, "facture-orange-mars.pdf", PDF).await;
    let (_, _, bytes) = o.app.raw("GET", &format!("/api/depenses/{d}/pdf"), None, vec![], &o.assistante).await;
    std::fs::write(std::env::var("OD_SAMPLE").unwrap(), bytes).unwrap();
}

// ---------------------------------------------------------------------------------------
// Task 5: sending to the parapheur, numbering.

impl Office {
    async fn give_initials(&self) {
        assert_eq!(self.set_initials(self.assistante_id, "Test Personne", "assistante", "MK").await, 204);
    }
    async fn send(&self, order: &str) -> (u16, Value) {
        self.call(&self.assistante, "POST", &format!("/api/depenses/{order}/envoyer"), Some(json!({}))).await
    }
    async fn get(&self, order: &str) -> Value {
        let (s, b) = self.call(&self.dg, "GET", &format!("/api/depenses/{order}"), None).await;
        assert_eq!(s, 200, "{b}");
        b["order"].clone()
    }
    async fn sign(&self, order: &str) {
        let rid = self.get(order).await["signature_request_id"].as_str().unwrap().to_owned();
        let (s, b) = self.call(&self.dg, "POST", "/api/signatures/sign", Some(json!({ "ids": [rid], "password": GOOD }))).await;
        assert_eq!(s, 200, "{b}");
    }
    async fn send_and_sign(&self, order: &str) {
        self.give_initials().await;
        let (s, b) = self.send(order).await;
        assert_eq!(s, 201, "{b}");
        self.sign(order).await;
    }
}

#[sqlx::test]
async fn envoi_numerote_et_signe(pool: PgPool) {
    let o = office(pool).await;
    o.give_initials().await;
    let d = id(&o.draft().await);
    let (s, b) = o.send(&d).await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["order"]["number"], "2027/03/001/CIACEMS/MK");
    assert_eq!(b["order"]["etat"], "au_parapheur");
    let (_, list) = o.call(&o.dg, "GET", "/api/signatures?vue=a_signer", None).await;
    let titles: Vec<&str> = list["requests"].as_array().unwrap().iter().map(|r| r["title"].as_str().unwrap()).collect();
    assert_eq!(titles, ["Ordre de dépense 2027/03/001/CIACEMS/MK — Dépenses de fonctionnement mars"]);
    assert_eq!(list["requests"][0]["category"], "administratif");
    o.sign(&d).await;
    assert_eq!(o.get(&d).await["etat"], "a_payer");
    let body = o.body().await;
    assert_eq!(o.call(&o.assistante, "PUT", &format!("/api/depenses/{d}"), Some(body)).await.0, 409);
    assert_eq!(o.call(&o.assistante, "DELETE", &format!("/api/depenses/{d}"), None).await.0, 409);
    assert_eq!(o.send(&d).await.0, 409);
    o.app.logged("expense_sent", "2027/03/001/CIACEMS/MK — Dépenses de fonctionnement mars — ").await;
    o.app.logged("expense_sent", " FCFA").await;
}

#[sqlx::test]
async fn numero_de_depart_respecte(pool: PgPool) {
    let o = office(pool).await;
    o.give_initials().await;
    o.call(&o.admin, "PUT", "/api/depenses/numero", Some(json!({ "next": 46 }))).await;
    let d = id(&o.draft().await);
    let (_, b) = o.send(&d).await;
    assert_eq!(b["order"]["number"], "2027/03/046/CIACEMS/MK");
    assert_eq!(o.settings().await["next_number"]["n"], 47);
    assert_eq!(o.call(&o.admin, "PUT", "/api/depenses/numero", Some(json!({ "next": 100 }))).await.0, 409);
}

#[sqlx::test]
async fn sans_initiales_refuse(pool: PgPool) {
    let o = office(pool).await;
    let d = id(&o.draft().await);
    let (s, b) = o.send(&d).await;
    assert_eq!((s, b["error"].as_str().unwrap_or_default()), (422, "Demandez à l'administrateur de renseigner vos initiales."));
    assert_eq!(o.get(&d).await["etat"], "brouillon");
}

#[sqlx::test]
async fn deux_envois_un_seul_numero(pool: PgPool) {
    let o = office(pool).await;
    o.give_initials().await;
    let d = id(&o.draft().await);
    let (a, b) = tokio::join!(o.send(&d), o.send(&d));
    let mut codes = [a.0, b.0];
    codes.sort();
    assert_eq!(codes, [201, 409]);
    assert_eq!(o.settings().await["next_number"]["n"], 2);
    let requests: i64 = sqlx::query_scalar("SELECT count(*) FROM signature_requests").fetch_one(&o.app.state.pool).await.unwrap();
    assert_eq!(requests, 1);
}

#[sqlx::test]
async fn sans_dg_le_numero_n_est_pas_consomme(pool: PgPool) {
    let o = office(pool).await;
    o.give_initials().await;
    let d = id(&o.draft().await);
    sqlx::query("UPDATE users SET is_active = FALSE WHERE id = $1").bind(o.dg_id).execute(&o.app.state.pool).await.unwrap();
    let (s, b) = o.send(&d).await;
    assert_eq!(s, 422, "{b}");
    let (_, again) = o.call(&o.assistante, "GET", &format!("/api/depenses/{d}"), None).await;
    assert_eq!(again["order"]["etat"], "brouillon");
    assert_eq!(o.settings().await["next_number"]["n"], 1);
}

#[sqlx::test]
async fn le_parapheur_ne_touche_pas_un_od(pool: PgPool) {
    let o = office(pool).await;
    o.give_initials().await;
    let d = id(&o.draft().await);
    o.send(&d).await;
    let rid = o.get(&d).await["signature_request_id"].as_str().unwrap().to_owned();
    let message = "Ce document vient des Dépenses : annulez-le ou renvoyez-le depuis l'ordre de dépense.";
    let (s, b) = o.call(&o.assistante, "POST", &format!("/api/signatures/{rid}/cancel"), None).await;
    assert_eq!((s, b["error"].as_str().unwrap_or_default()), (409, message));
    let (ct, body) = multipart("autre.pdf", PDF);
    let (s, _, out) = o.app.raw("POST", &format!("/api/signatures/{rid}/version"), Some(&ct), body, &o.assistante).await;
    let out: Value = serde_json::from_slice(&out).unwrap_or(Value::Null);
    assert_eq!((s.as_u16(), out["error"].as_str().unwrap_or_default()), (409, message));
}

// ---------------------------------------------------------------------------------------
// Task 6: refusal, sending again, cancelling.

impl Office {
    async fn refuse(&self, order: &str, comment: &str) {
        let rid = self.get(order).await["signature_request_id"].as_str().unwrap().to_owned();
        let (s, b) = self.call(&self.dg, "POST", &format!("/api/signatures/{rid}/refuse"), Some(json!({ "comment": comment }))).await;
        assert_eq!(s, 200, "{b}");
    }
    async fn cancel(&self, order: &str, reason: &str) -> (u16, Value) {
        self.call(&self.assistante, "POST", &format!("/api/depenses/{order}/annuler"), Some(json!({ "reason": reason }))).await
    }
}

#[sqlx::test]
async fn refus_correction_renvoi(pool: PgPool) {
    let o = office(pool).await;
    o.give_initials().await;
    let d = id(&o.draft().await);
    o.send(&d).await;
    let number = o.get(&d).await["number"].clone();
    o.refuse(&d, "Joindre la facture").await;
    let g = o.get(&d).await;
    assert_eq!(g["etat"], "refuse");
    assert_eq!(g["decision_comment"], "Joindre la facture");
    let mut body = o.body().await;
    body["lines"][0]["amount"] = json!(35000);
    body["subject"] = json!("Charges corrigées");
    body["urgent"] = json!(true);
    let (s, b) = o.call(&o.assistante, "PUT", &format!("/api/depenses/{d}"), Some(body)).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(o.attach(&d, "facture.pdf", PDF).await.0, 201);
    let (s, b) = o.call(&o.assistante, "POST", &format!("/api/depenses/{d}/renvoyer"), Some(json!({ "note": "Facture jointe" }))).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["order"]["etat"], "au_parapheur");
    assert_eq!(b["order"]["number"], number);
    assert_eq!(b["order"]["total"], 155000);
    let rid = b["order"]["signature_request_id"].as_str().unwrap().to_owned();
    let (_, r) = o.call(&o.dg, "GET", &format!("/api/signatures/{rid}"), None).await;
    assert_eq!(r["request"]["version"], 2);
    assert_eq!(r["request"]["title"], format!("Ordre de dépense {} — Charges corrigées", number.as_str().unwrap()));
    assert_eq!(r["request"]["urgent"], true);
    assert_eq!(o.call(&o.assistante, "POST", &format!("/api/depenses/{d}/renvoyer"), Some(json!({}))).await.0, 409);
    o.app.logged("expense_resent", "Charges corrigées — 155 000 FCFA").await;
}

#[sqlx::test]
async fn annuler_au_parapheur(pool: PgPool) {
    let o = office(pool).await;
    o.give_initials().await;
    let d = id(&o.draft().await);
    o.send(&d).await;
    let (s, b) = o.cancel(&d, "Dépense reportée").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["order"]["etat"], "annule");
    assert_eq!(b["order"]["cancel_reason"], "Dépense reportée");
    assert_eq!(b["order"]["number"], "2027/03/001/CIACEMS/MK");
    let rid = b["order"]["signature_request_id"].as_str().unwrap().to_owned();
    let (_, r) = o.call(&o.dg, "GET", &format!("/api/signatures/{rid}"), None).await;
    assert_eq!(r["request"]["status"], "annule");
    assert_eq!(o.cancel(&d, "encore").await.0, 409);
    o.app.logged("expense_cancelled", "2027/03/001/CIACEMS/MK").await;
    o.app.logged("expense_cancelled", "motif : Dépense reportée").await;
}

#[sqlx::test]
async fn annuler_un_od_signe(pool: PgPool) {
    let o = office(pool).await;
    let d = id(&o.draft().await);
    o.send_and_sign(&d).await;
    let doc = o.get(&d).await["signed_document_id"].as_str().unwrap().to_owned();
    let (s, b) = o.cancel(&d, "Facture annulée par le fournisseur").await;
    assert_eq!(s, 200, "{b}");
    let (s, doc) = o.call(&o.dg, "GET", &format!("/api/documents/{doc}"), None).await;
    assert_eq!(s, 200, "{doc}");
    assert!(doc["document"]["title"].as_str().unwrap().starts_with("ANNULÉ — "), "{doc}");
    let description = doc["document"]["description"].as_str().unwrap_or_default();
    assert!(description.contains("Ordre de dépense annulé le 10 mars 2027 : Facture annulée par le fournisseur"), "{description}");
}

#[sqlx::test]
async fn motif_obligatoire(pool: PgPool) {
    let o = office(pool).await;
    o.give_initials().await;
    let d = id(&o.draft().await);
    o.send(&d).await;
    let (s, b) = o.cancel(&d, "  ").await;
    assert_eq!((s, b["error"].as_str().unwrap_or_default()), (422, "Indiquez le motif de l'annulation."));
    let draft = id(&o.draft().await);
    assert_eq!(o.cancel(&draft, "inutile").await.0, 409);
    assert_eq!(o.call(&o.dg, "POST", &format!("/api/depenses/{d}/annuler"), Some(json!({ "reason": "x" }))).await.0, 403);
}

#[sqlx::test]
async fn numero_jamais_reutilise(pool: PgPool) {
    let o = office(pool).await;
    o.give_initials().await;
    let first = id(&o.draft().await);
    o.send(&first).await;
    o.cancel(&first, "Erreur de saisie").await;
    let second = id(&o.draft().await);
    let (_, b) = o.send(&second).await;
    assert_eq!(b["order"]["number"], "2027/03/002/CIACEMS/MK");
}
