//! Clearing the trial data before the real start: `erp-api remise-a-zero`.

mod common;

use std::collections::BTreeSet;

use common::*;
use erp_api::{reset, users::Role};
use sqlx::PgPool;

async fn office(pool: PgPool) -> App {
    let app = App::new(pool, |_| {});
    app.user("cto@ciacems.net", Role::Admin).await;
    app.user("mireille@ciacems.net", Role::Assistante).await;
    app.user("aya@ciacems.net", Role::Employe).await;
    app.sign_in("aya@ciacems.net", GOOD, "10.0.6.1").await;
    let db = &app.state.pool;
    sqlx::query("INSERT INTO clients (id, name) VALUES (gen_random_uuid(), 'Client d''essai')").execute(db).await.unwrap();
    sqlx::query("INSERT INTO expense_counters (year, n) VALUES (2026, 5)").execute(db).await.unwrap();
    sqlx::query(
        "INSERT INTO attendance (id, user_id, day, check_in, ip_in)
         SELECT gen_random_uuid(), id, current_date, now(), '10.0.0.1' FROM users WHERE email = 'aya@ciacems.net'",
    )
    .execute(db)
    .await
    .unwrap();
    app
}

async fn rows(app: &App, table: &str) -> i64 {
    // Table names come from the module's own constants, never from input.
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
        .fetch_one(&app.state.pool)
        .await
        .unwrap()
}

fn put(path: &std::path::Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

/// The URL of the throwaway database `sqlx::test` made for this test.
async fn test_url(app: &App) -> String {
    let name: String = sqlx::query_scalar("SELECT current_database()").fetch_one(&app.state.pool).await.unwrap();
    let base = std::env::var("DATABASE_URL").unwrap();
    let (server, _) = base.rsplit_once('/').unwrap();
    format!("{server}/{name}")
}

#[sqlx::test]
async fn chaque_table_est_classee(pool: PgPool) {
    let tables: BTreeSet<String> = sqlx::query_scalar("SELECT tablename::text FROM pg_tables WHERE schemaname = 'public'")
        .fetch_all(&pool)
        .await
        .unwrap()
        .into_iter()
        .collect();
    let kept: BTreeSet<String> = reset::KEPT.iter().map(|t| t.to_string()).collect();
    let wiped: BTreeSet<String> = reset::WIPED.iter().map(|t| t.to_string()).collect();
    assert!(kept.is_disjoint(&wiped), "{:?}", kept.intersection(&wiped).collect::<Vec<_>>());
    let classified: BTreeSet<String> = kept.union(&wiped).cloned().collect();
    assert_eq!(classified, tables, "à classer dans reset::KEPT ou reset::WIPED");
}

#[sqlx::test]
async fn les_essais_sont_effaces(pool: PgPool) {
    let app = office(pool).await;
    let report = reset::wipe(&app.state, false).await.unwrap();
    assert_eq!(report.accounts_deleted, 0);
    for table in reset::WIPED {
        let expected = if *table == "auth_events" { 1 } else { 0 };
        assert_eq!(rows(&app, table).await, expected, "{table}");
    }
    // The internal counters start again too: the only log line is number 1.
    let first: i64 = sqlx::query_scalar("SELECT id FROM auth_events").fetch_one(&app.state.pool).await.unwrap();
    assert_eq!(first, 1);
    let kind: String = sqlx::query_scalar("SELECT kind || ' / ' || detail FROM auth_events").fetch_one(&app.state.pool).await.unwrap();
    assert_eq!(kind, "remise_a_zero / comptes effacés : non");
    assert_eq!(rows(&app, "users").await, 3);
    assert_eq!(rows(&app, "expense_structures").await, 4);
    assert_eq!(rows(&app, "expense_categories").await, 11);
    // The numbering starts again at 1.
    let admin = app.sign_in("cto@ciacems.net", GOOD, "10.0.6.2").await;
    let r = app.call("GET", "/api/depenses/parametres", None, &admin, "10.0.6.2").await;
    assert_eq!(r.body["next_number"]["n"], 1, "{:?}", r.body);
}

#[sqlx::test]
async fn option_comptes(pool: PgPool) {
    let app = office(pool).await;
    // A vault holds real secrets: its owner is kept, even without being an administrator.
    let dg = app.user("dg@ciacems.net", Role::Direction).await;
    sqlx::query("INSERT INTO vaults (user_id, pass_salt, pass_wrapped, recovery_salt, recovery_wrapped, pin_hash) VALUES ($1, '', '', '', '', '')")
        .bind(dg).execute(&app.state.pool).await.unwrap();
    let report = reset::wipe(&app.state, true).await.unwrap();
    assert_eq!(report.accounts_deleted, 2);
    let roles: Vec<String> = sqlx::query_scalar("SELECT role FROM users ORDER BY role").fetch_all(&app.state.pool).await.unwrap();
    assert_eq!(roles, vec!["admin".to_string(), "direction".to_string()]);
    assert_eq!(rows(&app, "vaults").await, 1);
    let detail: String = sqlx::query_scalar("SELECT detail FROM auth_events").fetch_one(&app.state.pool).await.unwrap();
    assert_eq!(detail, "comptes effacés : oui");
}

#[sqlx::test]
async fn fichiers_effaces_sauf_coffres_et_sauvegardes(pool: PgPool) {
    let app = office(pool).await;
    let dir = app.state.config.documents_dir.clone();
    put(&dir.join("a.pdf"), b"%PDF");
    put(&dir.join("depenses/x.pdf"), b"%PDF");
    put(&dir.join("vault/v1/v"), b"secret");
    put(&dir.join(".sauvegardes/old/base.dump"), b"dump");
    let report = reset::wipe(&app.state, false).await.unwrap();
    assert_eq!(report.files_deleted, 2);
    assert!(!dir.join("a.pdf").exists());
    assert!(!dir.join("depenses").exists());
    assert!(dir.join("vault/v1/v").exists());
    assert!(dir.join(".sauvegardes/old/base.dump").exists());
}

#[sqlx::test]
async fn sauvegarde_ratee_rien_n_est_efface(pool: PgPool) {
    let app = office(pool).await;
    let dir = app.state.config.documents_dir.clone();
    put(&dir.join("a.pdf"), b"%PDF");
    assert!(reset::run(&app.state, "postgres://invalide@127.0.0.1:1/x", false).await.is_err());
    assert_eq!(rows(&app, "clients").await, 1);
    assert!(dir.join("a.pdf").exists());
}

#[sqlx::test]
async fn sauvegarde_complete(pool: PgPool) {
    if std::process::Command::new("pg_dump").arg("--version").output().is_err() {
        eprintln!("pg_dump absent : test sauté");
        return;
    }
    let app = office(pool).await;
    let dir = app.state.config.documents_dir.clone();
    put(&dir.join("a.pdf"), b"%PDF");
    put(&dir.join(".sauvegardes/old/base.dump"), b"dump");
    let url = test_url(&app).await;
    let saved = reset::backup(&app.state, &url).await.unwrap();
    assert!(saved.starts_with(dir.join(".sauvegardes")));
    assert!(std::fs::metadata(saved.join("base.dump")).unwrap().len() > 0);
    let list = std::process::Command::new("tar").arg("tzf").arg(saved.join("documents.tar.gz")).output().unwrap();
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(list.contains("a.pdf"), "{list}");
    assert!(!list.contains(".sauvegardes"), "{list}");
    // Only the API's own account reads the backups.
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: std::path::PathBuf| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(dir.join(".sauvegardes")), 0o700);
    assert_eq!(mode(saved.clone()), 0o700);
    assert_eq!(mode(saved.join("base.dump")), 0o600);
    assert_eq!(mode(saved.join("documents.tar.gz")), 0o600);
}

#[test]
fn mot_de_passe_hors_de_la_ligne_de_commande() {
    assert_eq!(
        reset::split_password("postgres://erp:p%40ss%3Aw@db.local:5432/erp?sslmode=disable"),
        ("postgres://erp@db.local:5432/erp?sslmode=disable".to_string(), Some("p@ss:w".to_string()))
    );
    assert_eq!(reset::split_password("postgres://erp@db/erp"), ("postgres://erp@db/erp".to_string(), None));
}
