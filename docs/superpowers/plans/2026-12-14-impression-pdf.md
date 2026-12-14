# Impression des PDF (Pdfium + PWG Raster) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Un PDF de l'ERP s'imprime depuis l'application de bureau sur une imprimante qui n'accepte pas le PDF mais accepte `image/pwg-raster` (HP DeskJet 4200 du bureau).

**Architecture:** Nouveau crate `desktop/pdfpage` : Pdfium (lié dynamiquement) rend chaque page sur une feuille A4 300 dpi ; `ipp::raster` encode ces feuilles en PWG Raster ; `pdfpage::print` choisit PDF tel quel ou conversion, puis envoie un seul travail IPP. La commande Tauri `print_document` délègue à `pdfpage::print`.

**Tech Stack:** Rust (workspace `desktop/`), `pdfium-render` 0.9.7 (`default-features = false`, features `pdfium_8179`, `thread_safe`), binaires `bblanchon/pdfium-binaries` tag `chromium/8179`, Tauri 2, Vue 3 (affichage des encres), GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-14-impression-pdf-design.md`

## Global Constraints

- Feuille : A4 300 dpi = **2480 × 3508 px**, fond blanc ; page mise à l'échelle sans déformation, centrée ; page paysage tournée de 90°.
- Types PWG : `sgray_8` (noir et blanc) ou `srgb_8` (couleur), 300 × 300 dpi.
- Exemplaires assemblés : pages répétées dans le flux, `copies` = 1 dans le travail.
- `print-color-mode` : noir et blanc → `monochrome` ; couleur → `color` si annoncé, sinon `auto`.
- PDF accepté par l'imprimante (`application/pdf` annoncé) → envoyé tel quel, sans conversion.
- Limite : **200 pages** par impression.
- Pdfium : tag `chromium/8179` ; SHA-256 `pdfium-linux-x64.tgz` = `b4766a6bf2856efbcc6c3cc7d6ae9022bdc6bb36ddc1acdd92d1f1873f773f4b`, `pdfium-win-x64.tgz` = `836a77c9053f624839c66010cddea7b675628a36b8831d2330178bb169d241b6`.
- Messages exacts :
  - « Le moteur PDF de l'application est introuvable : réinstallez l'application. »
  - « Ce PDF ne peut pas être lu pour l'impression. »
  - « Ce PDF compte {n} pages : 200 au plus par impression. Imprimez-le en plusieurs fois. »
  - Encre de niveau négatif : « niveau non communiqué ».
- Aucun binaire Pdfium, ni document personnel, n'est commité. Branche `feature/impression-pdf`, pas de fusion sans accord.
- `cargo fmt`, `cargo clippy --all-targets -D warnings` propres ; `npm test` du site au vert.

## Review Focus

- PDF protégé par mot de passe ou corrompu → message « Ce PDF ne peut pas être lu… », pas de plantage (Task 3, `pdf_illisible`).
- Pages de tailles mêlées (Letter, A3, paysage) → tient dans la feuille, centrée, sans déformation (Task 3, `paysage_tourne_et_centre`, `page_plus_grande_reduite`).
- Page PDF sans fond (transparente) → marges et fond blancs, pas noirs (Task 3, `marges_blanches`).
- Imprimante qui annonce `application/pdf` → aucun rendu, PDF envoyé tel quel (Task 4, `pdf_accepte_envoye_tel_quel`).
- 2 exemplaires d'un PDF de 2 pages → flux p1,p2,p1,p2 et `copies` = 1 (Task 4, `exemplaires_assembles`).

---

### Task 1: IPP — mot de couleur et besoin de conversion

**Files:**
- Modify: `desktop/ipp/src/client.rs`

**Interfaces:**
- Produces:
  - `PrinterInfo` gagne `pub color_modes: Vec<String>` (valeurs de `print-color-mode-supported`).
  - `impl PrinterInfo { pub fn color_keyword(&self, color: bool) -> &'static str; pub fn accepts(&self, mime: &str) -> bool; pub fn needs_raster(&self) -> bool }` — `needs_raster` = n'accepte pas `application/pdf` mais accepte `image/pwg-raster`.
  - `Printer::print` utilise `color_keyword` pour `print-color-mode`.

- [ ] **Step 1: Tests** dans le module de tests de `client.rs` :
  - `mot_de_couleur` : modes `["auto","auto-monochrome","monochrome"]` → `color_keyword(true) == "auto"`, `color_keyword(false) == "monochrome"` ; modes `["auto","monochrome","color"]` → `"color"`.
  - `conversion_si_pas_de_pdf` : formats HP (`application/vnd.hp-PCL, image/jpeg, application/PCLm, image/urf, image/pwg-raster, application/octet-stream`) → `needs_raster() == true` ; avec `application/pdf` en plus → `false` ; sans pwg ni pdf → `false`.
  - Adapter le test existant d'impression couleur au mock (qui annonce `color`) : il doit toujours recevoir `color` ; ajouter un mock annonçant les modes HP et vérifier que le travail couleur porte `auto`.
- [ ] **Step 2:** `cargo test -p ipp` → FAIL (méthodes absentes).
- [ ] **Step 3:** Implémenter ; `info()` remplit `color_modes`.
- [ ] **Step 4:** `cargo test -p ipp` → PASS.
- [ ] **Step 5:** Commit « IPP : mot de couleur annoncé par l'imprimante, besoin de conversion ».

### Task 2: Encodeur PWG Raster

**Files:**
- Create: `desktop/ipp/src/raster.rs` ; Modify: `desktop/ipp/src/lib.rs` (`pub mod raster;`)

**Interfaces:**
- Produces:
  - `pub struct Sheet { pub width: u32, pub height: u32, pub gray: bool, pub pixels: Vec<u8> }` (1 octet/pixel en gris, 3 en RGB, lignes contiguës sans bourrage).
  - `pub const SYNC: &[u8; 4] = b"RaS2";`
  - `pub fn encode_page(sheet: &Sheet, total_pages: u32) -> Vec<u8>` (en-tête 1796 octets + lignes).

En-tête (big-endian, offsets PWG 5102.4) — valeurs imposées : `MediaClass`@0 = "PwgRaster" ; `PrintContentOptimize`@192 vide ; `HWResolution`@276 = 300,300 ; `NumCopies`@340 = 1 ; `PageSize`@352 = 595,842 (points) ; `Width`@372, `Height`@376 ; `BitsPerColor`@384 = 8 ; `BitsPerPixel`@388 = 8 ou 24 ; `BytesPerLine`@392 = width×(1|3) ; `ColorOrder`@396 = 0 ; `ColorSpace`@400 = 18 (sgray) ou 19 (srgb) ; `NumColors`@420 = 1|3 ; `TotalPageCount`@452 ; `CrossFeedTransform`@456 = 1 ; `FeedTransform`@460 = 1 ; `ImageBoxRight`@472 = width ; `ImageBoxBottom`@476 = height ; `PageSizeName`@1732 = "iso_a4_210x297mm" ; tout le reste à zéro.

Lignes : un octet « répétitions de ligne − 1 » (0..=255, lignes identiques consécutives), puis des paquets : `0..=127` = (n+1) fois le pixel qui suit ; `129..=255` = (257−n) pixels littéraux qui suivent.

- [ ] **Step 1: Tests** dans `raster.rs` (`#[cfg(test)]`), avec un décodeur de référence écrit dans le test :
  - `en_tete_gris` : feuille 5×3 grise, `total_pages` 4 → longueur 1796 + lignes ; lire u32 aux offsets ci-dessus et comparer ; `MediaClass` commence par `PwgRaster\0`.
  - `en_tete_couleur` : 5×3 RGB → BitsPerPixel 24, BytesPerLine 15, ColorSpace 19, NumColors 3.
  - `aller_retour_exact` : feuille 2480×7 RGB contenant lignes blanches répétées, une ligne de dégradé (littéraux), une ligne avec longues plages → décodage == pixels d'origine.
  - `plages_longues_decoupees` : ligne grise de 2480 pixels identiques → chaque paquet ≤ 128 pixels et décodage exact.
  - `lignes_repetees_bornees` : 300 lignes identiques → deux groupes (256 + 44), décodage exact.
- [ ] **Step 2:** `cargo test -p ipp raster` → FAIL.
- [ ] **Step 3:** Implémenter `encode_page`.
- [ ] **Step 4:** `cargo test -p ipp` → PASS ; `cargo clippy -p ipp --all-targets -- -D warnings`.
- [ ] **Step 5:** Commit « IPP : encodeur PWG Raster ».

### Task 3: Rendu Pdfium sur feuille A4

**Files:**
- Create: `desktop/pdfpage/Cargo.toml`, `desktop/pdfpage/src/lib.rs`, `desktop/pdfpage/src/render.rs`
- Modify: `desktop/Cargo.toml` (membre `pdfpage`), `desktop/.gitignore` (`/pdfium/`), `.github/workflows/bureau.yml` (job `tests`)

**Interfaces:**
- Consumes: `ipp::raster::Sheet` (Task 2) ; `escl::{Page, to_pdf}` et les JPEG de `desktop/escl/tests/fixtures/` pour fabriquer les PDF de test.
- Produces:
  - `pub const SHEET_W: u32 = 2480; pub const SHEET_H: u32 = 3508; pub const MAX_PAGES: u16 = 200;`
  - `pub struct Placement { pub rotate: bool, pub x: u32, pub y: u32, pub w: u32, pub h: u32 }`
  - `pub fn fit(width_pt: f32, height_pt: f32) -> Placement` (pur : rotation si paysage, échelle = min des deux rapports, centrage).
  - `pub struct Renderer` ; `Renderer::load(dir: &Path) -> escl::Result<Renderer>` (bibliothèque `Pdfium::pdfium_platform_library_name_at_path(dir)` ; échec → `Error::Unsupported("Le moteur PDF de l'application est introuvable : réinstallez l'application.")`).
  - `Renderer::sheets(&self, pdf: &[u8], gray: bool, each: &mut dyn FnMut(Sheet) -> escl::Result<()>) -> escl::Result<u16>` : rend page par page (Pdfium en `Gray` ou `BGR`, converti en RGB, collé sur la feuille blanche à la `Placement`), rapporte le nombre de pages. PDF illisible → `Unsupported("Ce PDF ne peut pas être lu pour l'impression.")` ; plus de 200 pages → `Unsupported` avec le message de la limite, avant tout rendu.

Les tests trouvent Pdfium via la variable `PDFIUM_DIR` (dossier contenant `libpdfium.so`). En local : `desktop/pdfium/lib` (ignoré par git, extrait de l'archive vérifiée). En CI, job `tests` : télécharger `pdfium-linux-x64.tgz` du tag `chromium/8179`, vérifier la SHA-256 (`sha256sum -c`), extraire dans `desktop/pdfium`, exporter `PDFIUM_DIR=$GITHUB_WORKSPACE/desktop/pdfium/lib`, et ajouter `-p pdfpage` aux lignes `cargo test` et `cargo clippy`.

- [ ] **Step 1: Tests** :
  - `fit` : A4 portrait (595,842) → `rotate=false`, w≈2480, x=0 ; paysage (842,595) → `rotate=true`, remplit la largeur ; Letter (612,792) → limité par la largeur, centré verticalement (y>0) ; A3 (842,1191) → réduit, centré.
  - `marges_blanches` (rendu) : PDF d'une page faite de `rgb-40x60.jpg` à 10 dpi (non A4) → feuille 2480×3508 RGB ; pixel (0,0) et coins hors placement = 255,255,255 ; pixel central ≠ blanc.
  - `paysage_tourne_et_centre` : PDF de `gray-30x20.jpg` (paysage) → feuille portrait 2480×3508, contenu dans la `Placement` calculée par `fit`.
  - `page_plus_grande_reduite` : PDF de `rgb-40x60.jpg` à 5 dpi (page plus grande que A4) → tient dans la feuille.
  - `gris_un_octet_par_pixel` : `gray=true` → `pixels.len() == 2480*3508`.
  - `pdf_illisible` : octets `b"%PDF-1.4 pas un pdf"` → message exact.
  - `trop_de_pages` : PDF de 201 pages (to_pdf avec 201 pages minuscules) → message de limite, `each` jamais appelé.
  - `moteur_introuvable` : `Renderer::load(Path::new("/nulle/part"))` → message exact.
- [ ] **Step 2:** `PDFIUM_DIR=… cargo test -p pdfpage` → FAIL.
- [ ] **Step 3:** Implémenter `fit`, `Renderer`.
- [ ] **Step 4:** `cargo test -p pdfpage` → PASS ; clippy.
- [ ] **Step 5:** Commit « Rendu des pages PDF sur feuille A4 (Pdfium) » (avec la modification du workflow).

### Task 4: Choisir et envoyer (PDF tel quel ou PWG Raster)

**Files:**
- Modify: `desktop/ipp/src/client.rs` (méthode d'envoi brut), `desktop/pdfpage/src/lib.rs` ; Create: `desktop/pdfpage/src/send.rs`

**Interfaces:**
- Consumes: Task 1 (`PrinterInfo::{needs_raster, color_keyword}`), Task 2 (`encode_page`, `SYNC`), Task 3 (`Renderer::sheets`).
- Produces:
  - `ipp::Printer::print_raster(&self, stream: &[u8], options: &PrintOptions) -> Result<i32>` : `Print-Job` `document-format = image/pwg-raster`, `copies` absent (=1), `print-color-mode` via `color_keyword`, refuse si `!accepting`.
  - `pub async fn print(printer: &ipp::Printer, renderer: impl FnOnce() -> escl::Result<std::sync::Arc<Renderer>>, document: Vec<u8>, options: &ipp::PrintOptions) -> escl::Result<i32>` : si PDF et `info.needs_raster()` → rendu dans `tokio::task::spawn_blocking`, pages encodées une fois puis répétées `copies` fois (flux = `SYNC` + pages), `total_pages = pages × copies` ; sinon `printer.print(&document, options)` inchangé. Le moteur n'est chargé (closure) que si la conversion est nécessaire.

- [ ] **Step 1: Tests** dans `send.rs` avec un mock IPP axum local (Get-Printer-Attributes répond les attributs HP de la spec, Print-Job enregistre opération, attributs et corps ; s'écrit avec `ipp::wire`) :
  - `pdf_converti_en_pwg` : PDF 1 page, mock HP → un Print-Job, `document-format` = `image/pwg-raster`, corps commence par `RaS2`, une page 2480×3508, `print-color-mode` = `auto` en couleur.
  - `exemplaires_assembles` : PDF 2 pages (contenus différents), 2 exemplaires, noir et blanc → 4 pages dans l'ordre p1,p2,p1,p2 (comparer les blocs encodés), `TotalPageCount` = 4, pas d'attribut `copies` > 1, `print-color-mode` = `monochrome`, ColorSpace 18.
  - `pdf_accepte_envoye_tel_quel` : mock qui annonce aussi `application/pdf` → corps reçu == PDF d'origine, closure du moteur jamais appelée.
  - `jpeg_inchange` : JPEG → `image/jpeg`, closure jamais appelée.
- [ ] **Step 2:** `cargo test -p pdfpage send` → FAIL.
- [ ] **Step 3:** Implémenter `print_raster` et `pdfpage::print`.
- [ ] **Step 4:** `cargo test -p ipp -p pdfpage` → PASS ; clippy.
- [ ] **Step 5:** Commit « Impression : conversion des PDF en PWG Raster quand l'imprimante ne lit pas le PDF ».

### Task 5: Application de bureau et installateur

**Files:**
- Modify: `desktop/src-tauri/Cargo.toml` (dépendance `pdfpage`), `desktop/src-tauri/src/main.rs`, `.github/workflows/bureau.yml` (job `windows`), `desktop/README.md`
- Create: `desktop/src-tauri/tauri.windows.conf.json`

**Interfaces:**
- Consumes: `pdfpage::print`, `pdfpage::Renderer::load` (Task 3/4).
- Produces: `print_document` délègue à `pdfpage::print` ; moteur chargé une fois, gardé dans un état géré `OnceLock<Arc<Renderer>>` (`Mutex` autour de la création), dossier = `app.path().resource_dir()?.join("pdfium")`.

`tauri.windows.conf.json` : `{"bundle": {"resources": {"../pdfium/bin/pdfium.dll": "pdfium/pdfium.dll"}}}` (ressource seulement sous Windows : les builds Linux de développement n'en ont pas besoin). Job `windows` : avant les tests, télécharger `pdfium-win-x64.tgz` (`chromium/8179`), vérifier la SHA-256 (PowerShell `Get-FileHash`, échec si différente), extraire dans `desktop/pdfium`. README : section « Impression des PDF » (pourquoi, Pdfium BSD, version figée, licences dans `desktop/pdfium/licenses` livrées avec l'installateur : ajouter `"../pdfium/LICENSE": "pdfium/LICENSE"` aux ressources).

- [ ] **Step 1: Test** `moteur_dans_les_ressources` dans `main.rs` : la fonction pure `pdfium_dir(resource_dir: &Path) -> PathBuf` rend `<resources>/pdfium`.
- [ ] **Step 2:** `cargo test -p ciacems-erp` → FAIL.
- [ ] **Step 3:** Implémenter le câblage.
- [ ] **Step 4:** `cargo test -p ciacems-erp` → PASS ; `cargo clippy --all-targets -- -D warnings` (workspace) ; pousser la branche, la CI (tests + windows) doit être verte et l'artefact contenir `pdfium/pdfium.dll` (vérifier dans le log `tauri build` / la liste des fichiers de l'installateur).
- [ ] **Step 5:** Commit « Application de bureau : impression des PDF via Pdfium, livré dans l'installateur ».

### Task 6: Site — encres non communiquées

**Files:**
- Modify: `frontend-vue/erp/src/printer.ts`, `frontend-vue/erp/src/components/PrintDialog.vue`, `frontend-vue/erp/src/views/modules/PrinterPage.vue`, `frontend-vue/tests/printer.test.mjs`

**Interfaces:**
- Produces: `export const inkLevel = (level: number) => level >= 0 ? \`${level} %\` : 'niveau non communiqué'` dans `printer.ts`, utilisé aux deux endroits (texte et `title` de la barre).

- [ ] **Step 1: Test** `ink levels the printer does not report` : `inkLevel(-2) === 'niveau non communiqué'`, `inkLevel(-1)` idem, `inkLevel(0) === '0 %'`, `inkLevel(73) === '73 %'`.
- [ ] **Step 2:** `npm test` (dans `frontend-vue`) → FAIL.
- [ ] **Step 3:** Implémenter et remplacer les `'?'` / `'Niveau inconnu'`.
- [ ] **Step 4:** `npm test` → PASS ; `npm run build:erp` OK.
- [ ] **Step 5:** Commit « Imprimer : niveau d'encre non communiqué ».
