# Lot 6 (partie 1) : congés et pointage géolocalisé — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal :** demandes de congé avec décision unique DG/DT, soldes calculés, calendrier, et pointage accepté
seulement à 50 m du cabinet ou depuis le réseau du bureau.

**Architecture :** deux nouveaux modules Rust (`geo.rs` pur + évolution de `attendance.rs` ; dossier
`modules/leaves/` avec un sous-module pur `days.rs` pour les calculs de jours et de solde), deux migrations,
puis les écrans Vue dans l'ERP existant. Les calculs (distance, jours, solde) sont des fonctions pures
testées unitairement ; les règles de visibilité et de décision sont testées par intégration.

**Tech Stack :** Axum 0.8, sqlx 0.9 (requêtes `&'static str`, `concat!`), PostgreSQL 18, `time`,
Vue 3 + TypeScript (ERP dans `frontend-vue/erp/`).

**Spec :** `docs/superpowers/specs/2026-12-10-lot6-conges-pointage-design.md`

## Global Constraints

- Jours comptés en **dixièmes de jour** (`i32`) dans tout le code : demi-journée = 5, journée = 10,
  acquisition = 22 par mois complet. En base : `NUMERIC(4,1)` converti à la lecture.
- Seuls les jours **du lundi au vendredi** comptent, hors `public_holidays`.
- Acquisition : 2,2 jours par mois complet depuis `max(users.start_date, LEAVE_START_DATE)` ; stagiaires : 0.
- Décideurs : employé/stagiaire/assistante → admin **ou** direction ; admin → direction ; direction →
  personne (accepté d'office, admin informé). Une seule décision clôt la demande. Personne ne décide sa
  propre demande.
- Visibilité : le demandeur + les décideurs de son rôle ; pour une demande de la direction : + admin.
- Cabinet : `OFFICE_LAT=5.394526880723851`, `OFFICE_LON=-3.978074779567175`, `OFFICE_RADIUS_M=50`,
  `GEO_MAX_ACCURACY_M=100`.
- Pointage accepté si IP ∈ `OFFICE_IPS` **ou** position valide ; libre si ni l'un ni l'autre n'est configuré.
- Textes de l'interface et des emails en français ; aucun secret dans `VITE_*` ; aucun identifiant de modèle.
- Tests : `DATABASE_URL=postgres://erp:erp_dev@localhost/erp cargo test` ; `cargo clippy` sans
  avertissement ; `npx vue-tsc --noEmit` et `npm run build:erp` dans `frontend-vue/`.

## Review Focus

1. **Congé à cheval sur un week-end ou un férié** (ven. → lun.) : 2 jours, pas 4 → test `days_skip_weekend_and_holiday` (Task 3).
2. **Deux décideurs qui cliquent en même temps** : la seconde décision échoue (409), une seule trace → test `second_decision_conflicts` (Task 4), via `UPDATE … WHERE status = 'en_attente'`.
3. **Position envoyée sans précision ou avec des valeurs absurdes** (lat 999, précision négative) : 400, pas un pointage accepté → test `invalid_coordinates_rejected` (Task 2).
4. **Demande qui chevauche une autre demande en attente ou acceptée** : 409 → test `overlapping_request_conflicts` (Task 4).
5. **Personne sans date d'entrée** : solde acquis 0 et drapeau `missing_start_date: true`, pas d'erreur 500 → test `balance_without_start_date` (Task 5).

---

### Task 1 : distance et règle de position (pur)

**Files :**
- Create : `erp-api/src/geo.rs` (déclaré `pub mod geo;` dans `src/lib.rs`)
- Modify : `erp-api/src/config.rs` (champs + lecture des variables + config de test ligne ~250)

**Interfaces :**
- Produces :
  - `pub struct OfficeGeo { pub lat: f64, pub lon: f64, pub radius_m: f64, pub max_accuracy_m: f64 }`
  - `Config.office_geo: Option<OfficeGeo>` (présent si `OFFICE_LAT` et `OFFICE_LON` sont définis ; rayon 50 et précision 100 par défaut)
  - `pub fn distance_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64` (haversine, rayon terrestre 6 371 000 m)
  - `pub enum GeoCheck { Ok { distance_m: f64 }, TooFar { distance_m: f64 }, TooImprecise { accuracy_m: f64 }, Invalid }`
  - `pub fn check(office: &OfficeGeo, lat: f64, lon: f64, accuracy_m: f64) -> GeoCheck` — `Invalid` si lat ∉ [-90,90], lon ∉ [-180,180], précision ≤ 0 ou non finie ; puis précision, puis distance.

- [ ] **Step 1 : tests unitaires dans `geo.rs`** : `distance_zero` (même point → < 0,01) ; `distance_known` (cabinet → 5.394977,-3.978075 ≈ 50 m ± 1) ; `check_inside` (30 m, précision 20 → `Ok`) ; `check_too_far` (80 m → `TooFar`) ; `check_imprecise` (précision 150 → `TooImprecise`) ; `check_invalid` (lat 999 → `Invalid`, précision -1 → `Invalid`, NaN → `Invalid`).
- [ ] **Step 2 :** `cargo test geo::` → échec (fonctions absentes).
- [ ] **Step 3 :** écrire `geo.rs` et les champs de `Config` (`OFFICE_RADIUS_M`, `GEO_MAX_ACCURACY_M` analysés comme `f64`, erreur de config si non numériques).
- [ ] **Step 4 :** `cargo test geo::` → PASS.
- [ ] **Step 5 :** commit « Lot 6 : calcul de distance au cabinet ».

### Task 2 : pointage géolocalisé (API + migration)

**Files :**
- Create : `erp-api/migrations/0006_attendance_geo.sql`
- Modify : `erp-api/src/modules/attendance.rs`, `erp-api/src/lib.rs` (route), `erp-api/.env.example`
- Test : `erp-api/tests/lot6.rs` (nouveau ; mêmes aides que `tests/lot5.rs`)

**Interfaces :**
- Consumes : `geo::check`, `Config.office_geo`, `Config.office_ips`.
- Produces :
  - Migration : `attendance` + `method_in TEXT, method_out TEXT` (`CHECK IN ('reseau','position','libre')`), `lat_in, lon_in, accuracy_in, distance_in, lat_out, lon_out, accuracy_out, distance_out DOUBLE PRECISION`.
  - `POST /attendance/check-in` et `/check-out` acceptent un corps JSON **facultatif** `{ "lat": f64, "lon": f64, "accuracy": f64 }`.
  - `fn place_check(state, client, pos: Option<Pos>) -> AppResult<Place>` où `Place { method: &'static str, lat, lon, accuracy, distance: Option<f64> }` remplace `office_check`.
  - `GET /attendance/me` renvoie en plus `"geo_required": bool` (géo configurée) et `"office_network": bool` (l'IP de la requête est dans `OFFICE_IPS`).
  - `GET /attendance/my-ip` (admin seulement) → `{ "ip": "…" }`.
  - `GET /attendance` (vue du jour) renvoie `method_in`, `distance_in`, `accuracy_in` par ligne.
- Messages d'erreur (400), mot pour mot :
  - trop loin : `Vous êtes à {n} m du cabinet : le pointage n'est possible que sur place.` (n arrondi)
  - imprécis : `Position trop imprécise (± {n} m) : activez la localisation précise ou connectez-vous au Wi-Fi du cabinet.`
  - absente : `Autorisez la localisation pour pointer, ou connectez-vous au réseau du cabinet.`
  - invalide : `Position invalide.`

- [ ] **Step 1 : tests d'intégration** (`App::new` avec `office_geo` réglé sur le cabinet, `office_ips = [10.6.0.1]`) :
  `checkin_from_office_network_without_position` (IP 10.6.0.1, sans corps → 200, `method_in = 'reseau'`) ;
  `checkin_near_office` (autre IP, position à 30 m, précision 20 → 200, `method_in = 'position'`, distance ≈ 30) ;
  `checkin_too_far` (position à 500 m → 400, message « à 500 m ») ;
  `checkin_without_position_outside` (autre IP, sans corps → 400 « Autorisez la localisation ») ;
  `invalid_coordinates_rejected` (lat 999 → 400 « Position invalide ») ;
  `checkin_free_when_unconfigured` (ni géo ni IP → 200, `method_in = 'libre'`) ;
  `my_ip_admin_only` (employé → 403 ; admin → l'IP de la requête).
- [ ] **Step 2 :** `cargo test --test lot6` → échec.
- [ ] **Step 3 :** migration, `place_check`, routes, champs de réponse ; `.env.example` documente `OFFICE_LAT`, `OFFICE_LON`, `OFFICE_RADIUS_M`, `GEO_MAX_ACCURACY_M`.
- [ ] **Step 4 :** `cargo test` (tout) → PASS ; `cargo clippy --all-targets` → 0 avertissement.
- [ ] **Step 5 :** commit « Lot 6 : pointage accepté sur place ou depuis le réseau du bureau ».

### Task 3 : calcul des jours et de l'acquisition (pur)

**Files :**
- Create : `erp-api/src/modules/leaves/mod.rs` (vide sauf `pub mod days;` pour l'instant), `erp-api/src/modules/leaves/days.rs`
- Modify : `erp-api/src/modules/mod.rs` (`pub mod leaves;`)

**Interfaces :**
- Produces :
  - `pub fn count_tenths(start: Date, start_pm: bool, end: Date, end_am: bool, holidays: &[Date]) -> i32` — jours ouvrés (lun.–ven., hors fériés) × 10 ; −5 si `start_pm` et le premier jour compte ; −5 si `end_am` et le dernier jour compte ; un seul jour avec `start_pm && end_am` → erreur en amont (voir Task 4), ici renvoie 0.
  - `pub fn accrued_tenths(start: Option<Date>, go_live: Option<Date>, today: Date) -> i32` — 22 × mois complets entre `max(start, go_live)` et `today` ; 0 si l'une des dates manque ou est future. Mois complet : même quantième atteint (31 janv. → 28/29 févr. compte comme un mois).
  - `pub fn format_days(tenths: i32) -> String` — `"2,5 jours"`, `"1 jour"`, `"0,5 jour"`.

- [ ] **Step 1 : tests unitaires** : `days_single_day` (mer. → mer. = 10) ; `days_skip_weekend_and_holiday` (jeu. 6 → mar. 11 août 2026, férié le ven. 7 août : jeu. 6, lun. 10, mar. 11 = 30) ; `days_half_days` (lun. après-midi → mar. matin = 10) ; `days_all_weekend` (sam. → dim. = 0) ; `accrual_three_months` (start 15 janv., go_live 1er janv., today 16 avr. → 66) ; `accrual_month_end` (31 janv. → 28 févr. = 22) ; `accrual_missing_start` (None → 0) ; `format_days_fr` (25 → « 2,5 jours », 10 → « 1 jour », 5 → « 0,5 jour »).
- [ ] **Step 2 :** `cargo test leaves::days` → échec.
- [ ] **Step 3 :** implémenter.
- [ ] **Step 4 :** `cargo test leaves::days` → PASS.
- [ ] **Step 5 :** commit « Lot 6 : calcul des jours de congé et de l'acquisition ».

### Task 4 : demandes de congé (API)

**Files :**
- Create : `erp-api/migrations/0007_leaves.sql`, `erp-api/src/modules/leaves/requests.rs`, `erp-api/src/modules/leaves/rules.rs`
- Modify : `erp-api/src/modules/leaves/mod.rs`, `erp-api/src/lib.rs`, `erp-api/src/config.rs` (`LEAVE_START_DATE: Option<Date>`, format AAAA-MM-JJ)
- Test : `erp-api/tests/lot6.rs`

**Interfaces :**
- Consumes : `days::count_tenths`, `days::format_days`, `mail::Email`, `users::find_by_id`.
- Produces :
  - Migration `0007` : `leave_requests` (colonnes du spec ; `kind CHECK IN ('conge_paye','permission','maladie','sans_solde')`, `status CHECK IN ('en_attente','acceptee','refusee','annulee')`, `days NUMERIC(4,1)`, `start_pm BOOL`, `end_am BOOL`), `leave_events (request_id, actor_id, action CHECK IN ('demande','acceptee','refusee','annulee','declaree'), comment, created_at)`, `leave_adjustments`, `public_holidays (day DATE PRIMARY KEY, label TEXT)` pré-remplie : 2026 et 2027 — 1er janv., lundi de Pâques (06/04/2026, 29/03/2027), 1er mai, Ascension (14/05/2026, 06/05/2027), lundi de Pentecôte (25/05/2026, 17/05/2027), 7 août, 15 août, 1er nov., 15 nov., 25 déc.
  - `rules.rs` : `pub fn deciders(requester: Role) -> &'static [Role]` ; `pub fn can_see(viewer: &CurrentUser, requester_id: Uuid, requester: Role) -> bool` ; `pub fn can_decide(viewer: &CurrentUser, requester_id: Uuid, requester: Role) -> bool`.
  - Routes : `GET /leaves?vue=mes_demandes|a_traiter|toutes&status=` ; `POST /leaves` `{kind, start_date, start_pm, end_date, end_am, reason}` ; `GET /leaves/{id}` (avec événements) ; `POST /leaves/{id}/accept` `{comment?}` ; `POST /leaves/{id}/refuse` `{comment}` (obligatoire) ; `POST /leaves/{id}/cancel`.
  - Réponse d'une demande : `{id, user_id, user_name, kind, start_date, start_pm, end_date, end_am, days (f64), reason, status, decided_by_name, decided_at, decision_comment, created_at, over_balance_tenths?}` (`over_balance_tenths` seulement pour un décideur et un `conge_paye` en attente).
  - Règles : demande de la direction → statut `acceptee` d'office, événement `declaree`, email aux admins ; stagiaire + `conge_paye` → 400 « Les stagiaires n'acquièrent pas de congés payés : choisissez un autre type. » ; `permission` sans motif → 400 ; 0 jour compté → 400 « Aucun jour ouvré dans cette période. » ; chevauchement avec une demande `en_attente`/`acceptee` → 409 ; décision par `UPDATE … WHERE id = $1 AND status = 'en_attente'` (0 ligne → 409 « Cette demande a déjà été traitée. ») ; annulation : en attente, ou acceptée et `start_date > aujourd'hui` (Abidjan) ; sinon 409.
  - Justificatif : `POST /leaves/{id}/attachment` (multipart, PDF ou image, `DOCUMENT_MAX_MB`, par le demandeur tant que la demande n'est pas annulée ; stocké sous `documents_dir/conges/{id}` avec `documents::detect` et `safe_name`) ; `GET /leaves/{id}/attachment` (mêmes droits que la demande, `content_disposition` en pièce jointe). Ajouter la route à l'emplacement Nginx 30 Mo.
  - Une demande invisible pour l'utilisateur renvoie **404** (pas 403), comme le parapheur.
  - Emails : nouvelle demande → décideurs ; décision → demandeur + autres décideurs ; annulation d'une demande acceptée → décideurs. Lien vers `{APP_ORIGIN}/conges`.

- [ ] **Step 1 : tests d'intégration** : `employee_request_reaches_both_deciders` (2 emails) ; `admin_request_visible_to_direction_only` (assistante et autre employé → 404, direction → 200, `a_traiter` de la direction la contient) ; `direction_leave_is_declared` (statut `acceptee`, email à l'admin) ; `one_decision_closes` (direction accepte → admin voit `acceptee` et `decided_by_name`) ; `second_decision_conflicts` (deux refus/acceptations successifs → 409) ; `cannot_decide_own` (admin sur sa propre demande → 403) ; `refuse_requires_comment` (400) ; `overlapping_request_conflicts` (409) ; `trainee_paid_leave_refused` (400) ; `cancel_rules` (en attente → 200 ; acceptée passée → 409) ; `attachment_same_visibility` (l'assistante ne télécharge pas le justificatif d'un employé → 404 ; la direction → 200).
- [ ] **Step 2 :** `cargo test --test lot6` → échecs attendus.
- [ ] **Step 3 :** migration, `rules.rs`, `requests.rs`, routes, emails.
- [ ] **Step 4 :** `cargo test` → PASS ; clippy → 0.
- [ ] **Step 5 :** commit « Lot 6 : demandes de congé, décision unique et visibilité ».

### Task 5 : soldes, ajustements, fériés (API)

**Files :**
- Create : `erp-api/src/modules/leaves/balances.rs`, `erp-api/src/modules/leaves/holidays.rs`
- Modify : `erp-api/src/modules/leaves/mod.rs`, `erp-api/src/lib.rs`
- Test : `erp-api/tests/lot6.rs`

**Interfaces :**
- Consumes : `days::accrued_tenths`, `Config.leave_start_date`, `rules::can_see`.
- Produces :
  - `pub async fn balance_of(pool: &PgPool, user_id: Uuid, cfg: &Config) -> AppResult<Balance>` ; `Balance { accrued: i32, adjustments: i32, taken: i32, pending: i32, balance: i32, missing_start_date: bool }` (dixièmes ; sérialisé en jours `f64`). `taken` = `conge_paye` acceptés ; `pending` = `conge_paye` en attente (affiché, non déduit).
  - Routes : `GET /leaves/balance` (le mien) ; `GET /leaves/balances` (décideurs : comptes actifs hors stagiaires, filtrés par `can_see` — un admin voit tout le monde sauf les autres admins ; la direction voit tout le monde) ; `GET /leaves/adjustments?user_id=` ; `POST /leaves/adjustments` `{user_id, days (f64, multiple de 0,5, |x| ≤ 60), reason}` (décideurs, `can_decide` sur la personne ; jamais pour soi-même).
  - `GET /holidays?year=` (tous) ; `POST /holidays` `{day, label}` et `DELETE /holidays/{day}` (admin).
  - `over_balance_tenths` de Task 4 calculé avec `balance_of`.

- [ ] **Step 1 : tests** : `balance_accrual_and_taken` (start 1er sept. 2026, `LEAVE_START_DATE` 1er sept. 2026, « aujourd'hui » injecté → acquis, puis congé accepté de 2 jours → solde − 20) — injecter la date via un champ `Config.today_override: Option<Date>` réservé aux tests ; `balance_without_start_date` (`missing_start_date: true`, acquis 0) ; `adjustment_changes_balance` (+5,5 → +55) ; `adjustment_not_for_self` (403) ; `adjustment_half_steps_only` (1,3 → 400) ; `holidays_admin_only` (employé → 403) ; `over_balance_flag` (demande de 5 j avec solde 2 j → `over_balance_tenths = 30` pour le décideur, absent pour le demandeur).
- [ ] **Step 2 :** échec ; **Step 3 :** implémenter ; **Step 4 :** `cargo test` + clippy → PASS / 0.
- [ ] **Step 5 :** commit « Lot 6 : soldes, ajustements et jours fériés ».

### Task 6 : congés dans les pointages et le tableau de bord (API)

**Files :**
- Modify : `erp-api/src/modules/attendance.rs` (vue du jour), `erp-api/src/modules/dashboard.rs`
- Create : route `GET /leaves/calendar?month=AAAA-MM` dans `erp-api/src/modules/leaves/requests.rs`
- Test : `erp-api/tests/lot6.rs`

**Interfaces :**
- Produces :
  - Vue du jour des pointages : chaque ligne gagne `leave_kind: Option<String>` (congé `acceptee` couvrant le jour, visible selon `can_see`) ; une personne en congé n'est plus comptée absente.
  - Tableau de bord : `leaves_to_decide` (demandes `en_attente` que je peux décider) ; `absent` exclut les personnes en congé.
  - Calendrier : `[{user_id, user_name, items: [{id, kind, status, start_date, start_pm, end_date, end_am}]}]`, demandes `acceptee` et `en_attente` du mois, filtrées par `can_see` ; décideurs seulement (403 sinon).

- [ ] **Step 1 : tests** : `attendance_shows_leave` ; `dashboard_counts_to_decide` ; `calendar_hides_admin_leave_from_admin_peers` (un second compte admin ne voit pas le congé du DT ; la direction si) ; `calendar_forbidden_for_employee`.
- [ ] **Step 2–4 :** échec → implémenter → `cargo test` + clippy.
- [ ] **Step 5 :** commit « Lot 6 : congés visibles dans les pointages, le tableau de bord et le calendrier ».

### Task 7 : pointage géolocalisé (interface)

**Files :**
- Create : `frontend-vue/erp/src/geo.ts`
- Modify : `frontend-vue/erp/src/views/modules/AttendancePage.vue`, `frontend-vue/deploy/erp/default.conf.template` (`Permissions-Policy … geolocation=(self) …`), `frontend-vue/erp/src/types.ts`

**Interfaces :**
- Produces : `export async function currentPosition(): Promise<{ lat: number; lon: number; accuracy: number } | null>` (`enableHighAccuracy: true`, `timeout: 15000`, `maximumAge: 0` ; `null` si refusé, indisponible ou délai dépassé).
- Comportement : si `office_network` → pointer sans position ; sinon si `geo_required` → afficher « Localisation en cours… », obtenir la position, l'envoyer ; afficher tel quel le message d'erreur de l'API ; si la permission est refusée, afficher l'aide « Autorisez la localisation pour erp.ciacems.net dans les réglages du navigateur ». Pour les décideurs, la vue du jour affiche « Réseau du bureau » ou « À 23 m (± 15 m) ». Écran admin : encadré « IP vue par le serveur : … » (appel `/attendance/my-ip`) dans la page Pointages.
- [ ] **Step 1 :** implémenter ; **Step 2 :** `npx vue-tsc --noEmit` et `npm run build:erp` → OK.
- [ ] **Step 3 :** vérification navigateur (Playwright, géolocalisation simulée : `context.grantPermissions(['geolocation'])`, `setGeolocation` à 30 m puis à 500 m) : arrivée acceptée puis refus « à 500 m » affiché. Captures desktop et mobile.
- [ ] **Step 4 :** commit « Lot 6 : écran de pointage avec localisation ».

### Task 8 : écrans des congés (interface)

**Files :**
- Create : `frontend-vue/erp/src/views/modules/LeavesPage.vue` (mes congés + demande), `LeaveDecisions.vue` (à traiter + historique, accepter/refuser), `LeaveCalendar.vue`, `LeaveBalances.vue` (soldes + ajustements + fériés pour l'admin)
- Modify : `router.ts` (`/conges`, `/conges/demandes`, `/conges/calendrier`, `/conges/soldes`), `nav.ts` (« Congés » pour tous ; « Demandes de congé », « Calendrier », « Soldes » pour admin et direction), `labels.ts` (`leaveKind`, `leaveStatus`), `types.ts`, `HomeDG.vue` et `DirectionHome.vue` (lien « N congé(s) à traiter » sous la salutation quand `leaves_to_decide` > 0)

**Interfaces :**
- Consumes : routes des Tasks 4 à 6 ; `Icon.vue` (ajouter l'icône `calendar` si absente).
- Libellés : types « Congé payé », « Permission exceptionnelle », « Maladie », « Absence sans solde » ; statuts « En attente », « Acceptée », « Refusée », « Annulée », « Déclarée » (événement).
- Formulaire : dates de début/fin, cases « à partir de l'après-midi » / « jusqu'au midi », aperçu du nombre de jours (même règle que l'API, recalculée par l'API à l'envoi), motif (obligatoire pour une permission), justificatif facultatif (maladie, permission) envoyé après création avec `uploadForm`, alerte si le solde est dépassé.
- [ ] **Step 1 :** implémenter ; **Step 2 :** `vue-tsc` + `build:erp` → OK.
- [ ] **Step 3 :** parcours Playwright : employé demande 3 jours → la direction accepte → l'admin voit « Acceptée par … » ; l'admin demande → l'assistante ne voit rien, la direction voit ; captures (mes congés, demandes, calendrier, soldes, mobile).
- [ ] **Step 4 :** commit « Lot 6 : écrans des congés ».

### Task 9 : documentation et mise en service

**Files :**
- Modify : `erp-api/README.md` (section Congés et Pointage, tableau des droits), `erp-api/.env.example`, `docker-compose.yml` (variables `OFFICE_*`, `GEO_MAX_ACCURACY_M`, `LEAVE_START_DATE`), `.env.compose.example`

- [ ] **Step 1 :** documentation ; **Step 2 :** suite complète (`cargo test`, clippy, `vue-tsc`, `build:erp`, `npm test`) → tout vert.
- [ ] **Step 3 :** commit, push de la branche ; fusion dans `develop` **après accord du DT** (redéploie l'ERP).
- [ ] **Step 4 :** après fusion, ajouter dans Dokploy (`backend-erp`) : `OFFICE_LAT`, `OFFICE_LON`, `OFFICE_RADIUS_M=50`, `GEO_MAX_ACCURACY_M=100`, `LEAVE_START_DATE` (date donnée par le DT), puis redéployer.
