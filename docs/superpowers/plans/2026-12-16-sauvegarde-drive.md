# Sauvegarde de l'ERP vers Google Drive — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** chaque nuit, une archive chiffrée (base `db_erp` + volume des documents) part sur le Drive du cabinet, avec rétention, alertes, page admin et restauration prouvée.

**Architecture:** un module `erp-api/src/backup/` : `drive.rs` (client HTTP Google Drive : jeton, dossier, envoi reprenable, liste, suppression), `archive.rs` (tar en flux → chiffrement age → morceaux), `retention.rs` (fonction pure), `mod.rs` (exécution d'une sauvegarde, planification, alertes), `routes.rs` (page admin, connexion Google). Les tests parlent à un faux Drive (petit serveur axum local) via des adresses Google configurables. Côté Vue : page « Sauvegardes » et page de retour Google.

**Tech Stack:** Axum + sqlx (PostgreSQL), reqwest, crate `age` 0.13, `tar` et `pg_dump` système (déjà dans l'image), Vue 3 + TypeScript.

**Spec:** `docs/superpowers/specs/2026-12-16-sauvegarde-drive-design.md`

## Global Constraints

- `AppError::BadRequest` → 422, `Conflict` → 409, `Forbidden` → 403, `NotFound` → 404 ; corps `{"error": "<message>"}`. Toutes les routes `/api/admin/sauvegardes*` : `me.require(Role::Admin)`.
- Requêtes SQL littérales (`concat!` permis). Pas de `cargo fmt` global ; `rustfmt --edition 2024 --config skip_children=true` seulement sur les fichiers neufs.
- Nouvelles tables classées dans `reset::KEPT` (`backups`, `drive_connection`) ou `reset::WIPED` (`drive_oauth_states`).
- Aucun secret (jeton de rafraîchissement, jeton d'accès, secret client, clé privée age) dans une réponse HTTP, le journal, un log ou un e-mail. Le jeton de rafraîchissement est stocké scellé : `vault_crypto::seal(&token_key, token, b"drive-refresh-token")` avec `token_key = SHA-256("ciacems-drive-token-v1" ‖ config.vault_key)`.
- Variables d'environnement : `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, `BACKUP_AGE_RECIPIENT`. Il en manque une, ou `VAULT_KEY` → sauvegarde désactivée, serveur démarre quand même.
- Portée OAuth : `https://www.googleapis.com/auth/drive.file` seule ; `access_type=offline`, `prompt=consent`. `redirect_uri = {APP_ORIGIN}/sauvegardes/google`.
- Nom du dossier Drive : `Sauvegardes ERP`. Nom des fichiers : `erp-ciacems-AAAA-MM-JJ-HHMM.tar.age` (UTC = heure d'Abidjan).
- Heure de la sauvegarde de nuit : à partir de 02:00 ; alerte si dernière réussite > 48 h, au plus une par jour.
- Alertes e-mail : à tous les comptes `admin` actifs.
- Libellés et messages en français.

## Review Focus

1. **Envoi coupé au milieu** (un morceau échoue) : le morceau est réessayé après interrogation de l'état ; si ça échoue encore, aucun fichier partiel n'est compté, la ligne passe « échouée », le dossier temporaire est effacé. Tests `morceau_en_echec_reessaye` (Task 1) et `echec_d_envoi_note_et_alerte` (Task 3).
2. **Accès Google retiré** (le cabinet révoque l'accès, `invalid_grant`) : échec avec « Accès au Drive refusé : reconnectez Google Drive. », e-mail aux admins. Test `acces_revoque` (Task 3).
3. **Redémarrage pendant une sauvegarde** : la ligne « en cours » devient « échouée — interrompue (redémarrage du serveur) » et ne bloque plus les suivantes. Test `sauvegarde_interrompue_liberee` (Task 3).
4. **La rétention ne supprime jamais** la sauvegarde la plus récente ni un fichier du dossier qui n'a pas le nom `erp-ciacems-…tar.age`. Tests `garde_la_plus_recente` et `ignore_les_autres_fichiers` (Task 2).
5. **Configuration incomplète** : la page indique les variables manquantes, « Sauvegarder maintenant » et « Connecter » répondent 422, la tâche de nuit ne fait rien. Test `configuration_incomplete` (Task 3).

---

### Task 1: Client Google Drive et faux Drive de test

**Files:**
- Create: `erp-api/src/backup/mod.rs` (déclare les sous-modules), `erp-api/src/backup/drive.rs`, `erp-api/tests/common/fake_drive.rs`, `erp-api/tests/drive.rs`
- Modify: `erp-api/src/lib.rs` (`pub mod backup;`), `erp-api/src/config.rs`, `erp-api/tests/common/mod.rs` (`pub mod fake_drive;`)

**Interfaces:**
- Produces (config, `Config`) : `google_client_id: Option<String>`, `google_client_secret: Option<String>`, `backup_age_recipient: Option<String>` (lus de l'env, vides → None) ; `google_auth_url: String` (déf. `https://accounts.google.com/o/oauth2/v2/auth`), `google_token_url: String` (déf. `https://oauth2.googleapis.com/token`), `google_api_base: String` (déf. `https://www.googleapis.com`), `backup_chunk_bytes: usize` (déf. 8 Mio ; tests 256 Kio), `backup_retry_ms: u64` (déf. 1000 ; tests 1). `Config::for_tests` : les trois `Option` à `None`.
- Produces (`backup::drive`) :
  - `pub struct Drive` ; `Drive::new(config: &Config) -> Option<Drive>` (None si id/secret absents).
  - `exchange_code(&self, code: &str, redirect_uri: &str) -> anyhow::Result<String>` — jeton de rafraîchissement.
  - `access_token(&self, refresh: &str) -> Result<String, DriveError>` ; `DriveError::Revoked` quand Google répond `invalid_grant`, `DriveError::Other(anyhow::Error)` sinon.
  - `account_email(&self, access: &str) -> anyhow::Result<String>` — `GET {api}/drive/v3/about?fields=user(emailAddress)`.
  - `ensure_folder(&self, access: &str, known: Option<&str>) -> anyhow::Result<String>` — réutilise `known` s'il existe encore (non supprimé), sinon cherche puis crée `Sauvegardes ERP`.
  - `upload(&self, access: &str, folder: &str, name: &str, chunks: tokio::sync::mpsc::Receiver<Vec<u8>>, retry_ms: u64) -> anyhow::Result<DriveFile>` — envoi reprenable : `POST {api}/upload/drive/v3/files?uploadType=resumable`, puis `PUT` par morceau avec `Content-Range: bytes a-b/*` (dernier : `/total`) ; 308 = continuer. Un morceau en échec (réseau ou 5xx) : interroger `Content-Range: bytes */*`, reprendre après le dernier octet reçu, 3 essais, attente `retry_ms × 2^n`. Vérifie que la taille renvoyée = octets envoyés.
  - `list(&self, access: &str, folder: &str) -> anyhow::Result<Vec<DriveFile>>` ; `delete(&self, access: &str, id: &str) -> anyhow::Result<()>`.
  - `pub struct DriveFile { pub id: String, pub name: String, pub size: u64, pub created: OffsetDateTime }`.
- Produces (tests) : `fake_drive::FakeDrive::start() -> FakeDrive` (axum sur 127.0.0.1:0) avec `base_url()`, `configure(&self, c: &mut Config)` (fixe `google_api_base`, `google_token_url`, client id/secret de test), `files() -> Vec<(String name, Vec<u8> bytes)>`, `fail_chunk_once(n: usize)`, `revoke()`, `put_file(name, created)` (fichier préexistant dans le dossier), `email` = `itciacems@gmail.com`. Il exige des morceaux multiples de 256 Kio (sauf le dernier) et un `Authorization: Bearer` valide.

- [ ] **Step 1: tests** `tests/drive.rs` : `jeton_et_compte` (échange de code → refresh, access, email = `itciacems@gmail.com`) ; `dossier_cree_une_fois` (deux `ensure_folder` → un seul dossier) ; `envoi_en_plusieurs_morceaux` (1,3 Mio aléatoires, morceaux 256 Kio → fichier identique octet par octet) ; `morceau_en_echec_reessaye` (`fail_chunk_once(2)` → fichier identique) ; `acces_revoque_reconnu` (`revoke()` → `DriveError::Revoked`) ; `liste_et_suppression`.
- [ ] **Step 2:** `cargo test --test drive` → FAIL (module absent).
- [ ] **Step 3:** implémenter config, `drive.rs`, `fake_drive.rs`.
- [ ] **Step 4:** `cargo test --test drive` → 6 passed ; `cargo clippy --all-targets -- -D warnings` propre.
- [ ] **Step 5: commit** « Sauvegarde : client Google Drive ».

### Task 2: Archive chiffrée en flux et rétention

**Files:**
- Create: `erp-api/src/backup/archive.rs`, `erp-api/src/backup/retention.rs`, `erp-api/tests/archive.rs`
- Modify: `erp-api/Cargo.toml` (`age = "0.13"`), `erp-api/src/backup/mod.rs`, `erp-api/src/reset.rs` (exposer `pub async fn dump_database(database_url: &str, file: &Path) -> anyhow::Result<()>` extrait de `backup`, que `backup` réutilise)

**Interfaces:**
- Consumes: `reset::split_password`.
- Produces :
  - `archive::encrypted(work: &Path, documents_dir: &Path, recipient: &str, chunk: usize) -> anyhow::Result<(mpsc::Receiver<Vec<u8>>, tokio::task::JoinHandle<anyhow::Result<()>>)>` — lance `tar cf - -C <work> LISEZMOI.txt base.dump -C <parent de documents_dir> <nom de documents_dir> --exclude=<nom>/.sauvegardes --exclude=<nom>/.sauvegarde-en-cours`, chiffre la sortie avec age vers `recipient` dans un thread bloquant, et pousse des morceaux d'exactement `chunk` octets (le dernier plus court) ; la tâche renvoie l'erreur de tar ou d'age. Clé publique invalide → erreur « Clé publique de sauvegarde invalide (BACKUP_AGE_RECIPIENT). ».
  - `archive::readme(now: OffsetDateTime, dump_bytes: u64) -> String` — date, version (`env!("CARGO_PKG_VERSION")`), taille de la base, et les 6 étapes de restauration en une ligne chacune.
  - `retention::to_delete(files: &[DriveFile], now: OffsetDateTime) -> Vec<String>` (ids). Ne considère que les noms `erp-ciacems-*.tar.age`. Garde : la dernière sauvegarde de chacun des 7 jours les plus récents ; la dernière de chacune des 4 semaines ISO les plus récentes ; la dernière de chacun des 6 mois les plus récents ; toujours la plus récente. Supprime le reste.

- [ ] **Step 1: tests** `tests/archive.rs` : `archive_dechiffrable` (identité age générée dans le test ; documents de test `a/b.pdf` = "pdf" et `.sauvegardes/x` ; déchiffrer + lister le tar : contient `LISEZMOI.txt`, `base.dump`, `documents/a/b.pdf` = "pdf", pas `.sauvegardes`) ; `morceaux_de_taille_fixe` (tous les morceaux sauf le dernier = `chunk`) ; `cle_publique_invalide`. Tests unitaires `retention` dans `retention.rs` : `garde_sept_jours` (30 sauvegardes quotidiennes → 7 jours + semaines + mois gardés, total attendu calculé à la main dans le test), `une_par_jour` (3 le même jour → la dernière gardée), `garde_la_plus_recente`, `ignore_les_autres_fichiers`.
- [ ] **Step 2:** `cargo test --test archive && cargo test --lib retention` → FAIL.
- [ ] **Step 3:** implémenter.
- [ ] **Step 4:** les deux commandes → pass ; `cargo test --test remise_a_zero` → pass (extraction de `dump_database` sans régression).
- [ ] **Step 5: commit** « Sauvegarde : archive chiffrée et rétention ».

### Task 3: Exécution, connexion Google, planification, alertes, routes

**Files:**
- Create: `erp-api/migrations/0014_sauvegardes.sql`, `erp-api/src/backup/routes.rs`, `erp-api/tests/sauvegardes.rs`
- Modify: `erp-api/src/backup/mod.rs`, `erp-api/src/lib.rs` (routes), `erp-api/src/main.rs` (tâche de fond + nettoyage au démarrage), `erp-api/src/reset.rs` (classement), `erp-api/src/journal.rs` (groupe `sauvegardes`), `erp-api/src/mail.rs` (gabarits)

**Interfaces:**
- Consumes: Task 1 (`Drive`, `DriveError`, `DriveFile`), Task 2 (`archive::encrypted`, `archive::readme`, `retention::to_delete`, `reset::dump_database`).
- Tables : `drive_connection (id smallint PRIMARY KEY CHECK (id = 1), account_email text NOT NULL, refresh_sealed bytea NOT NULL, folder_id text, connected_by uuid REFERENCES users ON DELETE SET NULL, connected_at timestamptz NOT NULL DEFAULT now())` ; `drive_oauth_states (state text PRIMARY KEY, session_id uuid NOT NULL, created_at timestamptz NOT NULL DEFAULT now())` ; `backups (id uuid PRIMARY KEY, trigger text NOT NULL CHECK (trigger IN ('nuit','manuel')), status text NOT NULL CHECK (status IN ('en_cours','reussie','echouee')), started_at timestamptz NOT NULL DEFAULT now(), finished_at timestamptz, size_bytes bigint, file_name text, drive_file_id text, error text, deleted_at timestamptz, started_by uuid REFERENCES users ON DELETE SET NULL)` + `CREATE UNIQUE INDEX backups_one_running ON backups ((true)) WHERE status = 'en_cours'`.
- Produces (`backup`) :
  - `pub fn missing(config: &Config) -> Vec<&'static str>` — noms des variables absentes parmi `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, `BACKUP_AGE_RECIPIENT`, `VAULT_KEY`.
  - `pub async fn start(state: &AppState, trigger: &str, by: Option<Uuid>) -> AppResult<Uuid>` — vérifie config + connexion (422 « Sauvegarde non configurée : … » / « Connectez d'abord Google Drive. »), insère la ligne `en_cours` (violation de l'index → 409 « Une sauvegarde est déjà en cours. »), lance `run` en tâche de fond, renvoie l'id.
  - `async fn run(state, id)` : dossier `documents_dir/.sauvegarde-en-cours/<id>` (0700) → `dump_database` → `readme` → `encrypted` → `drive.upload` (avec `ensure_folder`, `folder_id` mémorisé) ; en cas d'échec de l'envoi, une seconde tentative complète ; ensuite rétention (`list` + `delete`, `deleted_at` posé sur les lignes dont `drive_file_id` est supprimé) ; ligne mise à jour ; dossier de travail effacé dans tous les cas. Journal (sans `CurrentUser` : écrire via `users::audit` avec `user_id = started_by`, client vide) : `backup_succeeded` « erp-ciacems-…tar.age — 412 Mo » ou `backup_failed` « motif » ; e-mail `templates::backup_failed(to, name, reason)` à chaque admin actif. Erreur `Revoked` → motif « Accès au Drive refusé : reconnectez Google Drive. ». Le motif ne contient jamais de jeton ni d'URL avec paramètres.
  - `pub async fn recover(pool)` — au démarrage : `en_cours` → `echouee`, erreur « Interrompue (redémarrage du serveur). ».
  - `pub async fn tick(state: &AppState, now: OffsetDateTime)` — si config complète, Drive connecté, `now ≥ 02:00` du jour et aucune ligne `trigger='nuit'` commencée ce jour → `start(state, "nuit", None)`. Puis, si Drive connecté depuis > 48 h, dernière réussite absente ou > 48 h, et aucune ligne journal `backup_stale` aujourd'hui → e-mail `templates::backup_stale` aux admins + journal `backup_stale`.
  - `main.rs` : `backup::recover` avant `serve`, puis boucle `interval(60 s)` → `backup::tick(&state, OffsetDateTime::now_utc())`.
- Routes (admin) :
  - `GET /api/admin/sauvegardes` → `{ "missing": [..], "drive": {"email","connected_at"} | null, "running": bool, "last_success": {"finished_at","size_bytes"} | null, "drive_used_bytes": n, "backups": [30 dernières : id, trigger, status, started_at, finished_at, size_bytes, file_name, error, on_drive] }`.
  - `POST /api/admin/sauvegardes/google/debut` → `{ "url" }` ; `state` aléatoire 32 octets hex lié à `me.session_id`, valable 10 min.
  - `POST /api/admin/sauvegardes/google/retour` `{code, state}` → `{ "email" }` ; `state` inconnu, expiré, déjà utilisé ou d'une autre session → 422 « Lien de connexion expiré, recommencez. » ; remplace toute connexion existante ; journal `drive_connected` « itciacems@gmail.com ».
  - `DELETE /api/admin/sauvegardes/google` → 204 ; journal `drive_disconnected`.
  - `POST /api/admin/sauvegardes/lancer` → 202 `{ "id" }`.
- `journal.rs` : groupe `sauvegardes` dans `GROUPS` (avant `autres`) ; `group_of` : `backup_*` et `drive_*` → `sauvegardes`.

- [ ] **Step 1: tests** `tests/sauvegardes.rs` (faux Drive, identité age du test, URL de la base de test comme dans `remise_a_zero.rs::test_url`, helper `wait_done(app, id)` qui attend la fin) : `connexion_google` (début → URL contient `drive.file`, `access_type=offline`, `redirect_uri` encodé ; retour → email ; GET montre le Drive ; secret jamais dans le corps) ; `etat_refuse` (state inconnu, rejoué, d'une autre session → 422) ; `sauvegarde_manuelle_complete` (lancer → 202 → `reussie`, un fichier sur le faux Drive, déchiffrable, contient `base.dump` et un document déposé ; journal `backup_succeeded`) ; `une_seule_a_la_fois` (deux lancers → 409) ; `echec_d_envoi_note_et_alerte` (faux Drive en panne → `echouee`, e-mail à chaque admin actif, rien sur le Drive, dossier `.sauvegarde-en-cours` vide) ; `acces_revoque` ; `sauvegarde_interrompue_liberee` ; `configuration_incomplete` (sans `BACKUP_AGE_RECIPIENT` : `missing` le nomme, lancer et début → 422, `tick` ne crée rien) ; `nuit_une_fois_par_jour` (`tick` à 01:59 → rien ; à 02:00 → une ; à 03:00 → toujours une) ; `alerte_48h_une_fois_par_jour` ; `retention_appliquee` (8 fichiers préexistants sur 8 jours → après sauvegarde, les plus anciens au-delà de la règle supprimés, `on_drive` faux pour eux) ; `reserve_a_l_admin` (DG, assistante, employé → 403 sur les 5 routes). Plus `chaque_table_est_classee` (existant) reste vert.
- [ ] **Step 2:** `cargo test --no-fail-fast --test sauvegardes` → FAIL.
- [ ] **Step 3:** implémenter.
- [ ] **Step 4:** `cargo test --no-fail-fast` (toute la suite) → pass ; clippy propre.
- [ ] **Step 5: commit** « Sauvegarde : exécution, connexion Google, planification ».

### Task 4: Page « Sauvegardes »

**Files:**
- Create: `frontend-vue/erp/src/backups.ts`, `frontend-vue/erp/src/views/app/BackupsPage.vue`, `frontend-vue/erp/src/views/app/GoogleReturn.vue`, `frontend-vue/tests/backups.test.mjs`
- Modify: `frontend-vue/erp/src/router.ts` (`sauvegardes` et `sauvegardes/google`, rôle admin, titres « Sauvegardes »), `frontend-vue/erp/src/nav.ts` (« Sauvegardes » après « Journal »), `frontend-vue/erp/src/journal.ts` (libellés + groupe)

**Interfaces:**
- Consumes: routes de Task 3.
- Produces : `fmtSize(bytes: number): string` (`412 Mo`, `1,2 Go`, `850 Ko`, base 1024, virgule décimale) ; `statusLabel(s)` (`en_cours` → « En cours », `reussie` → « Réussie », `echouee` → « Échouée ») ; `triggerLabel(t)` (« Nuit », « Manuel ») ; `isStale(lastSuccessIso: string | null, now: Date): boolean` (> 48 h ou null).
- Libellés journal : `backup_succeeded` « Sauvegarde réussie », `backup_failed` « Sauvegarde échouée », `backup_stale` « Alerte : aucune sauvegarde depuis 48 h », `drive_connected` « Google Drive connecté », `drive_disconnected` « Google Drive déconnecté » ; groupe `sauvegardes` « Sauvegardes ».

- [ ] **Step 1: tests** `backups.test.mjs` : les quatre fonctions avec les valeurs ci-dessus ; `isStale` à 47 h → false, 49 h → true, null → true ; les cinq nouveaux kinds ont un libellé ; `groupLabels.sauvegardes` = « Sauvegardes ».
- [ ] **Step 2:** `npm test` → FAIL.
- [ ] **Step 3:** page selon la maquette de la spec : bandeau Drive (connecté : e-mail + « Déconnecter » avec confirmation ; sinon « Connecter Google Drive », qui appelle `debut` puis `window.location.assign(url)`) ; si `missing` non vide, avis listant les variables manquantes et boutons désactivés ; « Dernière sauvegarde réussie : … — 412 Mo » en rouge si `isStale` ; « Sauvegarder maintenant » (rafraîchit toutes les 5 s tant que `running`) ; « Espace occupé sur le Drive : … », avis jaune au-delà de 8 Go ; rappel VAULT_KEY / PASSWORD_PEPPER ; tableau date, déclencheur, état, taille, « Sur le Drive » oui/non, erreur. `GoogleReturn.vue` : lit `code`, `state`, `error` de l'URL, poste `retour`, puis `router.replace('/sauvegardes')` avec message « Google Drive connecté : … » ou l'erreur ; `error=access_denied` → « Connexion annulée. ».
- [ ] **Step 4:** `cd frontend-vue && npm test && npm run build:erp` → pass, ✓ built.
- [ ] **Step 5:** Chromium avec l'API locale pointée sur le faux Drive (petit binaire de test ou variables `google_*` vers un faux serveur lancé à part) : connecter, sauvegarder maintenant, voir la ligne « Réussie » ; captures en scratchpad, non commitées.
- [ ] **Step 6: commit** « Sauvegarde : page admin ».

### Task 5: Restauration prouvée et mode d'emploi

**Files:**
- Create: `docs/sauvegarde-google-drive.md` (mise en service pour le CTO), `docs/restauration-sauvegarde.md`
- Modify: `erp-api/tests/sauvegardes.rs` (test `restauration_complete`)

- [ ] **Step 1: test** `restauration_complete` : données de test (un compte, une vente, un document déposé) → sauvegarde vers le faux Drive → déchiffrer avec l'identité age → extraire → `pg_restore --no-owner --dbname <nouvelle base créée par le test>` → mêmes nombres de lignes dans `users`, `sales_documents`, `documents` ; fichier du document identique octet par octet.
- [ ] **Step 2:** `cargo test --test sauvegardes restauration_complete` → doit passer dès le premier essai si Tasks 1–3 sont justes (si ça échoue, c'est un défaut des tasks précédentes : le corriger là).
- [ ] **Step 3:** `docs/sauvegarde-google-drive.md` : créer le projet et l'écran de consentement Google (type Externe, publié **en production**), activer l'API Drive, créer l'ID client « Application Web » avec l'URI de redirection `https://erp.ciacems.net/sauvegardes/google` ; `age-keygen -o cle-sauvegarde.txt` sur un poste du cabinet, clé publique dans `BACKUP_AGE_RECIPIENT`, clé privée rangée hors serveur et hors Drive ; variables Dokploy ; connecter le Drive depuis la page ; vérifier la première sauvegarde. `docs/restauration-sauvegarde.md` : les étapes exactes utilisées par le test (commandes `age -d`, `tar x`, `pg_restore`, copie des documents, `VAULT_KEY`/`PASSWORD_PEPPER` d'origine, reconnecter le Drive), plus la vérification mensuelle conseillée.
- [ ] **Step 4:** `cargo test --no-fail-fast` → pass.
- [ ] **Step 5: commit** « Sauvegarde : restauration prouvée et mode d'emploi ».
