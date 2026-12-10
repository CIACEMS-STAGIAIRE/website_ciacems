# Lot 6 (partie 1) : congés et absences, pointage géolocalisé

Statut : proposition, à valider par le directeur technique.
La facturation et les devis (partie 2 du lot 6) feront l'objet d'une conception séparée.

## Pourquoi

Aujourd'hui, une demande de congé passe par le directeur technique, qui fait aussi office de décideur
quand le directeur général n'est pas au bureau. Il n'y a ni trace écrite, ni solde connu, ni lien avec
les pointages : une absence accordée ressemble à une absence tout court.

Pour le pointage, le contrôle actuel (IP du bureau, `OFFICE_IPS`) est vide en production : on peut
pointer de n'importe où. La direction veut qu'on ne puisse pointer qu'au cabinet.

## Objectifs

- Une demande de congé en ligne, reçue par les décideurs, acceptée ou refusée par l'un d'eux.
- Un solde par personne, calculé et traçable.
- Un calendrier de l'équipe pour les décideurs, et les congés accordés visibles dans les pointages.
- Un pointage accepté seulement au cabinet : position à moins de 50 m, ou réseau du bureau.

## Hors périmètre

- Les jours supplémentaires d'ancienneté ou de maternité calculés automatiquement : ils passent par un
  ajustement manuel motivé.
- La paie et les retenues sur salaire.
- Une application mobile : tout passe par le navigateur du téléphone.

## À éviter absolument (échecs même si « ça marche »)

- Un collaborateur qui voit la demande de congé d'un autre (sauf les décideurs, voir plus bas).
- Une personne présente au cabinet refusée au pointage par un GPS imprécis (cas des PC fixes).
- Un solde faux ou inexplicable : chaque jour gagné ou retiré doit pouvoir être expliqué.

## Qui décide, qui voit (décidé par le DT)

Rôles existants : `admin` (le directeur technique), `direction` (le directeur général), `assistante`,
`employe`, `stagiaire`.

| Demandeur | Reçoivent et peuvent décider | Peuvent voir la demande |
|-----------|------------------------------|-------------------------|
| assistante, employé, stagiaire | admin **et** direction | le demandeur, admin, direction |
| admin (DT) | direction seulement | le demandeur, direction |
| direction (DG) | voir « Questions ouvertes » | voir « Questions ouvertes » |

- **L'accord d'un seul décideur suffit.** La première décision (accord ou refus) clôt la demande ; l'autre
  décideur voit qui a décidé et quand.
- Personne ne décide de sa propre demande.
- En dessous des décideurs, chacun ne voit que ses propres demandes et son propre solde.

## Approches étudiées

**Solde des congés.**
- **A. Solde calculé + ajustements (retenu).** Acquisition calculée à partir de la date d'entrée, moins les
  congés payés acceptés, plus/moins des ajustements motivés saisis par un décideur. Traçable, sans tâche
  planifiée.
- B. Grand livre mensuel alimenté par une tâche automatique : lisible, mais un mois manqué fausse tout, et
  l'ERP n'a pas de planificateur.
- C. Solde saisi à la main chaque année : simple, mais ne règle pas le problème.

**Vérification du pointage.**
- **A. Position à moins de 50 m OU réseau du bureau (retenu).** Le téléphone prouve sa position ; un poste
  du bureau prouve qu'il est sur la box du cabinet.
- B. Position obligatoire pour tous : les PC fixes (localisés par IP, parfois à des kilomètres) seraient
  refusés.
- C. Position ET réseau du bureau : le plus sûr, mais refuse un téléphone en 4G au cabinet.

## Conception : congés

### Types de demande

| Type | Retire du solde | Remarque |
|------|-----------------|----------|
| `conge_paye` | oui | Seul type limité par le solde. |
| `permission` | non | Événement familial (mariage, naissance, décès). Motif obligatoire. |
| `maladie` | non | Justificatif possible (fichier). |
| `sans_solde` | non | |

Les stagiaires n'acquièrent pas de congés payés : ils peuvent demander les trois autres types.

### Calcul du solde (choix du rédacteur, à corriger si besoin)

- **Acquisition** : 2,2 jours par mois complet de service (Code du travail ivoirien), à partir de la plus
  tardive de ces deux dates : date d'entrée (`users.start_date`) et date de mise en service du module
  (`LEAVE_START_DATE`, variable d'environnement). Sans date d'entrée : pas d'acquisition, et la fiche le
  signale à l'administrateur.
- **Solde d'ouverture** : ce que chacun avait avant la mise en service est saisi une fois comme ajustement
  (« Solde au 1er janvier 2027 »). On évite ainsi d'acquérir des années de congés jamais tracés.
- **Consommation** : jours de congé payé des demandes acceptées. Les jours comptés excluent les jours non
  travaillés (voir « Questions ouvertes » pour le samedi) et les jours fériés.
- **Ajustements** : nombre de jours (positif ou négatif, au demi-jour), motif obligatoire, auteur, date.
  Exemples : ancienneté, report, correction.
- **Solde = acquis + ajustements − consommés.** L'écran montre le détail des trois.
- **Dépassement** : une demande qui dépasse le solde est acceptée en saisie, mais le décideur voit en
  rouge « dépasse le solde de N jours » avant de décider.

### Demi-journées et jours fériés

- Une demande a une date de début, une date de fin, et peut commencer l'après-midi ou finir le midi
  (demi-journée). Le nombre de jours est calculé par l'API, jamais envoyé par le navigateur.
- Table `public_holidays (day, label)` gérée par l'administrateur. Les fériés fixes ivoiriens sont
  pré-remplis pour l'année en cours et la suivante ; les fêtes religieuses à date variable (Tabaski,
  fin du Ramadan, Maouloud…) sont ajoutées par l'administrateur quand elles sont annoncées.

### Cycle de vie d'une demande

`en_attente` → `acceptee` | `refusee` (commentaire obligatoire en cas de refus) | `annulee`.

- Le demandeur peut annuler une demande en attente, ou une demande acceptée qui n'a pas encore commencé
  (les décideurs en sont informés par email ; les jours reviennent au solde).
- Une demande ne peut pas chevaucher une autre demande en attente ou acceptée de la même personne.
- Chaque étape est journalisée (`leave_events` : qui, quoi, quand, commentaire), comme le parapheur.

### Emails

- Nouvelle demande : aux décideurs concernés (selon le tableau plus haut).
- Décision : au demandeur ; copie à l'autre décideur pour information.
- Annulation d'une demande acceptée : aux décideurs.

### Écrans

- **Mes congés** (tous) : solde avec son détail, bouton « Demander », historique de mes demandes.
- **Demandes** (décideurs) : à traiter en premier, puis l'historique filtrable. Accepter / refuser.
- **Calendrier de l'équipe** (décideurs) : vue mois, une ligne par personne, congés acceptés et demandes
  en attente (hachurées). Les congés du DT n'y apparaissent que pour la direction.
- **Soldes** (décideurs) : tableau de tous les soldes, saisie des ajustements.
- **Fériés** (administrateur) : liste et ajout.
- Accueil du DG et tableau de bord : compteur « congés à traiter ».

### Lien avec les pointages

Dans l'écran Pointages, un jour couvert par un congé accepté s'affiche « En congé » (ou « Permission »,
« Maladie ») au lieu de « Absent », et n'est pas compté dans les absents du tableau de bord.

## Conception : pointage géolocalisé

### Règle

Un pointage (arrivée ou départ) est accepté si **l'une** de ces conditions est vraie :

1. **Réseau du bureau** : l'IP vue par l'API figure dans `OFFICE_IPS` ;
2. **Position** : le navigateur envoie une position à **50 m au plus** du cabinet
   (`OFFICE_LAT=5.394526880723851`, `OFFICE_LON=-3.978074779567175`, `OFFICE_RADIUS_M=50`), avec une
   précision annoncée d'au plus `GEO_MAX_ACCURACY_M` (100 m par défaut).

Si ni `OFFICE_IPS` ni la position du cabinet ne sont configurées, le pointage reste libre (comportement
actuel, utile en local).

### Détails

- L'API calcule elle-même la distance (formule de haversine) ; le navigateur n'envoie que latitude,
  longitude et précision.
- Le pointage enregistre la méthode (`reseau` ou `position`), la distance et la précision, à l'arrivée et
  au départ. Visible par les décideurs dans l'écran Pointages.
- Message clair en cas de refus : « Vous êtes à 240 m du cabinet » ou « Position trop imprécise
  (± 300 m) : activez la localisation précise ou connectez-vous au Wi-Fi du cabinet ».
- Le navigateur demande l'autorisation de localisation ; refusée hors du réseau du bureau, le pointage
  est impossible et l'écran explique comment l'autoriser.
- Nginx : `Permissions-Policy` passe de `geolocation=()` à `geolocation=(self)`. La géolocalisation
  n'est disponible qu'en HTTPS (ou sur `localhost`).
- Écran « Réglages du pointage » (administrateur) : affiche l'IP publique vue par le serveur, pour
  remplir `OFFICE_IPS` depuis un poste du cabinet.

### Limite assumée

La position vient de l'appareil : une personne équipée peut la falsifier. C'est un garde-fou contre le
pointage de chez soi, pas une preuve. La trace (méthode, distance, IP) permet de repérer les anomalies.

## Données (nouvelle migration `0006`)

- `leave_requests` : id, user_id, kind, start_date, start_half (bool), end_date, end_half (bool), days
  (numeric 4,1, calculé), reason, status, decided_by, decided_at, decision_comment, attachment (optionnel,
  fichier comme les documents), created_at, updated_at.
- `leave_events` : request_id, actor_id, action, comment, created_at.
- `leave_adjustments` : id, user_id, days (numeric 4,1), reason, created_by, created_at.
- `public_holidays` : day (clé), label.
- `attendance` : ajout de method_in/out, distance_in/out, accuracy_in/out, lat_in/lon_in/lat_out/lon_out.

## Questions ouvertes (réponse du DT nécessaire)

1. **Congés du DG** : qui les reçoit ? Proposition : le DG déclare ses congés sans validation, et le DT
   les voit (pour savoir qui décide en son absence).
2. **Samedi** : le Code du travail compte les congés en jours *ouvrables* (lundi à samedi). Si le cabinet
   ne travaille pas le samedi, compte-t-on quand même le samedi dans un congé (une semaine = 6 jours), ou
   seulement les jours travaillés (une semaine = 5 jours) ? Proposition : jours travaillés, lundi à vendredi.

## Laissé au développeur

Le découpage des écrans en composants, le format exact des réponses de l'API, les noms des routes, le
style du calendrier dans la charte existante, et les tests (unitaires pour le calcul des jours et la
distance ; intégration pour la visibilité et la décision unique).
