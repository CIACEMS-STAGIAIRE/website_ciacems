use std::{net::SocketAddr, time::Duration};

use anyhow::{Context, Result, bail};
use erp_api::{
    admin, auth::handlers::issue_password_token, build_router, cleanup, config::Config, mail::Mailer, reset, state::AppState,
    users::{Role, looks_like_email, normalize_email},
};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

const USAGE: &str = "Usage:
  erp-api                                   start the API
  erp-api create-admin --email E --name N   create an administrator and print the invitation link
  erp-api remise-a-zero [--comptes]         clear the trial data (backup first; --comptes also
                                            deletes the accounts that are neither administrators nor vault owners)";

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "erp_api=info,tower_http=info".into()))
        .init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config = Config::from_env()?;
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database_url)
        .await
        .context("cannot connect to PostgreSQL")?;
    sqlx::migrate!().run(&pool).await.context("migrations failed")?;
    let mailer = Mailer::from_config(&config)?;
    let state = AppState::new(pool, config, mailer)?;

    match args.first().map(String::as_str) {
        None | Some("serve") => serve(state).await,
        Some("create-admin") => create_admin(state, &args[1..]).await,
        Some("remise-a-zero") => remise_a_zero(state, &args[1..]).await,
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    }
}

async fn serve(state: AppState) -> Result<()> {
    erp_api::backup::recover(&state.pool).await.context("backups: recovery failed")?;
    let nightly = state.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(60));
        loop {
            tick.tick().await;
            erp_api::backup::tick(&nightly, time::OffsetDateTime::now_utc()).await;
        }
    });
    let pool = state.pool.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(3600));
        loop {
            tick.tick().await;
            if let Err(e) = cleanup(&pool).await {
                tracing::warn!(error = %e, "cleanup failed");
            }
        }
    });
    let addr = state.config.bind_addr;
    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "erp-api listening");
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

async fn create_admin(state: AppState, args: &[String]) -> Result<()> {
    let mut email = None;
    let mut name = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--email" => email = it.next().cloned(),
            "--name" => name = it.next().cloned(),
            _ => bail!("{USAGE}"),
        }
    }
    let (Some(email), Some(name)) = (email, name) else { bail!("{USAGE}") };
    let email = normalize_email(&email);
    if !looks_like_email(&email) {
        bail!("invalid email");
    }
    let id = admin::create_account(&state, &email, name.trim(), Role::Admin, None)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    let link = issue_password_token(&state, id, "invite").await.map_err(|e| anyhow::anyhow!("{e}"))?;
    println!("Administrator {email} created.");
    println!("Open this link within {} hours to choose the password:", state.config.invite_ttl.as_secs() / 3600);
    println!("{link}");
    Ok(())
}

const PHRASE: &str = "EFFACER LES ESSAIS";

async fn remise_a_zero(state: AppState, args: &[String]) -> Result<()> {
    let accounts = match args {
        [] => false,
        [a] if a == "--comptes" => true,
        _ => bail!("{USAGE}"),
    };
    println!("Remise à zéro : effacement des essais avant le démarrage.");
    println!();
    println!("Effacé : clients, ventes, dépenses, documents et leurs fichiers, parapheur, courriers,");
    println!("projets, tâches, agenda, congés, pointages, rapports, sessions et journal de connexion ;");
    println!("les numérotations repartent à 1.");
    if accounts {
        println!("Effacé aussi : les comptes qui ne sont ni administrateurs ni titulaires d’un coffre-fort.");
    }
    println!("Gardé : les comptes{}, les paramètres, les coffres-forts.", if accounts { " administrateurs" } else { "" });
    println!(
        "Une sauvegarde est faite d'abord dans {}.",
        state.config.documents_dir.join(".sauvegardes").display()
    );
    println!();
    // Invitations not yet used are cancelled with the rest: say who will need a new one.
    let pending: Vec<(String, String)> = sqlx::query_as(
        "SELECT full_name, email FROM users WHERE is_active AND password_hash IS NULL ORDER BY full_name",
    )
    .fetch_all(&state.pool)
    .await?;
    if !pending.is_empty() {
        println!("Invitations en attente annulées (à renvoyer depuis la page Comptes) :");
        for (name, email) in &pending {
            println!("  - {name} <{email}>");
        }
    }
    println!();
    println!("Tapez {PHRASE} pour confirmer :");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).context("lecture de la confirmation")?;
    if line.trim() != PHRASE {
        println!("Rien n'a été effacé.");
        std::process::exit(1);
    }
    let url = state.config.database_url.clone();
    let (saved, report) = reset::run(&state, &url, accounts).await?;
    println!("Sauvegarde : {}", saved.display());
    println!(
        "Terminé : {} fichier(s) et {} compte(s) effacés.",
        report.files_deleted, report.accounts_deleted
    );
    if !report.files_failed.is_empty() {
        println!("Non effacés (à supprimer à la main) :");
        for f in &report.files_failed {
            println!("  - {f}");
        }
    }
    println!();
    println!("La sauvegarde contient toute la base et une copie des documents.");
    println!("Téléchargez-la hors du serveur, puis supprimez-la :");
    println!("  rm -r {}", saved.display());
    Ok(())
}
