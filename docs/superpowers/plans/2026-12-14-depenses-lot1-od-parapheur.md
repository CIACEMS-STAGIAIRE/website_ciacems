# Dépenses et caisse — Lot 1 : ordres de dépense, PDF et parapheur — plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** L'assistante prépare un ordre de dépense (OD) dans l'ERP, joint ses pièces et l'envoie au parapheur. L'OD reçoit alors un numéro définitif. Le DG le signe ou le refuse, puis l'OD passe « À payer » ou est corrigé et renvoyé. On peut l'annuler avec un motif.

**Architecture:** Nouveau module `erp-api/src/modules/depenses/`, construit sur le modèle de `letters` :
- l'état de la signature se lit par jointure sur `signature_requests` ;
- le PDF est rendu avec `pdfdoc` ;
- l'envoi passe par `signatures::submit_generated`.

Côté interface, les pages Vue suivent `SalesPage` / `SaleEditor`. Le paiement, les comptes, l'échéancier et la cloche relèvent des lots 2 et 3, qui ont leurs propres plans.

**Tech Stack:** Rust (Axum, sqlx/PostgreSQL 16, lopdf pour les tests), Vue 3 + TypeScript, tests `node --test`.

**Spec:** `docs/superpowers/specs/2026-12-14-depenses-caisse-design.md` (§5, §6.1, §6.2, §6.7, §6.9, plus la décision n° 12 sur l'Admin).

## Global Constraints

- Messages et libellés en français, avec l'apostrophe typographique ’ dans l'interface (comme les pages existantes). Messages d'erreur API au style de `letters` (« … : … »).
- Montants en FCFA, entiers `i64`, strictement positifs. Pas de centimes.
- Numéro : `AAAA/MM/NNN/CIACEMS/II`.
  - Série annuelle continue : NNN sur 3 chiffres au minimum.
  - `AAAA/MM` sont ceux du premier envoi au parapheur.
  - `II` sont les initiales de la personne qui envoie.
  - Un numéro n'est jamais réutilisé ; un OD annulé garde le sien.
- Rôles :
  - Assistante : écrit tout.
  - Direction : lit tout.
  - Admin : 403 sur les OD et les pièces, mais gère le paramétrage (structures, catégories, numéro de départ, initiales).
  - Employé, Stagiaire : 403 partout dans le module.
- Pièces jointes : privées au module (dossier `documents_dir/depenses/`), jamais classées dans Documents. Chaque ouverture appelle `users::audit` avec le kind `depense_piece_ouverte`.
- Seuls le PDF envoyé et sa copie signée passent par le parapheur et Documents, où l'Admin peut les voir (décision du CTO).
- Catégorie de la demande de signature : `administratif`. Visibilité : `direction` (valeur par défaut de `submit_generated`).
- Heure : `leaves::today(&state.config)` (Abidjan = UTC ; `today_override` dans les tests).
- Pas de secret dans le code. Pas d'identifiant de modèle dans le code ni dans les commits. Les commits se terminent par les deux lignes `Co-Authored-By` / `Claude-Session` de la session.
- Travail sur la branche `feature/depenses-lot1` (créée depuis `develop`). Pas de fusion sans accord du CTO.

**Lancer les tests serveur :** `service postgresql start`, puis :

```bash
cd erp-api && set -a && . /tmp/claude-0/s/481792116509/scratchpad/dev.env && set +a && cargo test --test depenses
```

`dev.env` contient `DATABASE_URL` ; ne jamais l'afficher. `#[sqlx::test]` crée une base par test.

## Review Focus

1. **Deux envois simultanés du même OD, ou de deux OD** : aucun numéro en double et aucun trou. Le compteur avance dans une transaction, et l'envoi est conditionnel (`WHERE status = 'brouillon'`). Test : `deux_envois_un_seul_numero` (Task 5).
2. **L'échec de `submit_generated` après le calcul du numéro** (pas de DG actif, PDF illisible) : le numéro n'est pas consommé et l'OD reste brouillon. Test : `sans_dg_le_numero_n_est_pas_consomme` (Task 5).
3. **Le parapheur agit lui-même sur une demande issue d'un OD** : son « Annuler » et son « Nouvelle version » contourneraient le module. Ils répondent 409. Test : `le_parapheur_ne_touche_pas_un_od` (Task 5).
4. **Une pièce jointe qui n'est pas un PDF, un JPEG ou un PNG**, déguisée par son extension (`.pdf` qui commence par `MZ`) : refusée à la détection du contenu, pas à l'extension. Test : `piece_deguisee_refusee` (Task 3).
5. **Un montant énorme ou une liste de lignes vide ou trop longue** : refusés avec un message clair. Le total en lettres reste juste jusqu'à 999 999 999 999 FCFA. Tests : `lignes_et_montants_valides` (Task 2) et `total_en_lettres` (Task 4).

---

### Task 1: Schéma, initiales et paramétrage (structures, catégories, numéro de départ)

**Files:**
- Create: `erp-api/migrations/0012_depenses.sql`
- Create: `erp-api/src/modules/depenses/mod.rs` (déclarations, rôles, helpers communs)
- Create: `erp-api/src/modules/depenses/settings.rs`
- Modify: `erp-api/src/modules/mod.rs` (`pub mod depenses;`)
- Modify: `erp-api/src/lib.rs` (routes)
- Modify: `erp-api/src/modules/staff.rs` (champ `initials` dans `StaffInput`, `StaffRow` et l'UPDATE)
- Test: `erp-api/tests/depenses.rs` (avec un helper `Office`, copié du modèle `tests/letters.rs` : dg, assistante, admin, employé ; `today_override = 2027-03-10`)

**Interfaces:**
- Produces (SQL) :
  - `users.initials TEXT` : NULL, ou 2 à 4 lettres majuscules A-Z.
  - `expense_structures (id UUID PK, name TEXT UNIQUE NOT NULL, active BOOL NOT NULL DEFAULT TRUE, position INT NOT NULL)`, initialisée avec CIACEMS, CPDK, CPMT, Tingrela (positions 1 à 4).
  - `expense_categories`, de même forme. Initialisée avec, dans cet ordre : « Loyer », « Électricité et eau », « Internet et téléphone », « Salaires et primes », « Impôts et taxes », « Cotisations sociales (CNPS, CNAM) », « Honoraires », « Fournitures », « Entretien et ménage », « Transport », « Autre ».
  - `expense_counters (year INT PK, n INT NOT NULL)`.
  - `expense_orders` :
    - `id` UUID PK ;
    - `status` TEXT CHECK IN (`brouillon`, `envoye`, `paye`, `annule`), DEFAULT `brouillon` ;
    - `number` TEXT UNIQUE, avec CHECK `(status = 'brouillon') = (number IS NULL)` ;
    - `subject` TEXT NOT NULL, `beneficiary` TEXT NOT NULL ;
    - `payment_mode` TEXT CHECK IN (`especes`, `mobile_money`, `virement`) ;
    - `advanced_by` UUID → users NULL ;
    - `urgent` BOOL ;
    - `numbered_on` DATE ;
    - `signature_request_id` UUID → signature_requests ON DELETE SET NULL ;
    - `cancel_reason` TEXT, `cancelled_at` TIMESTAMPTZ, `cancelled_by` UUID ;
    - `created_by`, `updated_by`, `created_at`, `updated_at`.
  - `expense_lines` :
    - `id` UUID PK ;
    - `order_id` → expense_orders ON DELETE CASCADE ;
    - `position` INT ;
    - `label` TEXT ;
    - `structure_id` → expense_structures ;
    - `category_id` → expense_categories ;
    - `amount` BIGINT CHECK > 0.
  - `expense_attachments` : `id` UUID PK, `order_id` → CASCADE, `file_name`, `mime`, `size_bytes`, `sha256`, `uploaded_by`, `created_at`.
- Produces (HTTP, Admin pour écrire ; lecture pour Admin, Direction et Assistante) :
  - `GET /api/depenses/parametres` → `{ structures: [{id,name,active}], categories: [...], next_number: { year, n } }`. `next_number` porte sur l'année de `today`.
  - `POST /api/depenses/structures {name}` et `PUT /api/depenses/structures/{id} {name, active}`. Même chose pour `/categories`.
  - `PUT /api/depenses/numero {next: i32}` : fixe le prochain numéro de l'année en cours. Répond 409 « Des ordres de dépense sont déjà numérotés cette année : le numéro suit leur série. » dès qu'un OD de l'année a un numéro.
  - `PUT /api/staff/{id}` accepte `initials` : `None`, ou une chaîne mise en majuscules et validée par `^[A-Z]{2,4}$`. Sinon 400 « Les initiales comptent 2 à 4 lettres. ».
- Produces (Rust) :
  - `depenses::ROLES_READ = [Direction, Assistante]` et `depenses::ROLES_WRITE = [Assistante]` ;
  - `pub(crate) async fn depenses::settings::next_number(state, year: i32) -> AppResult<i32>`, qui renvoie `n + 1`, ou 1 sans ligne de compteur.

- [ ] **Step 1: Écrire les tests en échec** dans `tests/depenses.rs`.
  - `parametres_initiaux` : l'assistante obtient 4 structures (dans l'ordre CIACEMS, CPDK, CPMT, Tingrela), 11 catégories et `next_number == {year: 2027, n: 1}`.
  - `admin_fixe_le_numero_de_depart` : l'admin envoie `PUT /numero {next: 46}` → 204, puis le GET donne `n == 46`. L'assistante reçoit 403 sur ce PUT. `{next: 0}` donne 400.
  - `admin_gere_les_structures` : il crée « Bingerville » et le renomme. `active: false` le fait disparaître des choix (`active` à false dans la liste). Un nom en double donne 409. L'assistante reçoit 403.
  - `initiales_du_personnel` : l'admin met `"mk"` → stocké `"MK"`. `"M"` et `"MKOU5"` donnent 400.
  - `employe_exclu` : l'employé reçoit 403 sur `GET /api/depenses/parametres`.
- [ ] **Step 2: Lancer les tests** (commande des Global Constraints). Attendu : échec de compilation ou 404.
- [ ] **Step 3: Écrire la migration, `settings.rs`, les routes et le champ `initials`.**
  - Le numéro de départ s'écrit `INSERT … ON CONFLICT (year) DO UPDATE SET n = $next - 1`.
  - Le refus 409 se décide par `EXISTS (SELECT 1 FROM expense_orders WHERE number IS NOT NULL AND extract(year FROM numbered_on) = $year)`.
- [ ] **Step 4: Relancer les tests.** Attendu : tous PASS, et `cargo test` complet vert (les tests `staff` existants passent toujours).
- [ ] **Step 5: Commit** « Dépenses : schéma, initiales, structures, catégories et numéro de départ ».

### Task 2: Brouillons d'OD (créer, lire, modifier, supprimer, lister)

**Files:**
- Create: `erp-api/src/modules/depenses/orders.rs`
- Modify: `erp-api/src/lib.rs`
- Test: `erp-api/tests/depenses.rs`

**Interfaces:**
- Consumes : les tables de Task 1, `ROLES_READ` et `ROLES_WRITE`.
- Produces (HTTP) :
  - `POST /api/depenses` (Assistante) → 201 `{ order }`.
  - `GET /api/depenses?etat=&year=&q=` (Direction, Assistante) → `{ orders: [...] }`.
  - `GET /api/depenses/{id}` → `{ order }`.
  - `PUT /api/depenses/{id}` : autorisé si `etat` vaut `brouillon` ou `refuse`. Sinon 409 « Cet ordre de dépense est signé ou annulé : il ne change plus. ».
  - `DELETE /api/depenses/{id}` : brouillon seulement, sinon 409.
- Produces (corps d'entrée `OrderInput`) :
  - `subject` (1 à 200 caractères) ;
  - `beneficiary` (1 à 200) ;
  - `payment_mode` (`especes`, `mobile_money` ou `virement`) ;
  - `advanced_by: Option<Uuid>` : utilisateur actif, sinon 400 « Personne introuvable. » ;
  - `urgent: bool` ;
  - `lines: [{label 1..200, structure_id, category_id, amount}]`, 1 à 30 lignes. Chaque structure et chaque catégorie doit exister et être active ; sinon 400 « Structure inconnue ou désactivée. » (même texte pour une catégorie).
  - Chaque `amount` est compris entre 1 et 999 999 999 999 ; sinon 400 « Montant invalide. ».
  - Aucune ligne : 400 « Ajoutez au moins une ligne. ».
- Produces (JSON `order`) : `id`, `status`, `etat`, `number`, `subject`, `beneficiary`, `payment_mode`, `advanced_by`, `advanced_by_name`, `urgent`, `numbered_on`, `total`, `lines: [{label, structure_id, structure, category_id, category, amount}]`, `attachments: [{id, file_name, mime, size_bytes}]`, `signature_request_id`, `signature_reference`, `decision_comment`, `cancel_reason`, `created_by_name`, `created_at`, `updated_at`.
- Produces (Rust) :
  - `pub(crate) const ETAT_SQL: &str` : une expression CASE réutilisée partout. Ses valeurs :
    - `brouillon` (status brouillon) ;
    - `annule` ;
    - `paye` ;
    - `au_parapheur` (status envoye, signature `en_attente`) ;
    - `refuse` ;
    - `a_payer` (signature `signe`).
  - `pub(crate) async fn fetch(state, id) -> AppResult<Order>`.

- [ ] **Step 1: Écrire les tests en échec.**
  - `brouillon_cree_et_relu` : le POST avec 2 lignes (CIACEMS 30 000, Tingrela 120 000) répond 201, avec `etat == "brouillon"`, `number == null` et `total == 150000`. Le GET de la Direction renvoie le même OD ; celui de l'Admin donne 403.
  - `lignes_et_montants_valides` : refusent avec 400 et le message exact :
    - 0 ligne ;
    - 31 lignes ;
    - `amount` 0 ;
    - `amount` 1 000 000 000 000 ;
    - une structure désactivée.
  - `seule_l_assistante_ecrit` : la Direction reçoit 403 sur POST, PUT et DELETE.
  - `modifier_et_supprimer_un_brouillon` : le PUT remplace les lignes (3 → 1) et le DELETE répond 204.
  - `liste_filtree` : `?etat=brouillon` ne rend que les brouillons, et `?q=CIE` cherche dans l'objet, le bénéficiaire, le numéro et les libellés.
- [ ] **Step 2: Lancer les tests.** Attendu : FAIL (404).
- [ ] **Step 3: Écrire `orders.rs`.** Les lignes sont remplacées en bloc (DELETE puis INSERT) dans une transaction. Le `total` est calculé en SQL (`sum(amount)`).
- [ ] **Step 4: Relancer les tests.** Attendu : PASS.
- [ ] **Step 5: Commit** « Dépenses : brouillons d'ordres de dépense ».

### Task 3: Pièces jointes privées au module

**Files:**
- Create: `erp-api/src/modules/depenses/attachments.rs`
- Modify: `erp-api/src/lib.rs` (avec `DefaultBodyLimit::max(state.config.document_max_bytes + 64 * 1024)`, comme `documents`)
- Test: `erp-api/tests/depenses.rs` (helper `multipart`, copié de `tests/lot5.rs`)

**Interfaces:**
- Consumes : `orders::fetch` et `documents::{detect, safe_name, content_disposition, tokio_util_stream}`.
- Produces (HTTP) :
  - `POST /api/depenses/{id}/pieces` (Assistante, multipart avec le champ `file`). Autorisé quand `etat` vaut `brouillon` ou `refuse`. Accepte seulement les types détectés `application/pdf`, `image/jpeg` et `image/png` ; sinon 400 « Joignez un PDF, une photo JPEG ou PNG. ». Le fichier est écrit dans `documents_dir/depenses/{attachment_id}`. Répond 201 `{ attachment }`.
  - `GET /api/depenses/{id}/pieces/{pid}` (Direction, Assistante) : renvoie le fichier inline, avec `Cache-Control: private, no-store`, et appelle `users::audit(pool, Some(me.id), None, "depense_piece_ouverte", &client, Some("<numéro ou id> · <file_name>"))`. L'Admin reçoit 403.
  - `DELETE /api/depenses/{id}/pieces/{pid}` : Assistante, `etat` brouillon ou refuse. Supprime la ligne et le fichier.
  - Supprimer un brouillon (Task 2) supprime aussi ses fichiers.

- [ ] **Step 1: Écrire les tests en échec.**
  - `piece_jointe_aller_retour` : envoi d'un PDF minimal puis GET : mêmes octets. Une ligne `auth_events` de kind `depense_piece_ouverte` existe. L'Admin reçoit 403.
  - `piece_deguisee_refusee` : un `facture.pdf` qui contient `MZ\x90\x00` donne 400 avec le message exact.
  - `pas_de_piece_sur_un_od_signe` : envoi au parapheur (Task 5) puis signature → POST `/pieces` donne 409. Ce test est marqué `#[ignore]` jusqu'à la Task 5 ; l'`#[ignore]` est retiré dans la Task 5.
- [ ] **Step 2: Lancer les tests.** Attendu : FAIL.
- [ ] **Step 3: Écrire `attachments.rs`**, sur le modèle de la réception dans `documents.rs` (fichier temporaire, puis `detect` sur les premiers octets, puis renommage).
- [ ] **Step 4: Relancer les tests.** Attendu : PASS (hors test ignoré).
- [ ] **Step 5: Commit** « Dépenses : pièces jointes privées ».

### Task 4: PDF de l'ordre de dépense

**Files:**
- Create: `erp-api/src/modules/depenses/pdf.rs`
- Modify: `erp-api/src/lib.rs` (`GET /api/depenses/{id}/pdf`)
- Test: `erp-api/tests/depenses.rs`

**Interfaces:**
- Consumes : `pdfdoc::{letterhead, legal_footer, build, wrap, Page, Font, …}`, `sales::settings::load` (l'en-tête de la société), `sales::money::{in_words, group}` et `leaves::requests::fr_date`.
- Produces :
  - `pub struct OrderPdf<'a> { number: Option<&'a str>, date: Date, subject, beneficiary, payment_mode_label, advanced_by: Option<&str>, lines: &[(label, structure, category, amount)], total: i64, attachments: &[&str], prepared_by: &str, company: &Settings }`.
  - `pub fn render(o: &OrderPdf) -> anyhow::Result<Vec<u8>>`.
  - `pub(crate) async fn orders::render(state, &Order) -> AppResult<Vec<u8>>`, qui exécute le rendu dans `spawn_blocking`.
  - `GET /api/depenses/{id}/pdf` (Direction, Assistante) : `inline`, `private, no-store`. Pour un brouillon, le PDF porte « BROUILLON » à la place du numéro et la date du jour.
- Texte exact du PDF, de haut en bas :
  - « ORDRE DE DÉPENSE » ;
  - « N° {numéro} » ;
  - « Abidjan, le {fr_date} » ;
  - « Objet : … » ;
  - « Bénéficiaire : … » ;
  - un tableau aux colonnes « N° », « Libellé », « Structure », « Montant (FCFA) », dont les montants sont formatés avec `group` ;
  - « Total : {group} FCFA » ;
  - « Arrêté le présent ordre de dépense à la somme de {in_words} francs CFA. » ;
  - « Mode de paiement prévu : Espèces | Mobile Money | Virement » ;
  - si l'OD a été avancé : « Avancé par : {nom} — à rembourser » ;
  - « Pièces jointes : » suivi des noms de fichiers, ou « Aucune » ;
  - « Préparé par : {nom} » ;
  - un cadre de signature « Le Directeur Général ».
  - Les lignes du tableau passent à la page suivante quand il n'y a plus de place (même mécanisme `room` que `letters/pdf.rs`).

- [ ] **Step 1: Écrire les tests en échec.** Ils extraient le texte avec lopdf et comparent mot à mot, comme `Office::pdf_text` dans `tests/letters.rs`.
  - `pdf_du_brouillon` : contient « BROUILLON », « Tingrela », « 150 000 », « cent cinquante mille francs CFA » et « Mode de paiement prévu : Espèces ».
  - `total_en_lettres` : une ligne de 999 999 999 999 donne le texte de `in_words(999_999_999_999)`.
  - `pdf_sur_plusieurs_pages` : avec 30 lignes, le document a au moins 2 pages, et le libellé de la ligne 30 apparaît.
  - `pdf_interdit_a_l_admin` : 403.
- [ ] **Step 2: Lancer les tests.** Attendu : FAIL.
- [ ] **Step 3: Écrire `pdf.rs` et la route.**
- [ ] **Step 4: Relancer les tests.** Attendu : PASS. Ouvrir une fois le PDF d'exemple en image (`pdftoppm`) pour vérifier la mise en page à l'œil. La capture reste dans le scratchpad et n'est pas commitée.
- [ ] **Step 5: Commit** « Dépenses : PDF de l'ordre de dépense ».

### Task 5: Envoi au parapheur et numérotation

**Files:**
- Modify: `erp-api/src/modules/depenses/orders.rs` (route `envoyer`)
- Modify: `erp-api/src/modules/signatures.rs` (verrous `cancel` et `new_version`, et deux fonctions `pub(crate)`)
- Modify: `erp-api/src/lib.rs`
- Test: `erp-api/tests/depenses.rs`

**Interfaces:**
- Consumes : `signatures::submit_generated` et `Generated`, `orders::render`, `settings::next_number`.
- Produces (HTTP) : `POST /api/depenses/{id}/envoyer {urgent?: bool, note?: string}` (Assistante).
  - Si l'utilisateur n'a pas d'initiales : 400 « Demandez à l'administrateur de renseigner vos initiales. ».
  - Si l'OD n'est pas un brouillon : 409.
  - Dans une transaction :
    - le compteur avance (`INSERT … ON CONFLICT (year) DO UPDATE SET n = expense_counters.n + 1 RETURNING n`) ;
    - le numéro est formé : `format!("{y}/{m:02}/{n:03}/CIACEMS/{initials}")` ;
    - l'OD passe en `envoye`, avec `number` et `numbered_on = today` (`WHERE status = 'brouillon'`) ;
    - le PDF numéroté est rendu ;
    - `submit_generated` est appelé avec :
      - `title = "Ordre de dépense {number} — {subject}"` ;
      - `file_name = "OD-{number avec / remplacé par -}.pdf"` ;
      - `category: "administratif"` ;
      - `urgent` = celui du corps de la requête, ou celui de l'OD ;
    - `signature_request_id` est enregistré, puis la transaction est validée.
  - Toute erreur avant le commit annule le numéro.
  - Répond 201 `{ order }`, avec `etat == "au_parapheur"`.
- Produces (Rust, dans `signatures.rs`) :
  - `pub(crate) async fn linked_to_expense(state, request_id) -> AppResult<bool>`.
  - `cancel` et `new_version` répondent 409 « Ce document vient des Dépenses : annulez-le ou renvoyez-le depuis l'ordre de dépense. » quand `linked_to_expense` est vrai.
  - `pub(crate) async fn resubmit_generated(state, me, client, request_id: Uuid, bytes: Vec<u8>, file_name: String, note: Option<String>) -> AppResult<Request>` : même travail que `new_version`, sans multipart. La logique commune est factorisée, et `new_version` l'appelle.
  - `pub(crate) async fn withdraw(state, me, client, request_id) -> AppResult<()>` : la logique de `cancel`, sans les contrôles de rôle et de lien.

- [ ] **Step 1: Écrire les tests en échec.**
  - `envoi_numerote_et_signe` :
    - l'admin met les initiales « MK » à l'assistante ;
    - l'envoi répond 201, avec `number == "2027/03/001/CIACEMS/MK"` et `etat == "au_parapheur"` ;
    - `GET /api/signatures?vue=a_signer`, appelé par la DG, contient le titre « Ordre de dépense 2027/03/001/CIACEMS/MK — … » ;
    - la DG signe (`POST /api/signatures/sign {ids, password: GOOD}`) ;
    - le GET de l'OD donne alors `etat == "a_payer"`, et le PUT répond 409.
  - `numero_de_depart_respecte` : avec `PUT /numero {next: 46}` puis l'envoi, `number` commence par `2027/03/046/`.
  - `sans_initiales_refuse` : 400 avec le message exact, et l'OD reste brouillon.
  - `deux_envois_un_seul_numero` : deux `envoyer` concurrents sur le même OD (`tokio::join!`) donnent une réponse 201 et une 409. Le compteur vaut 1.
  - `sans_dg_le_numero_n_est_pas_consomme` : sans DG actif (désactivé), l'envoi donne 400. L'OD reste brouillon, et `next_number` vaut toujours 1.
  - `le_parapheur_ne_touche_pas_un_od` : `POST /api/signatures/{rid}/cancel` répond 409 avec le message exact.
  - Retirer l'`#[ignore]` de `pas_de_piece_sur_un_od_signe` (Task 3).
- [ ] **Step 2: Lancer les tests.** Attendu : FAIL.
- [ ] **Step 3: Écrire la route et les changements dans `signatures.rs`.**
- [ ] **Step 4: Relancer les tests.** Attendu : tout `--test depenses` PASS, et `cargo test` complet vert (`lot5` et `letters` inchangés).
- [ ] **Step 5: Commit** « Dépenses : envoi au parapheur et numérotation ».

### Task 6: Refus, renvoi et annulation

**Files:**
- Modify: `erp-api/src/modules/depenses/orders.rs`
- Modify: `erp-api/src/lib.rs`
- Test: `erp-api/tests/depenses.rs`

**Interfaces:**
- Consumes : `signatures::{resubmit_generated, withdraw}`.
- Produces (HTTP) :
  - `POST /api/depenses/{id}/renvoyer {note?}` (Assistante) : seulement si `etat == "refuse"`, sinon 409. Le PDF est rendu à nouveau avec le même numéro et le même `numbered_on`, puis passe par `resubmit_generated`. Répond `{ order }`, avec `etat == "au_parapheur"`.
  - `POST /api/depenses/{id}/annuler {reason}` (Assistante) :
    - `reason` est obligatoire (1 à 500 caractères) ; sinon 400 « Indiquez le motif de l'annulation. » ;
    - autorisé pour `etat` au_parapheur, refuse ou a_payer. Un brouillon se supprime au lieu d'être annulé : 409 ;
    - au_parapheur ou refuse : `withdraw` ;
    - a_payer : le document signé lié (`signature_requests.document_id`) est mis à jour : `title = 'ANNULÉ — ' || title` et `description = concat_ws(E'\n', description, 'Ordre de dépense annulé le {fr_date} : {reason}')` ;
    - ensuite, `status = 'annule'`, avec `cancel_reason`, `cancelled_at` et `cancelled_by`. Le numéro reste.

- [ ] **Step 1: Écrire les tests en échec.**
  - `refus_correction_renvoi` :
    - la DG refuse avec le commentaire « Joindre la facture » (`POST /api/signatures/{rid}/refuse`) ;
    - l'OD donne `etat == "refuse"` et `decision_comment == "Joindre la facture"` ;
    - le PUT modifie le montant, une pièce est jointe, puis `renvoyer` ;
    - l'OD donne `etat == "au_parapheur"`, avec le même `number` ;
    - la demande de signature est passée à `version == 2`.
  - `annuler_au_parapheur` : l'annulation avec motif donne `etat == "annule"`. La demande de signature passe en `annule`, et le numéro reste sur l'OD.
  - `annuler_un_od_signe` : après signature, l'annulation met `GET /api/documents/{document_id}` (vu par la DG) à un titre qui commence par « ANNULÉ — » et à une description qui contient le motif.
  - `motif_obligatoire` : 400 avec le message exact.
  - `numero_jamais_reutilise` : un OD 001 est annulé, puis un nouvel OD est envoyé : il reçoit le numéro 002.
- [ ] **Step 2: Lancer les tests.** Attendu : FAIL.
- [ ] **Step 3: Écrire les deux routes.**
- [ ] **Step 4: Relancer les tests.** Attendu : PASS, avec `cargo test` complet et `cargo clippy --all-targets -- -D warnings` propres.
- [ ] **Step 5: Commit** « Dépenses : refus, renvoi et annulation ».

### Task 7: Fonctions d'interface testables (`depenses.ts`)

**Files:**
- Create: `frontend-vue/erp/src/depenses.ts`
- Test: `frontend-vue/tests/depenses.test.mjs`

**Interfaces:**
- Produces (TypeScript) :
  - les types `Etat = 'brouillon' | 'au_parapheur' | 'refuse' | 'a_payer' | 'paye' | 'annule'`, `PaymentMode`, `OrderLine`, `Order` et `ExpenseSettings`, qui reprennent le JSON de la Task 2 ;
  - `etatLabel: Record<Etat, string>` = Brouillon, Au parapheur, Refusé, À payer, Payé, Annulé ;
  - `modeLabel: Record<PaymentMode, string>` = Espèces, Mobile Money, Virement ;
  - `totalOf(lines: {amount: number}[]): number` ;
  - `editable(e: Etat): boolean` : vrai pour brouillon et refuse ;
  - `cancellable(e: Etat): boolean` : vrai pour au_parapheur, refuse et a_payer ;
  - `fcfa(n: number): string` : « 150 000 FCFA », avec une espace fine insécable comme `sales.ts`. Réutiliser `parseAmount` de `sales.ts` pour la saisie.

- [ ] **Step 1: Écrire les tests en échec.**
  - `totalOf([{amount:30000},{amount:120000}]) === 150000` ;
  - `editable('refuse') === true`, `editable('a_payer') === false` ;
  - `cancellable('brouillon') === false` ;
  - `etatLabel.a_payer === 'À payer'` ;
  - `fcfa(150000)` se termine par « FCFA » et groupe les milliers.
- [ ] **Step 2: Lancer `npm test`** dans `frontend-vue`. Attendu : FAIL (export absent).
- [ ] **Step 3: Écrire `depenses.ts`.**
- [ ] **Step 4: Relancer `npm test`.** Attendu : PASS.
- [ ] **Step 5: Commit** « Dépenses : fonctions d'affichage ».

### Task 8: Pages Vue, navigation et initiales

**Files:**
- Create: `frontend-vue/erp/src/views/modules/ExpensesPage.vue` (`/depenses`) : liste.
  - Onglets d'état : Tous, Brouillons, Au parapheur, Refusés, À payer, Annulés.
  - Recherche et année.
  - Colonnes : N°, objet, bénéficiaire, structures, total, état. Un badge « Urgent » le cas échéant.
  - Bouton « Nouvel ordre de dépense » pour l'assistante.
- Create: `frontend-vue/erp/src/views/modules/ExpenseEditor.vue` (`/depenses/nouveau` et `/depenses/:id`).
  - Formulaire si `editable`, lecture seule sinon.
  - Lignes : libellé, structure, catégorie, montant ; total en direct avec `totalOf`.
  - Champs : bénéficiaire, mode de paiement, « Avancé par » (liste `GET /api/staff`), « Urgent ».
  - Pièces : envoi avec `uploadForm`, liste, ouverture, suppression.
  - Actions : « Enregistrer » ; « Aperçu PDF » (nouvel onglet `/api/depenses/{id}/pdf`) ; « Imprimer » (`openPrint`) ; « Envoyer au parapheur » ; « Renvoyer au DG » si refusé ; « Annuler l'ordre » (modale avec motif) si `cancellable`.
  - Le commentaire de refus du DG s'affiche en tête quand `etat == 'refuse'`.
  - Si l'utilisateur n'a pas d'initiales, le message d'erreur de l'API s'affiche tel quel.
- Create: `frontend-vue/erp/src/views/modules/ExpenseSettings.vue` (`/depenses/parametres`, Admin) : structures et catégories (ajouter, renommer, activer ou désactiver), « Prochain numéro {année} ».
- Modify: `frontend-vue/erp/src/router.ts` :
  - `depenses`, `depenses/nouveau` et `depenses/:id` avec `roles: ['direction', 'assistante']` ;
  - `depenses/parametres` avec `roles: ['admin']`. Déclarer `parametres` et `nouveau` avant `:id`.
- Modify: `frontend-vue/erp/src/nav.ts` :
  - Assistante : « Dépenses » (icône `invoice`, `/depenses`) après « Devis et factures ».
  - Direction : « Dépenses » dans Pilotage, après « Ventes ».
  - Admin : « Paramètres des dépenses » dans Administration. La branche direction et admin est commune : filtrer par `role`, comme pour `admin`.
- Modify: `frontend-vue/erp/src/views/modules/StaffPage.vue` : champ « Initiales » (2 à 4 lettres, mis en majuscules), modifiable par l'Admin.

- [ ] **Step 1: Écrire les pages, le routeur, la navigation et le champ Initiales.**
- [ ] **Step 2: Lancer `npm test` puis `npm run build:erp`.** Attendu : PASS et `✓ built`.
- [ ] **Step 3: Vérifier dans Chromium (Playwright).** Utiliser l'API locale (`cargo run`, avec `dev.env`) et `vite --config vite.config.erp.ts`, connecté en assistante puis en DG, comme les scripts de `scratchpad/e2e/`. Parcours :
  1. créer un OD de 2 lignes ;
  2. joindre un PDF ;
  3. envoyer → numéro affiché ;
  4. la DG refuse ;
  5. corriger et renvoyer ;
  6. la DG signe → « À payer » ;
  7. annuler avec motif.

  Captures à `deviceScaleFactor: 1` dans `scratchpad/captures-depenses/`, non commitées. En vérifier au moins la liste, l'éditeur avec ses lignes et l'état « Refusé ».
- [ ] **Step 4: Commit** « Dépenses : pages, navigation et initiales ».
