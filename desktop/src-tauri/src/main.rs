//! CIACEMS ERP sur le poste de travail : une fenêtre ouverte sur erp.ciacems.net,
//! plus le scanner du bureau, que le navigateur ne peut pas joindre seul.
//!
//! Les pages numérisées restent dans ce processus jusqu'à l'envoi : le site n'en
//! reçoit que ce qu'il demande, une image ou le PDF final.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;

use escl::{Capabilities, Page, Scanner, Settings, Status};
use serde::Serialize;
use tauri::ipc::Response;
use tauri::webview::NewWindowResponse;
use tauri::{State, Url, WebviewUrl, WebviewWindowBuilder};

const ERP: &str = "https://erp.ciacems.net/";

/// Seul le site de l'ERP s'ouvre dans l'application.
fn is_erp(url: &Url) -> bool {
    url.scheme() == "https" && url.host_str() == Some("erp.ciacems.net") && url.port().is_none()
}

#[derive(Default)]
struct Batch(Mutex<Vec<Page>>);

impl Batch {
    fn pages(&self) -> std::sync::MutexGuard<'_, Vec<Page>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[derive(Serialize)]
struct Check {
    capabilities: Capabilities,
    status: Status,
}

fn text(e: escl::Error) -> String {
    e.to_string()
}

const NO_PAGE: &str = "Cette page n'existe plus : numérisez à nouveau.";

#[tauri::command]
async fn scanner_check(address: String) -> Result<Check, String> {
    let scanner = Scanner::connect(&address).map_err(text)?;
    let capabilities = scanner.capabilities().await.map_err(text)?;
    let status = scanner.status().await.map_err(text)?;
    Ok(Check {
        capabilities,
        status,
    })
}

/// Numérise et ajoute les pages au lot en cours ; rapporte le nombre de pages du lot.
#[tauri::command]
async fn scan(
    address: String,
    settings: Settings,
    batch: State<'_, Batch>,
) -> Result<usize, String> {
    let scanner = Scanner::connect(&address).map_err(text)?;
    settings
        .check(&scanner.capabilities().await.map_err(text)?)
        .map_err(text)?;
    let pages = scanner.scan(&settings).await.map_err(text)?;
    let mut all = batch.pages();
    all.extend(pages);
    Ok(all.len())
}

#[tauri::command]
fn scan_count(batch: State<'_, Batch>) -> usize {
    batch.pages().len()
}

/// Le JPEG d'une page, pour l'aperçu.
#[tauri::command]
fn scan_page(index: usize, batch: State<'_, Batch>) -> Result<Response, String> {
    let pages = batch.pages();
    let page = pages.get(index).ok_or(NO_PAGE)?;
    Ok(Response::new(page.jpeg.clone()))
}

#[tauri::command]
fn scan_remove(index: usize, batch: State<'_, Batch>) -> Result<usize, String> {
    let mut pages = batch.pages();
    if index >= pages.len() {
        return Err(NO_PAGE.into());
    }
    pages.remove(index);
    Ok(pages.len())
}

#[tauri::command]
fn scan_clear(batch: State<'_, Batch>) -> usize {
    batch.pages().clear();
    0
}

/// Le lot assemblé en un PDF ; le lot reste en place jusqu'à `scan_clear`.
#[tauri::command]
fn scan_pdf(batch: State<'_, Batch>) -> Result<Response, String> {
    let pages = batch.pages();
    Ok(Response::new(escl::to_pdf(&pages).map_err(text)?))
}

fn main() {
    tauri::Builder::default()
        .manage(Batch::default())
        .invoke_handler(tauri::generate_handler![
            scanner_check,
            scan,
            scan_count,
            scan_page,
            scan_remove,
            scan_clear,
            scan_pdf
        ])
        .setup(|app| {
            WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(ERP.parse().expect("URL de l'ERP")),
            )
            .title("CIACEMS ERP")
            .inner_size(1280.0, 820.0)
            .min_inner_size(900.0, 600.0)
            .on_navigation(is_erp)
            // Les PDF de l'ERP s'ouvrent dans une fenêtre à part, sans accès au scanner.
            .on_new_window(|url, _| {
                if is_erp(&url) {
                    NewWindowResponse::Allow
                } else {
                    NewWindowResponse::Deny
                }
            })
            .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("CIACEMS ERP n'a pas pu démarrer");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seul_le_site_de_l_erp() {
        for ok in [
            "https://erp.ciacems.net/",
            "https://erp.ciacems.net/documents?vue=courrier",
        ] {
            assert!(is_erp(&ok.parse().unwrap()), "{ok}");
        }
        for ko in [
            "http://erp.ciacems.net/",
            "https://erp.ciacems.net.evil.com/",
            "https://evil.com/?erp.ciacems.net",
            "https://ciacems.net/",
            "https://erp.ciacems.net:8443/",
            "file:///C:/Windows",
        ] {
            assert!(!is_erp(&ko.parse().unwrap()), "{ko}");
        }
    }
}
