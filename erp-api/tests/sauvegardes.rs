//! Backups to the office Google Drive, end to end against the local fake Drive.
#![allow(deprecated)] // classic X25519 keys: the age tool installed here only knows these

mod common;

use std::{io::Read, path::PathBuf, process::Stdio, time::Duration};

use axum::http::StatusCode;
use common::{fake_drive::FakeDrive, *};
use erp_api::{backup, config::Config, users::Role};
use serde_json::{Value, json};
use sqlx::PgPool;
use time::macros::datetime;
use uuid::Uuid;

const IP: &str = "10.9.0.1";

struct T {
    app: App,
    fake: FakeDrive,
    root: String,
    identity: age::x25519::Identity,
}

/// The URL of the throwaway database `sqlx::test` made for this test.
async fn test_url(pool: &PgPool) -> String {
    let name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(pool)
        .await
        .unwrap();
    let base = std::env::var("DATABASE_URL").unwrap();
    let (server, _) = base.rsplit_once('/').unwrap();
    format!("{server}/{name}")
}

async fn setup(pool: PgPool, tweak: impl FnOnce(&mut Config)) -> T {
    let url = test_url(&pool).await;
    let fake = FakeDrive::start().await;
    let identity = age::x25519::Identity::generate();
    let app = App::new(pool, |c| {
        c.database_url = url;
        fake.configure(c);
        c.backup_age_recipient = Some(identity.to_public().to_string());
        tweak(c);
    });
    app.user("root@ciacems.net", Role::Admin).await;
    let root = app.sign_in("root@ciacems.net", GOOD, IP).await;
    T {
        app,
        fake,
        root,
        identity,
    }
}

async fn page(t: &T) -> Value {
    let r = t
        .app
        .call("GET", "/api/admin/sauvegardes", None, &t.root, IP)
        .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    r.body
}

fn state_of(url: &str) -> String {
    url::Url::parse(url)
        .unwrap()
        .query_pairs()
        .find(|(k, _)| k == "state")
        .unwrap()
        .1
        .into_owned()
}

async fn connect(t: &T) {
    let r = t
        .app
        .call(
            "POST",
            "/api/admin/sauvegardes/google/debut",
            None,
            &t.root,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    let state = state_of(r.body["url"].as_str().unwrap());
    let r = t
        .app
        .call(
            "POST",
            "/api/admin/sauvegardes/google/retour",
            Some(json!({"code": common::fake_drive::CODE, "state": state})),
            &t.root,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
}

async fn launch(t: &T) -> String {
    let r = t
        .app
        .call("POST", "/api/admin/sauvegardes/lancer", None, &t.root, IP)
        .await;
    assert_eq!(r.status, StatusCode::ACCEPTED, "{:?}", r.body);
    r.body["id"].as_str().unwrap().to_owned()
}

/// Waits for the backup to end and returns its line.
async fn wait_done(t: &T, id: &str) -> Value {
    for _ in 0..400 {
        let p = page(t).await;
        if let Some(b) = p["backups"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["id"] == id)
            && b["status"] != "en_cours"
        {
            return b.clone();
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("la sauvegarde {id} ne se termine pas");
}

async fn wait_all_done(t: &T) {
    for _ in 0..400 {
        if page(t).await["running"] == false {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("une sauvegarde ne se termine pas");
}

fn untar(identity: &age::x25519::Identity, bytes: &[u8]) -> PathBuf {
    use std::io::Write;
    let mut r = age::Decryptor::new(bytes)
        .unwrap()
        .decrypt(std::iter::once(identity as &dyn age::Identity))
        .unwrap();
    let mut tar = Vec::new();
    r.read_to_end(&mut tar).unwrap();
    let dir = std::env::temp_dir().join(format!("erp-restore-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut child = std::process::Command::new("tar")
        .arg("xf")
        .arg("-")
        .arg("-C")
        .arg(&dir)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(&tar).unwrap();
    assert!(child.wait().unwrap().success());
    dir
}

fn put_document(t: &T, rel: &str, bytes: &[u8]) {
    let path = t.app.state.config.documents_dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

fn mails_to(t: &T, to: &str, subject_part: &str) -> usize {
    t.app
        .outbox
        .lock()
        .unwrap()
        .iter()
        .filter(|m| m.to == to && m.subject.contains(subject_part))
        .count()
}

#[sqlx::test]
async fn connexion_google(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    let r = t
        .app
        .call(
            "POST",
            "/api/admin/sauvegardes/google/debut",
            None,
            &t.root,
            IP,
        )
        .await;
    let url = r.body["url"].as_str().unwrap();
    for part in [
        "drive.file",
        "access_type=offline",
        "prompt=consent",
        "redirect_uri=http%3A%2F%2Flocalhost%3A5174%2Fsauvegardes%2Fgoogle",
    ] {
        assert!(url.contains(part), "{part} : {url}");
    }
    let r = t
        .app
        .call(
            "POST",
            "/api/admin/sauvegardes/google/retour",
            Some(json!({"code": common::fake_drive::CODE, "state": state_of(url)})),
            &t.root,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_eq!(r.body["email"], common::fake_drive::EMAIL);
    let p = page(&t).await;
    assert_eq!(p["drive"]["email"], common::fake_drive::EMAIL);
    assert_eq!(p["missing"], json!([]));
    let text = p.to_string();
    assert!(
        !text.contains("refresh-de-test")
            && !text.contains("secret-de-test")
            && !text.contains("access-de-test"),
        "{text}"
    );
    let sealed: Vec<u8> = sqlx::query_scalar("SELECT refresh_sealed FROM drive_connection")
        .fetch_one(&t.app.state.pool)
        .await
        .unwrap();
    assert!(
        !sealed.windows(15).any(|w| w == b"refresh-de-test"),
        "jeton stocké en clair"
    );
    t.app
        .logged("drive_connected", common::fake_drive::EMAIL)
        .await;
    // Disconnect.
    let r = t
        .app
        .call("DELETE", "/api/admin/sauvegardes/google", None, &t.root, IP)
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert_eq!(page(&t).await["drive"], Value::Null);
    t.app
        .logged("drive_disconnected", common::fake_drive::EMAIL)
        .await;
}

#[sqlx::test]
async fn etat_refuse(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    let retour = |state: String, who: String| {
        let app = &t.app;
        async move {
            app.call(
                "POST",
                "/api/admin/sauvegardes/google/retour",
                Some(json!({"code": common::fake_drive::CODE, "state": state})),
                &who,
                IP,
            )
            .await
        }
    };
    let r = retour("inconnu".into(), t.root.clone()).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"], "Lien de connexion expiré, recommencez.");
    // Another administrator's session cannot use it.
    t.app.user("cto@ciacems.net", Role::Admin).await;
    let other = t.app.sign_in("cto@ciacems.net", GOOD, IP).await;
    let url = t
        .app
        .call(
            "POST",
            "/api/admin/sauvegardes/google/debut",
            None,
            &t.root,
            IP,
        )
        .await
        .body["url"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        retour(state_of(&url), other).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    // Used once, then refused.
    assert_eq!(
        retour(state_of(&url), t.root.clone()).await.status,
        StatusCode::OK
    );
    assert_eq!(
        retour(state_of(&url), t.root.clone()).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    // Expired.
    let url = t
        .app
        .call(
            "POST",
            "/api/admin/sauvegardes/google/debut",
            None,
            &t.root,
            IP,
        )
        .await
        .body["url"]
        .as_str()
        .unwrap()
        .to_owned();
    sqlx::query("UPDATE drive_oauth_states SET created_at = now() - interval '11 minutes'")
        .execute(&t.app.state.pool)
        .await
        .unwrap();
    assert_eq!(
        retour(state_of(&url), t.root.clone()).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[sqlx::test]
async fn sauvegarde_manuelle_complete(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    connect(&t).await;
    put_document(&t, "conges/certificat.pdf", b"certificat");
    let id = launch(&t).await;
    let b = wait_done(&t, &id).await;
    assert_eq!(b["status"], "reussie", "{b}");
    assert_eq!(b["trigger"], "manuel");
    assert_eq!(b["on_drive"], true);
    let files = t.fake.files();
    assert_eq!(files.len(), 1);
    assert_eq!(b["file_name"], files[0].name.as_str());
    assert_eq!(b["size_bytes"], files[0].bytes.len() as u64);
    assert!(files[0].name.starts_with("erp-ciacems-") && files[0].name.ends_with(".tar.age"));
    let out = untar(&t.identity, &files[0].bytes);
    assert_eq!(
        std::fs::read(out.join("documents/conges/certificat.pdf")).unwrap(),
        b"certificat"
    );
    assert!(std::fs::metadata(out.join("base.dump")).unwrap().len() > 1000);
    assert!(
        std::fs::read_to_string(out.join("LISEZMOI.txt"))
            .unwrap()
            .contains("pg_restore")
    );
    t.app.logged("backup_succeeded", &files[0].name).await;
    let p = page(&t).await;
    assert_eq!(p["running"], false);
    assert_eq!(p["drive_used_bytes"], files[0].bytes.len() as u64);
    assert!(p["last_success"]["finished_at"].is_string());
    // The work folder is gone.
    let work = t
        .app
        .state
        .config
        .documents_dir
        .join(".sauvegarde-en-cours");
    assert_eq!(std::fs::read_dir(&work).map(|d| d.count()).unwrap_or(0), 0);
}

#[sqlx::test]
async fn une_seule_a_la_fois(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    connect(&t).await;
    sqlx::query("INSERT INTO backups (id, trigger, status) VALUES ($1, 'nuit', 'en_cours')")
        .bind(Uuid::new_v4())
        .execute(&t.app.state.pool)
        .await
        .unwrap();
    let r = t
        .app
        .call("POST", "/api/admin/sauvegardes/lancer", None, &t.root, IP)
        .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"], "Une sauvegarde est déjà en cours.");
    assert_eq!(page(&t).await["running"], true);
}

#[sqlx::test]
async fn echec_d_envoi_note_et_alerte(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    t.app.user("cto@ciacems.net", Role::Admin).await;
    t.app.user("dg@ciacems.net", Role::Direction).await;
    connect(&t).await;
    t.fake.set_down(true);
    let id = launch(&t).await;
    let b = wait_done(&t, &id).await;
    assert_eq!(b["status"], "echouee");
    assert_eq!(b["on_drive"], false);
    assert!(b["error"].as_str().unwrap().contains("503"), "{b}");
    assert!(t.fake.files().is_empty());
    for admin in ["root@ciacems.net", "cto@ciacems.net"] {
        assert_eq!(
            mails_to(&t, admin, "Sauvegarde de l'ERP échouée"),
            1,
            "{admin}"
        );
    }
    assert_eq!(mails_to(&t, "dg@ciacems.net", "Sauvegarde"), 0);
    t.app.logged("backup_failed", "503").await;
    let work = t
        .app
        .state
        .config
        .documents_dir
        .join(".sauvegarde-en-cours");
    assert_eq!(std::fs::read_dir(&work).map(|d| d.count()).unwrap_or(0), 0);
}

#[sqlx::test]
async fn acces_revoque(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    connect(&t).await;
    t.fake.revoke();
    let id = launch(&t).await;
    let b = wait_done(&t, &id).await;
    assert_eq!(b["status"], "echouee");
    assert_eq!(
        b["error"],
        "Accès au Drive refusé : reconnectez Google Drive."
    );
    assert_eq!(
        mails_to(&t, "root@ciacems.net", "Sauvegarde de l'ERP échouée"),
        1
    );
}

#[sqlx::test]
async fn sauvegarde_interrompue_liberee(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    connect(&t).await;
    let stuck = Uuid::new_v4();
    sqlx::query("INSERT INTO backups (id, trigger, status) VALUES ($1, 'nuit', 'en_cours')")
        .bind(stuck)
        .execute(&t.app.state.pool)
        .await
        .unwrap();
    // The plain dump of the cut backup is still on disk.
    let left = t
        .app
        .state
        .config
        .documents_dir
        .join(".sauvegarde-en-cours")
        .join(stuck.to_string());
    std::fs::create_dir_all(&left).unwrap();
    std::fs::write(left.join("base.dump"), b"dump en clair").unwrap();
    backup::recover(&t.app.state).await.unwrap();
    assert!(!left.exists(), "le dump en clair est resté sur le disque");
    let b = page(&t).await["backups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["id"] == stuck.to_string())
        .unwrap()
        .clone();
    assert_eq!(b["status"], "echouee");
    assert_eq!(b["error"], "Interrompue (redémarrage du serveur).");
    let id = launch(&t).await;
    assert_eq!(wait_done(&t, &id).await["status"], "reussie");
}

#[sqlx::test]
async fn configuration_incomplete(pool: PgPool) {
    let t = setup(pool, |c| c.backup_age_recipient = None).await;
    assert_eq!(page(&t).await["missing"], json!(["BACKUP_AGE_RECIPIENT"]));
    for path in [
        "/api/admin/sauvegardes/lancer",
        "/api/admin/sauvegardes/google/debut",
    ] {
        let r = t.app.call("POST", path, None, &t.root, IP).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{path}");
        assert_eq!(
            r.body["error"], "Sauvegarde non configurée : BACKUP_AGE_RECIPIENT.",
            "{path}"
        );
    }
    backup::tick(&t.app.state, datetime!(2027-01-05 3:00 UTC)).await;
    assert_eq!(page(&t).await["backups"], json!([]));
}

#[sqlx::test]
async fn pas_connecte(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    let r = t
        .app
        .call("POST", "/api/admin/sauvegardes/lancer", None, &t.root, IP)
        .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"], "Connectez d'abord Google Drive.");
}

#[sqlx::test]
async fn nuit_une_fois_par_jour(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    connect(&t).await;
    let count = || async { page(&t).await["backups"].as_array().unwrap().len() };
    backup::tick(&t.app.state, datetime!(2027-01-05 1:59 UTC)).await;
    assert_eq!(count().await, 0);
    backup::tick(&t.app.state, datetime!(2027-01-05 2:00 UTC)).await;
    wait_all_done(&t).await;
    assert_eq!(count().await, 1);
    assert_eq!(page(&t).await["backups"][0]["trigger"], "nuit");
    backup::tick(&t.app.state, datetime!(2027-01-05 3:00 UTC)).await;
    wait_all_done(&t).await;
    assert_eq!(count().await, 1);
    // Next night.
    backup::tick(&t.app.state, datetime!(2027-01-06 2:01 UTC)).await;
    wait_all_done(&t).await;
    assert_eq!(count().await, 2);
}

#[sqlx::test]
async fn alerte_48h_une_fois_par_jour(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    connect(&t).await;
    sqlx::query("UPDATE drive_connection SET connected_at = '2027-01-01T08:00:00Z'")
        .execute(&t.app.state.pool)
        .await
        .unwrap();
    // Before 02:00 no backup starts; nothing has succeeded since the connection.
    backup::tick(&t.app.state, datetime!(2027-01-02 1:00 UTC)).await;
    assert_eq!(
        mails_to(&t, "root@ciacems.net", "Aucune sauvegarde"),
        0,
        "connecté depuis moins de 48 h"
    );
    backup::tick(&t.app.state, datetime!(2027-01-05 1:00 UTC)).await;
    assert_eq!(mails_to(&t, "root@ciacems.net", "Aucune sauvegarde"), 1);
    backup::tick(&t.app.state, datetime!(2027-01-05 1:30 UTC)).await;
    assert_eq!(
        mails_to(&t, "root@ciacems.net", "Aucune sauvegarde"),
        1,
        "une fois par jour"
    );
    backup::tick(&t.app.state, datetime!(2027-01-06 1:00 UTC)).await;
    assert_eq!(mails_to(&t, "root@ciacems.net", "Aucune sauvegarde"), 2);
    t.app.logged("backup_stale", "48 h").await;
}

#[sqlx::test]
async fn retention_appliquee(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    connect(&t).await;
    let first = launch(&t).await;
    assert_eq!(wait_done(&t, &first).await["status"], "reussie");
    let folder: String = sqlx::query_scalar("SELECT folder_id FROM drive_connection")
        .fetch_one(&t.app.state.pool)
        .await
        .unwrap();
    for d in 1..=20 {
        t.fake.put_file(
            &folder,
            &format!("erp-ciacems-2025-01-{d:02}-0200.tar.age"),
            datetime!(2025-01-01 2:00 UTC) + time::Duration::days(d - 1),
        );
    }
    t.fake
        .put_file(&folder, "notes.txt", datetime!(2020-01-01 2:00 UTC));
    let second = launch(&t).await;
    assert_eq!(wait_done(&t, &second).await["on_drive"], true);
    let names: Vec<String> = t.fake.files().into_iter().map(|f| f.name).collect();
    assert!(names.contains(&"notes.txt".to_owned()));
    assert!(
        names.contains(&"erp-ciacems-2025-01-20-0200.tar.age".to_owned()),
        "{names:?}"
    );
    assert!(
        !names.contains(&"erp-ciacems-2025-01-01-0200.tar.age".to_owned()),
        "{names:?}"
    );
    // Same day as the second: the first is no longer kept.
    let p = page(&t).await;
    let b1 = p["backups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["id"] == first)
        .unwrap();
    assert_eq!(b1["on_drive"], false);
}

#[sqlx::test]
async fn reserve_a_l_admin(pool: PgPool) {
    let t = setup(pool, |_| {}).await;
    for (email, role) in [
        ("dg@ciacems.net", Role::Direction),
        ("mireille@ciacems.net", Role::Assistante),
        ("a@ciacems.net", Role::Employe),
    ] {
        t.app.user(email, role).await;
        let s = t.app.sign_in(email, GOOD, IP).await;
        for (m, path) in [
            ("GET", "/api/admin/sauvegardes"),
            ("POST", "/api/admin/sauvegardes/google/debut"),
            ("POST", "/api/admin/sauvegardes/google/retour"),
            ("DELETE", "/api/admin/sauvegardes/google"),
            ("POST", "/api/admin/sauvegardes/lancer"),
        ] {
            let body = (path.ends_with("retour")).then(|| json!({"code": "x", "state": "y"}));
            assert_eq!(
                t.app.call(m, path, body, &s, IP).await.status,
                StatusCode::FORBIDDEN,
                "{email} {m} {path}"
            );
        }
    }
}

/// Every file under `dir`, by relative path, except the backup's own work folders.
fn tree(dir: &std::path::Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    fn walk(
        root: &std::path::Path,
        dir: &std::path::Path,
        out: &mut std::collections::BTreeMap<String, Vec<u8>>,
    ) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            let rel = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
            if rel.starts_with(".sauvegarde") {
                continue;
            }
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut out = Default::default();
    walk(dir, dir, &mut out);
    out
}

async fn counts(pool: &PgPool) -> Vec<i64> {
    let mut out = Vec::new();
    for q in [
        "SELECT count(*) FROM users",
        "SELECT count(*) FROM sales_documents",
        "SELECT count(*) FROM documents",
    ] {
        out.push(sqlx::query_scalar(q).fetch_one(pool).await.unwrap());
    }
    out
}

/// The steps of docs/restauration-sauvegarde.md, run for real: decrypt, extract,
/// pg_restore into a fresh database, documents back in place.
#[sqlx::test]
async fn restauration_complete(pool: PgPool) {
    let t = setup(pool.clone(), |_| {}).await;
    connect(&t).await;
    t.app.user("awa@ciacems.net", Role::Assistante).await;
    // A client and a sale.
    let r = t
        .app
        .call(
            "POST",
            "/api/clients",
            Some(json!({"name": "Ministère du Plan", "kind": "administration"})),
            &t.root,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    let client = r.body["id"].as_str().unwrap();
    let r = t
        .app
        .call(
            "POST",
            "/api/sales",
            Some(json!({"kind": "devis", "client_id": client, "subject": "Audit", "lines": [
                {"description": "Audit du réseau", "quantity": 100, "unit_price": 150000, "discount_pct": 0, "tva_rate": 18}
            ]})),
            &t.root,
            IP,
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.body);
    // A filed document.
    let boundary = "----erp-test-boundary";
    let pdf = b"%PDF-1.4\n1 0 obj << >> endobj\ntrailer << >>\n%%EOF\n";
    let mut body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"title\"\r\n\r\nContrat de maintenance\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"contrat.pdf\"\r\nContent-Type: application/pdf\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(pdf);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let (st, _, out) = t
        .app
        .raw(
            "POST",
            "/api/documents",
            Some(&format!("multipart/form-data; boundary={boundary}")),
            body,
            &t.root,
        )
        .await;
    assert_eq!(st, StatusCode::CREATED, "{}", String::from_utf8_lossy(&out));

    let before = counts(&pool).await;
    assert!(before.iter().all(|n| *n > 0), "{before:?}");
    let docs_before = tree(&t.app.state.config.documents_dir);
    assert!(!docs_before.is_empty());

    let id = launch(&t).await;
    assert_eq!(wait_done(&t, &id).await["status"], "reussie");
    let files = t.fake.files();
    let out = untar(&t.identity, &files[0].bytes);

    // pg_restore into a brand-new database.
    let fresh = format!("erp_restore_{}", Uuid::new_v4().simple());
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {fresh}")))
        .execute(&pool)
        .await
        .unwrap();
    let url = test_url(&pool).await;
    let (server, _) = url.rsplit_once('/').unwrap();
    let fresh_url = format!("{server}/{fresh}");
    let st = std::process::Command::new("pg_restore")
        .args([
            "--no-owner",
            "--no-privileges",
            "--exit-on-error",
            "--dbname",
        ])
        .arg(&fresh_url)
        .arg(out.join("base.dump"))
        .status()
        .unwrap();
    assert!(st.success());
    let restored = PgPool::connect(&fresh_url).await.unwrap();
    assert_eq!(counts(&restored).await, before);
    restored.close().await;
    sqlx::query(sqlx::AssertSqlSafe(format!("DROP DATABASE {fresh}")))
        .execute(&pool)
        .await
        .unwrap();

    // Documents byte for byte.
    assert_eq!(tree(&out.join("documents")), docs_before);
    std::fs::remove_dir_all(&out).unwrap();
}
