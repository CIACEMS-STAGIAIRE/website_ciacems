# Visibilité des documents — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** tout le monde dépose des documents, avec 4 visibilités : privé, personnes choisies, direction et assistante, toute l'équipe.

**Architecture:** migration `0013` (valeurs `prive`/`personnes` + table `document_shares`) ; dans `erp-api/src/modules/documents.rs`, une seule condition SQL de visibilité (macro) réutilisée par la liste, la fiche, le fichier, la modification et la suppression ; un composant Vue `VisibilityPicker` partagé par Documents et Scanner.

**Tech Stack:** Axum + sqlx (PostgreSQL), Vue 3 + TypeScript.

**Spec:** `docs/superpowers/specs/2026-12-16-visibilite-documents-design.md`

## Global Constraints

- `AppError::BadRequest` → 422, `Forbidden` → 403, `NotFound` → 404 ; corps `{"error": "<message>"}`.
- Requêtes SQL littérales (macros `concat!` permises, pas de `format!`).
- Pas de `cargo fmt` global ; rustfmt seulement avec `--config skip_children=true` sur un fichier neuf.
- Valeurs : `prive`, `personnes`, `direction`, `equipe`. `signatures.rs` garde ses 2 valeurs (`VISIBILITIES` actuel renommé ou dupliqué, sans changer le parapheur).
- Un document invisible pour quelqu'un répond 404 (jamais 403) : on ne révèle pas son existence.
- Libellés : « Privé », « Personnes choisies », « Direction et assistante », « Toute l'équipe » ; pastilles « Privé », « N personne(s) », « Direction », « Équipe ».

## Review Focus

1. **Accès direct par l'URL** (`/api/documents/{id}` et `/api/documents/{id}/file`) à un document privé d'un autre, par l'administrateur : 404. Test `prive_invisible_meme_pour_l_admin` (Task 1).
2. **Une personne retirée de la liste** perd l'accès au fichier aussitôt. Test `retirer_une_personne` (Task 1).
3. **Modification par quelqu'un qui voit mais n'est pas l'auteur** d'un document « Personnes choisies » : 403 ; l'admin/DG/assistante modifient « Équipe » et « Direction ». Test `qui_modifie` (Task 1).
4. **Personnes choisies vide, compte inconnu ou désactivé** : 422 et rien n'est enregistré (ni ligne, ni fichier). Test `personnes_choisies_valides` (Task 1).
5. **Compteur du tableau de bord** : un document privé déposé par un employé n'apparaît pas dans « documents de la semaine ». Test `compteur_sans_les_prives` (Task 1).

---

### Task 1: Visibilité côté serveur

**Files:**
- Create: `erp-api/migrations/0013_visibilite_documents.sql`
- Modify: `erp-api/src/modules/documents.rs`, `erp-api/src/modules/signatures.rs` (constante), `erp-api/src/lib.rs`
- Test: `erp-api/tests/documents.rs` (nouveau)

**Interfaces:**
- Produces:
  - Migration : `ALTER TABLE documents` — remplacer la contrainte de `visibility` par `IN ('prive','personnes','direction','equipe')` (trouver le nom réel de la contrainte dans 0003) ; `CREATE TABLE document_shares (document_id UUID REFERENCES documents(id) ON DELETE CASCADE, user_id UUID REFERENCES users(id) ON DELETE CASCADE, PRIMARY KEY (document_id, user_id))` ; index sur `user_id`. Ajouter `document_shares` à `reset::WIPED` (le test `chaque_table_est_classee` l'exige).
  - Condition de visibilité, paramètres `$me` (uuid) et `$office` (bool) :
    `(d.visibility = 'equipe' OR (d.visibility = 'direction' AND $office) OR d.uploaded_by = $me OR (d.visibility = 'personnes' AND EXISTS (SELECT 1 FROM document_shares s WHERE s.document_id = d.id AND s.user_id = $me)))`
  - Réponse document : champs ajoutés `is_mine: bool`, `can_edit: bool`, `shared_with: [{ "id", "full_name" }]` (vide sauf `personnes`).
    `can_edit` = auteur, ou (`office` et visibilité `equipe`/`direction`).
  - Champ `shared_with` accepté à l'envoi : en multipart, des parties `shared_with` répétées (un uuid chacune) ; en JSON (`PUT`), un tableau.
  - `GET /api/documents/destinataires` → `{"people": [{"id","full_name","job_title"}]}` : comptes actifs sauf soi-même, tout compte connecté.
  - `GET /api/documents?mine=true` : seulement ses propres dépôts.

- [ ] **Step 1: tests** dans `tests/documents.rs` (admin, DG, assistante, deux employés A et B, un stagiaire ; dépôt multipart avec un petit PDF) :
  - `depot_ouvert_a_tous` : l'employé A dépose sans `visibility` → 201, document `prive` ; l'admin dépose sans `visibility` → `equipe`.
  - `prive_invisible_meme_pour_l_admin` : document privé de A → absent de la liste de B, de l'admin, du DG ; `GET /api/documents/{id}` et `/file` → 404 pour eux ; A le voit avec `is_mine: true`, `can_edit: true`.
  - `personnes_choisies` : A partage à B → B le voit (liste, fiche, fichier) avec `can_edit: false` ; le stagiaire et l'admin non (404) ; `shared_with` = `[{id de B, "Test Personne"}]`.
  - `retirer_une_personne` : A remplace la liste par le stagiaire (`PUT`) → B reçoit 404 sur `/file`, le stagiaire 200 ; A passe en `prive` → `document_shares` vide.
  - `personnes_choisies_valides` : `personnes` sans personne → 422 « Choisissez au moins une personne. » ; uuid inconnu ou compte désactivé → 422 « Personne introuvable ou désactivée. » ; 51 personnes → 422 « 50 personnes au plus. » ; après chaque refus de dépôt, aucune ligne `documents` ni fichier en plus.
  - `qui_modifie` : B (choisi) modifie le document de A → 403 ; l'assistante modifie un document `equipe` d'un employé → 204 et un `direction` → 204 ; l'assistante sur un `prive` d'un employé → 404 ; un employé sur un `equipe` de l'assistante → 403.
  - `direction_inchangee` : document `direction` déposé par l'assistante → visible par admin, DG, assistante ; 404 pour les employés.
  - `suppression_admin_seulement_si_visible` : l'admin supprime un `equipe` → 204 ; un `prive` d'employé → 404 ; un employé supprime le sien → 403 (archiver reste possible : `PUT` avec `is_archived: true` → 204).
  - `filtre_mes_documents` : `?mine=true` ne renvoie que ses dépôts.
  - `destinataires` : un stagiaire obtient la liste des comptes actifs sans lui-même ni les comptes désactivés.
  - `compteur_sans_les_prives` : un document privé et un « personnes » de la semaine ne comptent pas dans `recent_count`, un `equipe` et un `direction` comptent.
- [ ] **Step 2:** `cargo test --test documents` → FAIL (403 au dépôt d'un employé).
- [ ] **Step 3:** implémenter : migration ; constante `DOC_VISIBILITIES` (4 valeurs) dans `documents.rs`, `signatures.rs` garde la sienne ; `upload` sans `require_roles`, défaut selon le rôle ; `shared_with` validé dans `clean` (dédoublonné, auteur retiré, comptes actifs, 1 à 50 si `personnes`, ignoré sinon) ; insertion du document et des partages dans une transaction, fichier supprimé si elle échoue ; macro `visible_to!()` pour la condition, utilisée par `list`, `visible` (fiche/fichier) ; `update` : charger via `visible`, puis 403 si pas `can_edit`, remplacer les partages dans la même transaction que l'`UPDATE` ; `delete` : admin + `visible` ; `recent_count` : `visibility IN ('equipe','direction')` ; route `destinataires` déclarée avant `/documents/{id}`.
- [ ] **Step 4:** `cargo test --test documents` → PASS ; `cargo test` complet (dont `remise_a_zero::chaque_table_est_classee`, lot3, lot5) → PASS ; clippy propre.
- [ ] **Step 5:** commit « Documents : dépôt ouvert à tous et quatre visibilités ».

### Task 2: Interface

**Files:**
- Create: `frontend-vue/erp/src/components/VisibilityPicker.vue`, `frontend-vue/erp/src/visibility.ts`, `frontend-vue/tests/visibility.test.mjs`
- Modify: `frontend-vue/erp/src/types.ts`, `frontend-vue/erp/src/views/modules/DocumentsPage.vue`, `frontend-vue/erp/src/views/modules/ScannerPage.vue`

**Interfaces:**
- Consumes: Task 1 (champs `is_mine`, `can_edit`, `shared_with`, route `destinataires`, `?mine=true`).
- Produces:
  - `visibility.ts` : `type Visibility = 'prive' | 'personnes' | 'direction' | 'equipe'` ; `visibilityLabels` ; `badge(v: Visibility, shared: number): string` (« Privé », « 1 personne », « 3 personnes », « Direction », « Équipe ») ; `defaultVisibility(role: Role): Visibility`.
  - `VisibilityPicker.vue` : `v-model:visibility` et `v-model:shared` (`string[]`) ; 4 boutons radio ; si `personnes`, liste à cocher des destinataires (chargée une fois), recherche par nom, compteur « N sélectionnée(s) ».

- [ ] **Step 1: tests** `visibility.test.mjs` : `badge('prive',0)` = « Privé », `badge('personnes',1)` = « 1 personne », `badge('personnes',3)` = « 3 personnes », `badge('direction',0)` = « Direction », `badge('equipe',0)` = « Équipe » ; `defaultVisibility('employe')` = `prive`, `('stagiaire')` = `prive`, `('assistante')` = `equipe`.
- [ ] **Step 2:** `npm test` → FAIL (module absent).
- [ ] **Step 3:** `visibility.ts`, puis le composant ; `DocumentsPage.vue` : bouton « Déposer un document » pour tous, onglet « Archives » pour tous, filtre « Mes documents », pastille de visibilité sur chaque ligne (cadenas pour privé), boutons de modification seulement si `can_edit`, formulaires de dépôt et de modification avec `VisibilityPicker` (multipart : une partie `shared_with` par personne) ; `ScannerPage.vue` : même composant ; `types.ts` mis à jour.
- [ ] **Step 4:** `cd frontend-vue && npm test && npm run build:erp` → pass, ✓ built.
- [ ] **Step 5:** vérifier dans Chromium (API locale et vite) : un employé dépose un document privé puis le partage à une collègue ; la collègue le voit, pas le DG ; l'assistante dépose « Direction et assistante » ; captures en scratchpad, non commitées.
- [ ] **Step 6:** commit « Documents : choix de la visibilité et personnes choisies ».
