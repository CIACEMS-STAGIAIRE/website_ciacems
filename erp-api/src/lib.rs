//! API of the CIACEMS internal ERP (erp.ciacems.net).

pub mod admin;
pub mod reset;
pub mod auth;
pub mod config;
pub mod error;
pub mod geo;
pub mod backup;
pub mod journal;
pub mod mail;
pub mod modules;
pub mod pdfdoc;
pub mod pdfsign;
pub mod security;
pub mod state;
pub mod users;

use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    middleware,
    routing::{get, post, put},
};
use serde_json::json;
use tower_http::trace::TraceLayer;

use crate::{
    auth::handlers as h,
    modules::{agenda, attendance, clients, dashboard, depenses, documents, leaves, letters, notifications, projects, reports, sales, shortcuts, signatures, staff, vault},
    state::AppState,
};

pub fn build_router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(|| async { Json(json!({ "status": "ok" })) }))
        .route("/auth/login", post(h::login))
        .route("/auth/code", post(h::verify_code))
        .route("/auth/code/resend", post(h::resend_code))
        .route("/auth/logout", post(h::logout))
        .route("/auth/me", get(h::me))
        .route("/auth/sessions", get(auth::my_sessions::list))
        .route("/auth/sessions/close-others", post(auth::my_sessions::close_others))
        .route("/auth/sessions/{id}", axum::routing::delete(auth::my_sessions::close))
        .route("/admin/journal", get(journal::list))
        .route("/admin/journal/people", get(journal::people))
        .route("/admin/sauvegardes", get(backup::routes::page))
        .route("/admin/sauvegardes/lancer", post(backup::routes::launch))
        .route("/admin/sauvegardes/google", axum::routing::delete(backup::routes::google_disconnect))
        .route("/admin/sauvegardes/google/debut", post(backup::routes::google_start))
        .route("/admin/sauvegardes/google/retour", post(backup::routes::google_return))
        .route("/auth/password/forgot", post(h::forgot_password))
        .route("/auth/password/token", post(h::token_info))
        .route("/auth/password/set", post(h::set_password))
        .route("/auth/password/change", post(h::change_password))
        .route("/admin/users", get(admin::list_users).post(admin::create_user))
        .route("/admin/users/{id}", axum::routing::delete(admin::delete_user))
        .route("/admin/users/{id}/traces", get(admin::user_traces))
        .route("/admin/users/{id}/invite", post(admin::resend_invite))
        .route("/admin/users/{id}/disable", post(admin::disable_user))
        .route("/admin/users/{id}/enable", post(admin::enable_user))
        .route("/admin/users/{id}/unlock", post(admin::unlock_user))
        .route("/dashboard", get(dashboard::direction))
        .route("/clients", get(clients::list).post(clients::create))
        .route("/clients/{id}", get(clients::get).put(clients::update))
        .route("/projects", get(projects::list).post(projects::create))
        .route("/projects/{id}", get(projects::get).put(projects::update).delete(projects::delete))
        .route("/projects/{id}/tasks", post(projects::create_task))
        .route("/tasks/mine", get(projects::my_tasks))
        .route("/tasks/{id}", put(projects::update_task).delete(projects::delete_task))
        .route("/tasks/{id}/status", post(projects::set_task_status))
        .route("/staff", get(staff::list))
        .route("/staff/{id}", put(staff::update))
        .route("/people", get(staff::people))
        .route("/attendance", get(attendance::day))
        .route("/attendance/me", get(attendance::mine))
        .route("/attendance/check-in", post(attendance::check_in))
        .route("/attendance/check-out", post(attendance::check_out))
        .route("/attendance/my-ip", get(attendance::my_ip))
        .route("/reports", get(reports::team))
        .route("/reports/mine", get(reports::mine).put(reports::save_mine))
        .route("/reports/{id}", get(reports::get))
        .route("/reports/{id}/review", post(reports::review))
        .route(
            "/documents",
            get(documents::list)
                .post(documents::upload)
                // Room for the file and the form fields around it.
                .layer(DefaultBodyLimit::max(state.config.document_max_bytes + 64 * 1024)),
        )
        .route("/documents/destinataires", get(documents::recipients))
        .route("/documents/{id}", get(documents::get).put(documents::update).delete(documents::delete))
        .route("/documents/{id}/file", get(documents::file))
        .route("/sales", get(sales::documents::list).post(sales::documents::create))
        .route("/sales/summary", get(sales::documents::summary))
        .route("/sales/settings", get(sales::settings::get).put(sales::settings::update))
        .route("/sales/{id}", get(sales::documents::get).put(sales::documents::update).delete(sales::documents::delete))
        .route("/sales/{id}/issue", post(sales::documents::issue))
        .route("/sales/{id}/status", post(sales::documents::set_status))
        .route("/sales/{id}/invoice", post(sales::documents::to_invoice))
        .route("/sales/{id}/credit-note", post(sales::documents::credit_note))
        .route("/sales/{id}/payments", post(sales::documents::add_payment))
        .route("/sales/{id}/payments/{payment_id}", axum::routing::delete(sales::documents::delete_payment))
        .route("/sales/{id}/fne", put(sales::documents::set_fne))
        .route("/sales/{id}/pdf", get(sales::pdf::download))
        .route("/depenses", get(depenses::orders::list).post(depenses::orders::create))
        .route("/depenses/{id}", get(depenses::orders::get).put(depenses::orders::update).delete(depenses::orders::delete))
        .route(
            "/depenses/{id}/pieces",
            post(depenses::attachments::upload).layer(DefaultBodyLimit::max(state.config.document_max_bytes + 64 * 1024)),
        )
        .route("/depenses/{id}/pieces/{pid}", get(depenses::attachments::open).delete(depenses::attachments::remove))
        .route("/depenses/{id}/pdf", get(depenses::orders::pdf))
        .route("/depenses/{id}/envoyer", post(depenses::orders::send))
        .route("/depenses/{id}/renvoyer", post(depenses::orders::resend))
        .route("/depenses/{id}/annuler", post(depenses::orders::cancel))
        .route("/depenses/parametres", get(depenses::settings::get))
        .route("/depenses/numero", put(depenses::settings::set_next_number))
        .route("/depenses/structures", post(depenses::settings::add_structure))
        .route("/depenses/structures/{id}", put(depenses::settings::edit_structure))
        .route("/depenses/categories", post(depenses::settings::add_category))
        .route("/depenses/categories/{id}", put(depenses::settings::edit_category))
        .route("/letters", get(letters::list).post(letters::create))
        .route("/letters/{id}", get(letters::get).put(letters::update).delete(letters::delete))
        .route("/letters/{id}/validate", post(letters::validate))
        .route("/letters/{id}/pdf", get(letters::download))
        .route("/letters/{id}/parapheur", post(letters::to_parapheur))
        .route("/notifications", get(notifications::list))
        .route("/agenda", get(agenda::list).post(agenda::create))
        .route("/agenda/feed", get(agenda::feed_status).post(agenda::new_feed))
        .route("/agenda/feed/{file}", get(agenda::feed))
        .route("/agenda/{id}", put(agenda::update).delete(agenda::delete))
        .route("/shortcuts", get(shortcuts::list).post(shortcuts::create))
        .route("/shortcuts/order", post(shortcuts::reorder))
        .route("/shortcuts/{id}", put(shortcuts::update).delete(shortcuts::delete))
        .route("/shortcuts/{id}/icon", get(shortcuts::icon).post(shortcuts::refresh_icon))
        .route("/vault", get(vault::status))
        .route("/vault/setup", post(vault::setup))
        .route("/vault/unlock", post(vault::unlock))
        .route("/vault/unlock-pin", post(vault::unlock_pin))
        .route("/vault/lock", post(vault::lock))
        .route("/vault/items", get(vault::list_items).post(vault::create_item))
        .route("/vault/items/{id}", put(vault::update_item).delete(vault::delete_item))
        .route("/vault/items/{id}/secret", post(vault::reveal))
        .route("/vault/pin", post(vault::change_pin))
        .route("/vault/passphrase", post(vault::change_passphrase))
        .route("/vault/recover", post(vault::recover))
        .route("/vault/reset", post(vault::reset))
        .route("/vault/events", get(vault::events))
        .route(
            "/vault/items/{id}/files",
            post(vault::upload_attachment).layer(DefaultBodyLimit::max(state.config.document_max_bytes + 64 * 1024)),
        )
        .route("/vault/files/{id}", get(vault::download_attachment).delete(vault::delete_attachment))
        .route(
            "/signatures",
            get(signatures::list)
                .post(signatures::create)
                .layer(DefaultBodyLimit::max(state.config.document_max_bytes + 64 * 1024)),
        )
        .route("/signatures/signers", get(signatures::signers))
        .route("/signatures/sign", post(signatures::sign))
        .route("/signatures/{id}", get(signatures::get))
        .route(
            "/signatures/{id}/version",
            post(signatures::new_version).layer(DefaultBodyLimit::max(state.config.document_max_bytes + 64 * 1024)),
        )
        .route("/signatures/{id}/refuse", post(signatures::refuse))
        .route("/signatures/{id}/cancel", post(signatures::cancel))
        .route("/signatures/{id}/file", get(signatures::file))
        .route("/signatures/{id}/signed", get(signatures::signed_file))
        .route("/leaves", get(leaves::requests::list).post(leaves::requests::create))
        .route("/leaves/balance", get(leaves::balances::mine))
        .route("/leaves/calendar", get(leaves::requests::calendar))
        .route("/leaves/balances", get(leaves::balances::all))
        .route("/leaves/adjustments", get(leaves::balances::adjustments).post(leaves::balances::adjust))
        .route("/holidays", get(leaves::holidays::list).post(leaves::holidays::create))
        .route("/holidays/{day}", axum::routing::delete(leaves::holidays::delete))
        .route("/leaves/{id}", get(leaves::requests::get))
        .route("/leaves/{id}/accept", post(leaves::requests::accept))
        .route("/leaves/{id}/refuse", post(leaves::requests::refuse))
        .route("/leaves/{id}/cancel", post(leaves::requests::cancel))
        .route(
            "/leaves/{id}/attachment",
            get(leaves::requests::attachment)
                .post(leaves::requests::upload_attachment)
                .layer(DefaultBodyLimit::max(state.config.document_max_bytes + 64 * 1024)),
        );

    Router::new()
        .nest("/api", api)
        .layer(middleware::from_fn_with_state(state.clone(), security::origin_guard))
        .layer(middleware::from_fn_with_state(state.clone(), security::rate_limit::ip_limit_middleware))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// Removes expired rows. Run periodically by the server.
pub async fn cleanup(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM rate_events WHERE created_at < now() - interval '2 days'").execute(pool).await?;
    sqlx::query("DELETE FROM login_challenges WHERE expires_at < now() - interval '1 day'").execute(pool).await?;
    sqlx::query("DELETE FROM password_tokens WHERE expires_at < now() - interval '7 days'").execute(pool).await?;
    sqlx::query("DELETE FROM sessions WHERE expires_at < now() - interval '7 days'").execute(pool).await?;
    sqlx::query("DELETE FROM auth_events WHERE created_at < now() - interval '400 days'").execute(pool).await?;
    Ok(())
}
