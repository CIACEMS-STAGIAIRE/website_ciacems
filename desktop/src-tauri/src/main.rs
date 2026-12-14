//! CIACEMS ERP sur le poste de travail : une fenêtre ouverte sur erp.ciacems.net,
//! plus le scanner et l'imprimante du bureau, que le navigateur ne peut pas joindre seul.
//!
//! Les pages numérisées restent dans ce processus jusqu'à l'envoi : le site n'en
//! reçoit que ce qu'il demande, une image ou le PDF final.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use escl::{Capabilities, Page, Scanner, Settings, Status};
use serde::Serialize;
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, State, Url, WebviewUrl, WebviewWindowBuilder};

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

/// L'impression en cours : son étape (lue par la page pour afficher la progression) et l'annulation.
#[derive(Default)]
struct PrintState {
    cancel: AtomicBool,
    step: Mutex<Option<pdfpage::Step>>,
}

impl PrintState {
    fn start(&self) {
        self.cancel.store(false, Ordering::SeqCst);
        self.set(None);
    }

    fn set(&self, step: Option<pdfpage::Step>) {
        *self.step.lock().unwrap_or_else(|e| e.into_inner()) = step;
    }

    fn step(&self) -> Option<pdfpage::Step> {
        *self.step.lock().unwrap_or_else(|e| e.into_inner())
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

/// Même plafond que l'API pour un document, avec de la marge.
const MAX_PRINT: usize = 50 * 1024 * 1024;

#[tauri::command]
async fn printer_info(address: String) -> Result<ipp::PrinterInfo, String> {
    ipp::Printer::connect(&address)
        .map_err(text)?
        .info()
        .await
        .map_err(text)
}

/// Le document arrive tel quel dans le corps de l'appel ; l'adresse et les options
/// dans les en-têtes `x-address` et `x-options` (JSON, encodé pour l'URL).
#[tauri::command]
async fn print_document(
    app: AppHandle,
    state: State<'_, PrintState>,
    request: Request<'_>,
) -> Result<i32, String> {
    let InvokeBody::Raw(document) = request.body() else {
        return Err("Document absent.".into());
    };
    if document.len() > MAX_PRINT {
        return Err("Document trop lourd pour être imprimé d'ici (50 Mo au plus).".into());
    }
    let header = |name: &str| {
        let raw = request
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        percent_decode(raw).ok_or_else(|| format!("En-tête {name} illisible."))
    };
    let options: ipp::PrintOptions = serde_json::from_str(&header("x-options")?)
        .map_err(|_| "Options d'impression illisibles.".to_string())?;
    let printer = ipp::Printer::connect(&header("x-address")?).map_err(text)?;
    // Le moteur PDF n'est chargé que si l'imprimante ne lit pas le PDF. Sans dossier de
    // l'application, le chemin vide est refusé par `Renderer::load` (pas de recherche ailleurs).
    let engine = || {
        let dir = app
            .path()
            .resource_dir()
            .map(|d| pdfium_dir(&d))
            .unwrap_or_default();
        pdfpage::Renderer::load(&dir).map(Arc::new)
    };
    state.start();
    let on_step = |step| state.set(Some(step));
    let progress = pdfpage::Progress {
        cancel: &state.cancel,
        on_step: &on_step,
    };
    let result = pdfpage::print(&printer, engine, document, &options, &progress).await;
    state.set(None);
    result.map_err(text)
}

/// Étape de l'impression en cours, pour la barre de progression (`null` si aucune).
#[tauri::command]
fn print_progress(state: State<'_, PrintState>) -> Option<pdfpage::Step> {
    state.step()
}

/// Annule l'impression en cours tant que l'envoi à l'imprimante n'a pas commencé.
#[tauri::command]
fn print_cancel(state: State<'_, PrintState>) {
    state.cancel.store(true, Ordering::SeqCst);
}

/// Pdfium est livré dans les ressources de l'application, sous `pdfium/`.
fn pdfium_dir(resource_dir: &Path) -> PathBuf {
    resource_dir.join("pdfium")
}

/// Décodage de `encodeURIComponent`.
fn percent_decode(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn main() {
    tauri::Builder::default()
        .manage(Batch::default())
        .manage(PrintState::default())
        .invoke_handler(tauri::generate_handler![
            scanner_check,
            scan,
            scan_count,
            scan_page,
            scan_remove,
            scan_clear,
            scan_pdf,
            printer_info,
            print_document,
            print_progress,
            print_cancel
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
    fn decode_les_en_tetes() {
        assert_eq!(
            percent_decode("Facture%20n%C2%B0%2012").as_deref(),
            Some("Facture n° 12")
        );
        assert_eq!(
            percent_decode("%7B%22copies%22%3A2%7D").as_deref(),
            Some(r#"{"copies":2}"#)
        );
        assert_eq!(percent_decode("%E"), None);
        assert_eq!(percent_decode("%ZZ"), None);
        assert_eq!(percent_decode("%C3"), None);
    }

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

    #[test]
    fn moteur_dans_les_ressources() {
        let dir = std::path::Path::new("C:/Program Files/CIACEMS ERP");
        assert_eq!(pdfium_dir(dir), dir.join("pdfium"));
    }

    #[test]
    fn etat_d_impression() {
        let state = PrintState::default();
        state.cancel.store(true, Ordering::SeqCst);
        state.set(Some(pdfpage::Step::Envoi));
        state.start();
        assert!(
            !state.cancel.load(Ordering::SeqCst),
            "une nouvelle impression repart non annulée"
        );
        assert_eq!(state.step(), None);
        state.set(Some(pdfpage::Step::Pages { fait: 3, total: 12 }));
        assert_eq!(
            state.step(),
            Some(pdfpage::Step::Pages { fait: 3, total: 12 })
        );
    }
}
