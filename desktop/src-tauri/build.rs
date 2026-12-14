// Chaque commande reçoit sa permission `allow-…`, que seule la capacité
// `erp-scanner` accorde, et seulement au site de l'ERP.
const COMMANDS: &[&str] = &[
    "scanner_check",
    "scan",
    "scan_count",
    "scan_page",
    "scan_remove",
    "scan_clear",
    "scan_pdf",
    "printer_info",
    "print_document",
    "print_progress",
    "print_cancel",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("tauri-build");
}
