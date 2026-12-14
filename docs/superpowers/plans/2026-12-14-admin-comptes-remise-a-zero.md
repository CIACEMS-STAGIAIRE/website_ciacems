# Administration des comptes et remise à zéro — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** l'administrateur modifie un compte (e-mail compris, sauf mot de passe), le supprime quand il n'a laissé aucune trace à conserver, et efface les essais avant le démarrage par une commande serveur.

**Architecture:** e-mail ajouté au `PUT /api/staff/{id}` existant ; suppression par `GET /api/admin/users/{id}/traces` et `DELETE /api/admin/users/{id}` dans `src/admin.rs` ; remise à zéro dans un nouveau `src/reset.rs` appelé par la sous-commande `erp-api remise-a-zero` (même modèle que `create-admin` dans `src/main.rs`). Page `AdminUsers.vue` : fenêtres « Modifier » et « Supprimer ».

**Tech Stack:** Axum + sqlx (PostgreSQL 16), Vue 3 + TypeScript, `pg_dump` et `tar` dans l'image Alpine.

**Spec:** `docs/superpowers/specs/2026-12-14-admin-comptes-remise-a-zero-design.md`

## Global Constraints

- Réponses d'erreur : `AppError::BadRequest` → 422, `Conflict` → 409, `Forbidden` → 403 ; corps `{"error": "<message>"}`.
- Requêtes SQL littérales uniquement (sqlx refuse les chaînes dynamiques).
- Pas de `cargo fmt` global : `rustfmt --edition 2024 --config skip_children=true <fichiers modifiés>` seulement.
- Aucun secret affiché ni journalisé (mot de passe saisi, `DATABASE_URL`).
- Textes de l'interface en français ; commits terminés par les lignes Co-Authored-By / Claude-Session.
- Sauvegardes dans `<DOCUMENTS_DIR>/.sauvegardes/AAAAMMJJ-HHMMSS/` (seul `/data/documents` est un volume persistant — Ruling du plan : la conception disait `<documents_dir>/../sauvegardes`, qui serait perdu au redéploiement).
- Phrase de confirmation exacte : `EFFACER LES ESSAIS`.

## Review Focus

1. **Une table ajoutée par une future migration** n'est ni gardée ni effacée par la remise à zéro : le test `chaque_table_est_classee` (Task 3) échoue tant qu'elle n'est pas classée.
2. **La sauvegarde échoue** (pg_dump absent, disque plein) : rien n'est effacé. Test `sauvegarde_ratee_rien_n_est_efface` (Task 3).
3. **Les fichiers des coffres-forts et les sauvegardes** survivent à l'effacement des fichiers. Test `fichiers_effaces_sauf_coffres_et_sauvegardes` (Task 3).
4. **Mauvais mot de passe répété** à la suppression : limité comme la signature (5 essais / 15 min), et le compte n'est pas supprimé. Test `suppression_mauvais_mot_de_passe` (Task 2).
5. **E-mail déjà pris ou mal formé** lors d'une modification : 409 / 422, rien ne change. Test `email_modifiable` (Task 1).

---

### Task 1: E-mail modifiable

**Files:**
- Modify: `erp-api/src/modules/staff.rs` (`StaffInput`, `update`)
- Test: `erp-api/tests/comptes.rs` (nouveau, `mod common;`)

**Interfaces:**
- Produces: `PUT /api/staff/{id}` accepte `email` (facultatif, `#[serde(default)]`) ; absent = inchangé.

- [ ] **Step 1: tests** `email_modifiable` :
  - admin change l'e-mail de l'employé en `Nouveau@CIACEMS.net` → 204 ; `GET /api/staff` montre `nouveau@ciacems.net` (normalisé) ; l'ancienne session de l'employé reçoit 401 ; une ligne `auth_events` `kind='email_changed'` existe avec `detail` contenant l'ancienne et la nouvelle adresse.
  - e-mail d'un autre compte → 409 « Un compte existe déjà avec cette adresse email. » ; `pas-un-email` → 422 « Adresse email invalide. » ; dans les deux cas l'e-mail est inchangé.
  - compte sans mot de passe (créé par `POST /api/admin/users`) : après changement d'e-mail, les anciens `password_tokens` ont `used_at` non nul et un nouveau jeton `invite` non utilisé existe.
  - même e-mail renvoyé → 204, sessions conservées.
- [ ] **Step 2:** `cargo test --test comptes` → FAIL (e-mail ignoré).
- [ ] **Step 3:** dans `update` : ajouter l'extracteur `client: Client` ; si `email` présent et différent (après `normalize_email`) : `looks_like_email`, UPDATE (violation d'unicité → Conflict), `UPDATE password_tokens SET used_at = now() WHERE user_id = $1 AND used_at IS NULL`, `session::revoke_all`, `audit(..., "email_changed", ..., Some("ancien → nouveau par <admin>"))` ; si le compte n'a pas de mot de passe, `issue_password_token(.., "invite")` et `templates::invitation` vers la nouvelle adresse. Le tout avant l'UPDATE des autres champs pour qu'un 409 ne modifie rien.
- [ ] **Step 4:** `cargo test --test comptes` → PASS ; `cargo test` complet → PASS.
- [ ] **Step 5:** commit « Comptes : e-mail modifiable par l'administrateur ».

### Task 2: Suppression définitive d'un compte

**Files:**
- Modify: `erp-api/src/admin.rs`, `erp-api/src/lib.rs`
- Test: `erp-api/tests/comptes.rs`

**Interfaces:**
- Produces:
  - `GET /api/admin/users/{id}/traces` → `{"traces": [{"label": "3 demandes au parapheur", "count": 3}], "deletable": bool}` (admin).
  - `DELETE /api/admin/users/{id}` corps `{"full_name": String, "password": String}` → 204.
  - `pub(crate) async fn traces(pool: &PgPool, id: Uuid) -> AppResult<Vec<(String, i64)>>`.

Traces bloquantes (une ligne par type, label au singulier/pluriel) :
| Requête | Label |
|---|---|
| `signature_requests` où `requested_by = id OR signer_id = id` | demande(s) au parapheur |
| `expense_orders` où `created_by = id OR advanced_by = id` | ordre(s) de dépense |
| `documents` où `uploaded_by = id` | document(s) |
| `letters` où `created_by = id OR subject_user_id = id` | courrier(s) |
| `sales_documents` où `created_by = id OR issued_by = id` | pièce(s) de vente |

- [ ] **Step 1: tests**
  - `suppression_compte_sans_trace` : employé avec un pointage, une demande de congé et un coffre ; `traces` → `deletable: true` ; DELETE avec bon nom et bon mot de passe admin → 204 ; l'utilisateur, ses pointages, congés, sessions et coffre n'existent plus ; le dossier `documents_dir/vault/<id>` n'existe plus ; une ligne `auth_events` `kind='user_deleted'` avec `email` = e-mail supprimé et `user_id` NULL.
  - `suppression_bloquee_par_les_traces` : assistante ayant un ordre de dépense en brouillon → `traces` contient `{"label": "1 ordre de dépense", "count": 1}` et `deletable: false` ; DELETE → 409 « Ce compte a laissé des traces à conserver : 1 ordre de dépense. Désactivez-le plutôt. » ; le compte existe toujours.
  - `suppression_mauvais_mot_de_passe` : mauvais mot de passe → 422 « Le mot de passe de votre compte est incorrect. » (compte intact) ; nom différent → 422 « Retapez exactement le nom de la personne. » ; le 6ᵉ essai dans les 15 min → 429.
  - `suppression_de_soi_refusee` : DELETE de son propre id → 422 « Vous ne pouvez pas supprimer votre propre compte. » ; non-admin (direction) → 403.
  - un compte ayant créé d'autres comptes (`users.created_by`) se supprime : `created_by` des autres passe à NULL.
- [ ] **Step 2:** `cargo test --test comptes` → FAIL (routes absentes, 405).
- [ ] **Step 3:** implémenter dans `admin.rs` : ordre des vérifications = admin → pas soi-même → compte existe → nom (comparaison après `trim`, sensible à la casse) → limiteur `"delete_account_password"` 5 / 15 min puis `state.passwords.verify` (échec : audit `delete_password_failed`) → traces vides sinon 409 avec les labels joints par « , ». Puis transaction : `UPDATE users SET created_by = NULL WHERE created_by = $1`, `DELETE FROM users WHERE id = $1` ; après commit, `remove_dir_all(documents_dir/vault/<id>)` (absent = OK) et audit `user_deleted` (`user_id` None, email de la personne, detail `par <admin>`). Le dernier administrateur actif ne peut pas être supprimé : garanti par « pas soi-même » (l'appelant est admin actif) — pas de code en plus.
- [ ] **Step 4:** `cargo test --test comptes` → PASS ; `cargo test` complet → PASS ; `cargo clippy -q --all-targets -- -D warnings` propre.
- [ ] **Step 5:** commit « Comptes : suppression définitive sans trace à conserver ».

### Task 3: Remise à zéro (commande serveur)

**Files:**
- Create: `erp-api/src/reset.rs` (`pub mod reset;` dans `lib.rs`)
- Modify: `erp-api/src/main.rs` (sous-commande `remise-a-zero`, ligne dans `USAGE`), `erp-api/Dockerfile` (`postgresql17-client` dans `apk add` de l'étape finale)
- Test: `erp-api/tests/remise_a_zero.rs`

**Interfaces:**
- Produces:
  - `pub const KEPT: &[&str]` = `_sqlx_migrations, users, billing_settings, expense_structures, expense_categories, public_holidays, shortcuts, vaults, vault_items, vault_attachments`.
  - `pub const WIPED: &[&str]` = toutes les autres tables : `activity_reports, agenda_events, agenda_feeds, attendance, auth_events, clients, documents, expense_attachments, expense_counters, expense_lines, expense_orders, leave_adjustments, leave_events, leave_requests, letter_counters, letters, login_challenges, password_tokens, projects, rate_events, reference_counters, sales_counters, sales_documents, sales_events, sales_lines, sales_payments, sessions, signature_events, signature_requests, tasks`.
  - `pub async fn backup(state: &AppState, database_url: &str) -> anyhow::Result<PathBuf>` : crée `<documents_dir>/.sauvegardes/<AAAAMMJJ-HHMMSS>/`, y écrit `base.dump` (`pg_dump --format=custom --file … --dbname <url>`, l'URL passée en argument, jamais affichée) et `documents.tar.gz` (`tar czf … --exclude=./.sauvegardes -C <documents_dir> .`) ; échec d'un des deux → `Err`.
  - `pub struct Report { pub accounts_deleted: u64, pub files_deleted: u64 }`
  - `pub async fn wipe(state: &AppState, accounts: bool) -> anyhow::Result<Report>` : un seul `TRUNCATE` littéral des tables `WIPED` (sans CASCADE : une table gardée qui en dépendrait fait échouer, c'est voulu) ; si `accounts`, `UPDATE users SET created_by = NULL` puis `DELETE FROM users WHERE role <> 'admin'` et suppression de `vault/<id>` de chacun ; supprime tout le contenu de `documents_dir` sauf `.sauvegardes` et `vault` ; insère une ligne `auth_events` `kind='remise_a_zero'`, `detail` = `comptes effacés : oui|non`, `ip` `127.0.0.1`, `user_agent` `erp-api remise-a-zero`.
  - `pub async fn run(state: &AppState, database_url: &str, accounts: bool) -> anyhow::Result<(PathBuf, Report)>` : `backup` puis `wipe` ; si `backup` échoue, retourne l'erreur sans rien effacer.

- [ ] **Step 1: tests**
  - `chaque_table_est_classee` : l'ensemble des tables de `pg_tables` (schéma public) = `KEPT ∪ WIPED`, sans doublon entre les deux.
  - `les_essais_sont_effaces` : avec un client, un devis, un OD envoyé et signé, un document, un pointage, un congé, une session ; `wipe(false)` → toutes les tables `WIPED` vides sauf une ligne `auth_events` `remise_a_zero` ; les comptes, les structures/catégories de dépenses, `billing_settings` et les coffres restent ; le prochain numéro d'OD redevient 1 (`GET /api/depenses/parametres` → `next_number.n == 1`).
  - `option_comptes` : `wipe(true)` → ne restent que les comptes `admin` ; `accounts_deleted` = nombre de non-admins d'avant.
  - `fichiers_effaces_sauf_coffres_et_sauvegardes` : fichiers dans `documents_dir/a.pdf`, `documents_dir/depenses/x.pdf`, `documents_dir/vault/<admin>/v`, `documents_dir/.sauvegardes/old/base.dump` ; après `wipe(false)` seuls les deux derniers existent.
  - `sauvegarde_ratee_rien_n_est_efface` : `run` avec une URL invalide (`postgres://invalide@127.0.0.1:1/x`) → `Err` ; le client créé avant existe toujours, le fichier `a.pdf` aussi.
  - `sauvegarde_complete` (si `pg_dump` est dans le PATH, sinon le test se termine tôt avec un message) : `backup` crée `base.dump` non vide et `documents.tar.gz` contenant `a.pdf` mais pas `.sauvegardes`.
- [ ] **Step 2:** `cargo test --test remise_a_zero` → FAIL (module absent).
- [ ] **Step 3:** implémenter `reset.rs`, puis dans `main.rs` : `Some("remise-a-zero") => remise_a_zero(state, &args[1..]).await` ; arguments acceptés : `--comptes` seul (autre → `USAGE`) ; affiche ce qui sera effacé et gardé, le dossier de sauvegarde, puis lit une ligne sur l'entrée standard ; différente de `EFFACER LES ESSAIS` → « Rien n'a été effacé. » et code de sortie 1 ; sinon `run`, puis affiche le dossier de sauvegarde et le `Report`. `database_url` = la variable `DATABASE_URL` déjà lue par la configuration.
- [ ] **Step 4:** `cargo test --test remise_a_zero` → PASS ; `cargo test` complet → PASS ; clippy propre ; `docker` absent : vérifier seulement que le Dockerfile ajoute `postgresql17-client` à l'`apk add` existant.
- [ ] **Step 5:** essai réel en local : `printf 'non\n' | cargo run -q -- remise-a-zero` → « Rien n'a été effacé. », code 1, base intacte. Puis sur une copie (`createdb erp_copie -T <base>`) : `printf 'EFFACER LES ESSAIS\n' | DATABASE_URL=<copie> cargo run -q -- remise-a-zero` → sauvegarde créée, tables vidées. Supprimer la copie après.
- [ ] **Step 6:** commit « Remise à zéro : commande erp-api remise-a-zero avec sauvegarde ».

### Task 4: Page Comptes — Modifier et Supprimer

**Files:**
- Modify: `frontend-vue/erp/src/views/app/AdminUsers.vue`

**Interfaces:**
- Consumes: `GET /api/staff` (ligne complète du compte), `PUT /api/staff/{id}` avec `email` (Task 1), `GET /api/admin/users/{id}/traces` et `DELETE /api/admin/users/{id}` (Task 2).

- [ ] **Step 1:** bouton « Modifier » par ligne → `Modal` « Modifier le compte » : nom, e-mail, rôle, fonction, service, téléphone, contrat, début, fin, initiales (mêmes contrôles que `StaffPage.vue`) ; « Enregistrer » → `PUT /api/staff/{id}` ; message « Compte mis à jour. », et si l'e-mail a changé : « Sessions fermées ; une nouvelle invitation est partie si la personne n'avait pas encore de mot de passe. ». Pas de champ mot de passe.
- [ ] **Step 2:** bouton « Supprimer » (absent sur sa propre ligne) → `Modal` « Supprimer le compte » qui charge les traces :
  - `deletable: false` → `.notice error` « Ce compte ne peut pas être supprimé : <labels>. » et bouton « Désactiver le compte » (action `disable` existante) ;
  - sinon : texte « Tout ce qui appartient à <nom> sera effacé : pointages, congés, tâches, agenda, coffre-fort. Irréversible. », champ « Retapez le nom : <nom> », champ « Votre mot de passe » (`type=password`, `autocomplete=current-password`), bouton « Supprimer définitivement » désactivé tant que le nom ne correspond pas ; erreurs de l'API affichées dans la fenêtre.
- [ ] **Step 3:** `cd frontend-vue && npm test && npm run build:erp` → pass, ✓ built.
- [ ] **Step 4:** vérifier dans Chromium (API locale + `vite --config vite.config.erp.ts`, connecté en admin) : modifier un e-mail, tenter de supprimer l'assistante (traces affichées, bouton Désactiver), supprimer un compte de test sans trace ; captures à `deviceScaleFactor: 1` dans le scratchpad, non commitées.
- [ ] **Step 5:** commit « Comptes : modifier et supprimer depuis la page Comptes ».
