# Mes sessions et journal des actions — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** chacun voit et ferme ses sessions ouvertes ; l'administrateur consulte un journal qui couvre connexions, comptes, sécurité et actions de travail sensibles.

**Architecture:** le journal reste la table `auth_events` existante. Un module `erp-api/src/journal.rs` porte l'aide `trace()` (écriture sans jamais faire échouer l'action), la correspondance action → type (`group_of`) et la route de lecture admin. Les sessions se lisent dans `sessions` via `erp-api/src/auth/my_sessions.rs`. Côté Vue : une carte dans « Mon compte », une page « Journal » admin, et `journal.ts` (libellés, appareil).

**Tech Stack:** Axum + sqlx (PostgreSQL), Vue 3 + TypeScript.

**Spec:** `docs/superpowers/specs/2026-12-16-sessions-journal-design.md`

## Global Constraints

- `AppError::BadRequest` → 422, `Forbidden` → 403, `NotFound` → 404, `Unauthorized` → 401 ; corps `{"error": "<message>"}`.
- Requêtes SQL littérales (macros `concat!` permises, pas de `format!` sauf `AssertSqlSafe` sur constantes internes).
- Pas de `cargo fmt` global ; rustfmt seulement avec `--config skip_children=true` sur un fichier neuf.
- Le détail d'une ligne ne contient jamais de secret, de mot de passe ni de contenu de document.
- Aucune route ne modifie ni n'efface une ligne du journal.
- Coffre-fort : pour l'admin, `detail` vaut `null` sur toute action `vault_*`.
- Une session d'un autre compte → 404.

## Review Focus

1. **Fermer la session d'un autre compte** en devinant son id : 404 et la session reste ouverte. Test `fermer_la_session_d_un_autre` (Task 1).
2. **Session fermée encore utilisée** : la requête suivante de cet appareil reçoit 401. Test `fermer_une_session` (Task 1).
3. **Un non-admin appelle le journal** (DG compris) : 403. Test `journal_reserve_a_l_admin` (Task 1).
4. **Détail du coffre visible par l'admin** : `detail` null pour `vault_*`. Test `journal_masque_le_coffre` (Task 1).
5. **L'écriture du journal échoue** : l'action réussit quand même (journal noté en avertissement). Test unitaire `trace_n_echoue_jamais` (Task 1).

---

### Task 1: Sessions et journal côté serveur

**Files:**
- Create: `erp-api/src/journal.rs`, `erp-api/src/auth/my_sessions.rs`
- Modify: `erp-api/src/lib.rs` (routes, `pub mod journal`), `erp-api/src/auth/mod.rs`, `erp-api/tests/common/mod.rs` (aide `events`)
- Test: `erp-api/tests/journal.rs` (nouveau)

**Interfaces:**
- Produces:
  - `pub async fn trace(state: &AppState, me: &CurrentUser, client: &Client, kind: &str, detail: impl Into<String>)` — appelle `users::audit` ; en cas d'erreur, `tracing::warn!` et rien d'autre (retour `()`).
  - `pub fn group_of(kind: &str) -> &'static str` — `connexions` (login_*, otp_*, logout, account_locked, reset_*, password_*, session_revoked, sessions_revoked_others), `comptes` (user_*, email_changed, invite_resent, staff_updated, remise_a_zero, delete_password_failed), `coffre` (vault_*), `parapheur` (document_signed, signature_*), `documents` (document_* sauf document_signed), `depenses` (expense_*, depense_*), `ventes` (sale_*, payment_*, billing_*), `conges` (leave_*, holiday_*), `courriers` (letter_*), `projets` (project_*), sinon `autres`.
  - `GET /api/auth/sessions` → `{"sessions": [{id, ip, user_agent, created_at, last_seen_at, is_current, office_network}]}` : sessions non révoquées, non expirées, du compte ; plus récentes d'abord.
  - `DELETE /api/auth/sessions/{id}` → 204 ; la session courante → 422 « Pour fermer cet appareil, déconnectez-vous. » ; journal `session_revoked` (détail : IP et navigateur de la session fermée).
  - `POST /api/auth/sessions/close-others` → `{"closed": n}` ; journal `sessions_revoked_others` (détail « n session(s) »).
  - `GET /api/admin/journal?user_id=&group=&from=&to=&q=&page=` (admin seulement) → `{"events": [{id, created_at, user_id, person, kind, group, detail, ip}], "has_more": bool}` ; `person` = nom du compte, sinon l'e-mail saisi ; 50 par page (`page` à partir de 1), plus récent d'abord ; `from`/`to` dates incluses (fuseau Africa/Abidjan) ; `q` cherche sans casse dans `detail` et `person` ; `group` inconnu → 422 « Type inconnu. ». Filtre par type : lire `SELECT DISTINCT kind FROM auth_events`, garder ceux dont `group_of` correspond, puis `kind = ANY($n)`.
  - `GET /api/admin/journal/people` → `{"people": [{id, full_name}]}` (tous les comptes, actifs ou non) pour le filtre.
  - Aide de test `App::events(&self, kind: &str) -> Vec<Option<String>>` (détails des lignes de ce type, plus anciennes d'abord).

- [ ] **Step 1: tests** dans `tests/journal.rs` :
  - `mes_sessions` : deux connexions du même compte (deux `sign_in`) → la liste a 2 sessions, une seule `is_current: true` selon le cookie utilisé.
  - `fermer_une_session` : fermer l'autre → 204 ; le cookie de l'autre reçoit 401 sur `/api/auth/me` ; journal `session_revoked` présent ; fermer la session courante → 422.
  - `fermer_les_autres` : trois connexions ; `close-others` depuis la première → `{"closed": 2}`, la première marche encore, les deux autres 401.
  - `fermer_la_session_d_un_autre` : A ferme l'id d'une session de B → 404, B marche encore.
  - `journal_reserve_a_l_admin` : DG, assistante, employé → 403 sur `/api/admin/journal` et `/api/admin/journal/people`.
  - `journal_filtres` : après une connexion ratée de B et une réussie de A : filtre `user_id` de B → seulement les lignes de B ; `group=connexions` → toutes de ce type ; `group=foo` → 422 ; `q` = un mot du détail → trouvé ; `from` demain → vide ; 60 lignes insérées → page 1 = 50 et `has_more: true`, page 2 = 10 et `has_more: false`.
  - `journal_masque_le_coffre` : une ligne `vault_item_added` avec détail « Banque SIB » → `detail: null` pour l'admin.
  - test unitaire `trace_n_echoue_jamais` dans `journal.rs` : `group_of` sur un échantillon de chaque type (dont `document_signed` → `parapheur`, `depense_piece_ouverte` → `depenses`, `inconnu` → `autres`) ; et `trace` sur un pool fermé ne panique pas (`#[sqlx::test]` dans `tests/journal.rs` : `pool.close()` avant l'appel).
- [ ] **Step 2:** `cargo test --test journal` → FAIL (routes absentes, 404/405).
- [ ] **Step 3:** implémenter `journal.rs`, `my_sessions.rs`, routes, aide de test. `office_network` = `state.config.office_ips` contient l'IP de la session (parsée).
- [ ] **Step 4:** `cargo test --test journal` → PASS ; `cargo test` complet → PASS ; clippy propre.
- [ ] **Step 5:** commit « Journal et sessions : lecture et fermeture ».

### Task 2: Traces — comptes, documents, parapheur, courriers, projets

**Files:**
- Modify: `erp-api/src/modules/staff.rs`, `documents.rs`, `signatures.rs`, `letters/mod.rs`, `projects.rs` (ajouter l'extracteur `client: Client` où il manque)
- Test: assertions ajoutées dans `tests/comptes.rs` (ou le test existant de `staff`), `tests/documents.rs`, `tests/lot5.rs` (parapheur), `tests/letters.rs`, `tests/lot2`/`modules.rs` (projets : le fichier qui teste déjà `DELETE /api/projects/{id}`)

**Interfaces:**
- Consumes: Task 1 `trace`, `App::events`.
- Produces (actions et détail) :
  - `staff_updated` : « Nom — champs modifiés : poste, service… » ; si le rôle change, ajouter « ; rôle : employé → assistante » (libellés français des rôles).
  - `document_uploaded` (« Titre — visibilité »), `document_updated` (« Titre » ; si la visibilité change : « ; visibilité : Privé → Équipe »), `document_archived`, `document_restored` (« Titre »), `document_deleted` (« Titre — fichier.pdf »).
  - `signature_requested` (« Réf — Titre → Signataire »), `signature_new_version`, `signature_refused`, `signature_cancelled` (« Réf — Titre »).
  - `letter_validated`, `letter_to_parapheur`, `letter_deleted` (« Réf ou titre »).
  - `project_deleted` (« Nom du projet »).
- [ ] **Step 1:** dans chaque fichier de test, après l'action déjà testée, `assert!(app.events("<kind>").await.last().unwrap().as_deref().unwrap().contains("<titre attendu>"))` ; pour le rôle : changer employé → assistante et vérifier « rôle : employé → assistante ».
- [ ] **Step 2:** `cargo test` → FAIL sur ces assertions.
- [ ] **Step 3:** ajouter `journal::trace(...)` après le succès de chaque action (après `commit` s'il y a une transaction).
- [ ] **Step 4:** `cargo test` → PASS ; clippy propre.
- [ ] **Step 5:** commit « Journal : comptes, documents, parapheur, courriers, projets ».

### Task 3: Traces — dépenses, ventes, congés

**Files:**
- Modify: `erp-api/src/modules/depenses/orders.rs`, `depenses/attachments.rs`, `depenses/settings.rs`, `sales/documents.rs`, `sales/settings.rs`, `leaves/requests.rs`, `leaves/balances.rs`, `leaves/holidays.rs`
- Test: assertions ajoutées dans `tests/depenses.rs`, `tests/sales.rs`, `tests/lot6.rs` (ou le fichier qui teste déjà les congés)

**Interfaces:**
- Consumes: Task 1 `trace`, `App::events`.
- Produces :
  - `expense_created`, `expense_sent`, `expense_resent`, `expense_cancelled`, `expense_deleted` (« N° ou brouillon — objet — montant FCFA ») ; `expense_attachment_deleted` (« N° — fichier ») ; `expense_settings_changed` (« prochain numéro : 12 », « structure ajoutée : CPDK », « catégorie modifiée : Carburant »).
  - `sale_issued` (« N° — client — total TTC FCFA »), `sale_status_changed` (« N° : envoyé → payé »), `sale_invoiced` (« N° devis → N° facture »), `sale_credit_note` (« N° avoir pour N° facture »), `payment_added` / `payment_deleted` (« N° — montant FCFA »), `sale_deleted` (« brouillon — client »), `sale_fne_set` (« N° — numéro FNE »), `billing_settings_changed` (« Paramètres de facturation »).
  - `leave_accepted`, `leave_refused`, `leave_cancelled` (« Personne — type — du … au … »), `leave_balance_adjusted` (« Personne — ±n jours — motif »), `holiday_added` / `holiday_removed` (« 2027-01-01 — libellé »).
- [ ] **Step 1:** assertions comme en Task 2, une par action, dans les tests existants qui font déjà ces actions (en ajouter un court là où aucun test ne fait l'action).
- [ ] **Step 2:** `cargo test` → FAIL sur ces assertions.
- [ ] **Step 3:** ajouter les `journal::trace(...)`.
- [ ] **Step 4:** `cargo test` → PASS ; clippy propre.
- [ ] **Step 5:** commit « Journal : dépenses, ventes, congés ».

### Task 4: Interface

**Files:**
- Create: `frontend-vue/erp/src/journal.ts`, `frontend-vue/erp/src/views/app/JournalPage.vue`, `frontend-vue/erp/src/components/SessionsCard.vue`, `frontend-vue/tests/journal.test.mjs`
- Modify: `frontend-vue/erp/src/views/app/MyAccount.vue`, `router.ts` (route `journal`, rôle admin, titre « Journal »), `nav.ts` (entrée admin « Journal » après « Comptes »)

**Interfaces:**
- Consumes: Task 1 routes ; kinds des Tasks 1–3.
- Produces :
  - `eventLabel(kind: string): string` — libellé français pour chaque kind connu (ceux de `users::audit` existants et ceux de ce plan) ; kind inconnu → le kind brut.
  - `groupLabels: Record<string, string>` — Connexions, Comptes, Coffre-fort, Parapheur, Documents, Dépenses, Ventes, Congés, Courriers, Projets.
  - `deviceLabel(ua: string): string` — « Navigateur sur Système » : navigateurs Edge, Chrome, Firefox, Safari (dans cet ordre de test : `Edg/` avant `Chrome/`) ; systèmes Windows, macOS, Android, iPhone/iPad, Linux ; inconnu → « Appareil inconnu ».
- [ ] **Step 1: tests** `journal.test.mjs` : `deviceLabel` d'un UA Chrome Windows → « Chrome sur Windows », Edge Windows → « Edge sur Windows », Safari iPhone → « Safari sur iPhone », Firefox Linux → « Firefox sur Linux », `''` → « Appareil inconnu » ; `eventLabel('login_success')` = « Connexion réussie », `eventLabel('document_deleted')` = « Document supprimé », `eventLabel('quelque_chose')` = `'quelque_chose'` ; chaque kind des Tasks 1–3 a un libellé différent de lui-même.
- [ ] **Step 2:** `npm test` → FAIL (module absent).
- [ ] **Step 3:** `journal.ts` ; `SessionsCard.vue` dans « Mon compte » (carte par session : appareil, IP avec « Réseau du bureau », « Ouverte le … · active il y a … », pastille « Cet appareil » ; boutons « Fermer » et « Fermer toutes les autres » avec confirmation) ; `JournalPage.vue` (filtres personne, type, du/au, recherche ; tableau date, personne, action, détail, IP ; « Plus anciens » / « Plus récents »).
- [ ] **Step 4:** `cd frontend-vue && npm test && npm run build:erp` → pass, ✓ built.
- [ ] **Step 5:** vérifier dans Chromium : deux connexions du compte de test, fermer l'autre depuis « Mon compte » ; l'admin ouvre « Journal », filtre « Connexions » puis une personne ; captures en scratchpad, non commitées.
- [ ] **Step 6:** commit « Mes sessions et page Journal ».
