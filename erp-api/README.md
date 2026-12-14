# erp-api — API de l'ERP interne CIACEMS

Backend Rust (Axum + PostgreSQL) de `erp.ciacems.net`. Le frontend est dans
`../frontend-vue/erp` (application Vue séparée du site public, même dépôt).

## Développement

```bash
cp .env.example .env            # puis compléter
set -a && . ./.env && set +a
cargo run -- create-admin --email vous@ciacems.net --name "Votre Nom"   # affiche le lien d'invitation
cargo run                        # API sur 127.0.0.1:8080, migrations appliquées au démarrage
cd ../frontend-vue && npm run dev:erp   # ERP sur http://localhost:5174, /api relayé vers l'API
```

Avec `MAIL_TRANSPORT=log`, les emails (codes de connexion, liens) s'affichent dans les logs de l'API.

Tests (créent une base temporaire par test ; l'utilisateur PostgreSQL doit avoir CREATEDB) :

```bash
DATABASE_URL=postgres://erp:erp_dev@localhost/erp cargo test
```

## En local avec Docker Compose

Le fichier `docker-compose.yml` à la racine du dépôt lance PostgreSQL 18, l'API et l'interface. Pas besoin de Rust, de Node
ni de PostgreSQL sur la machine ; pas de Redis non plus : l'API n'en a pas besoin.

```bash
cp .env.compose.example .env     # remplir PASSWORD_PEPPER et VAULT_KEY (openssl rand -base64 32)
docker compose up -d --build
docker compose exec erp-api erp-api create-admin --email vous@ciacems.net --name "Votre Nom"
```

Ouvrir http://localhost:8081. Les emails (lien d'invitation, codes de connexion) s'affichent dans
`docker compose logs -f erp-api`. Les données restent dans les volumes `db-data` et `documents`
(`docker compose down -v` les efface).

## Authentification

Pas d'inscription : seul l'administrateur crée les comptes (page « Comptes » ou `create-admin`).
La personne reçoit un lien d'invitation (72 h, usage unique) pour choisir son mot de passe.

Connexion en deux étapes : email + mot de passe, puis code à 6 chiffres envoyé par email
(10 min, 5 essais, 3 renvois espacés de 60 s).

| Protection | Règle |
| --- | --- |
| Par compte | 3 tentatives par minute, quelle que soit l'IP |
| Par IP | 3 échecs par minute, 30 par heure (les connexions réussies ne comptent pas : le bureau partage une IP publique) |
| Verrouillage | après 5 échecs : 15 min, puis 30 min, 1 h… jusqu'à 24 h ; email d'alerte à la personne |
| Code email | 10 vérifications par minute et par IP |
| Mot de passe oublié | 5 / 15 min par IP, 3 / heure par compte, réponse identique que le compte existe ou non |
| Lien de réinitialisation | 30 min, usage unique, ferme toutes les sessions |
| Toute l'API | 300 requêtes par minute et par IP |

Mots de passe : Argon2id (+ poivre `PASSWORD_PEPPER`), 12 caractères minimum, liste de mots de passe courants refusée.
Sessions : cookie `__Host-` HttpOnly, Secure, SameSite=Strict ; seul le hash du jeton est stocké ;
expiration après 2 h d'inactivité et 12 h au maximum. Toute écriture doit venir de `APP_ORIGIN`.
Chaque événement de sécurité est journalisé dans la table `auth_events`.

## Modules (lots 2 à 7)

| Module | Qui y accède |
|---|---|
| Tableau de bord (`/dashboard`) | administrateur, direction |
| Projets et tâches | direction : tout ; chef de projet : son projet ; les autres : les projets où une tâche leur est assignée (ils peuvent en changer le statut) |
| Clients | administrateur, direction, assistante |
| Ventes (`/ventes`) : devis, factures, avoirs | préparation, devis, paiements, référence FNE : administrateur, direction, assistante ; émission des factures et avoirs : direction seule ; paramètres de facturation : administrateur, direction |
| Agenda du DG (`/agenda`) | création, modification : direction, assistante (sauf les rendez-vous « privés » du DG, qu'elle voit « Occupé (privé) ») ; administrateur : créneaux « Occupé » seulement ; lien d'abonnement iCal : direction |
| Nouveau document (`/modeles`) : lettre, attestations, ordre de mission | administrateur, direction, assistante |
| Scanner (`/scanner`) et Imprimer (`/imprimer`), interface seulement | administrateur, direction, assistante, depuis l'application de bureau `desktop/` ; le scan est rangé dans Documents par l'envoi habituel ; l'impression part de la session de l'utilisateur (documents, factures, lettres qu'il peut déjà ouvrir) |
| Notifications (cloche, `/notifications`) | chacun les siennes, calculées à chaque appel : à signer, congés à traiter, rapports à lire ou à revoir, tâches en retard, retours du parapheur, congés décidés, prochain rendez-vous |
| Personnel | lecture : administrateur, direction, assistante ; modification de la fiche et du rôle : administrateur |
| Pointages | chacun pointe pour soi, au cabinet (réseau du bureau ou position à moins de 50 m) ; la vue de l'équipe est réservée à la direction et à l'assistante |
| Congés (`/conges`) | chacun demande les siens ; décision, calendrier et soldes : administrateur et direction (voir ci-dessous) ; l'assistante ne voit que les siens |
| Rapports d'activité | chacun rédige le sien (un par semaine, lundi → dimanche) ; la direction lit, valide ou renvoie avec un commentaire obligatoire |
| Documents | dépôt, modification, archivage : administrateur, direction, assistante ; lecture : tous, sauf les documents « direction » ; suppression définitive : administrateur |
| Mes applications (`/espace`) | chacun ses raccourcis, avec le logo de chaque site (récupéré par le serveur, jamais sur une adresse interne) ; écran prévu pour la direction et l'administrateur |
| Coffre-fort (`/coffre`) | direction et administrateur, chacun le sien ; personne d'autre ne peut le lire, pas même l'administrateur |
| Parapheur (`/parapheur`) | soumission : administrateur, direction, assistante ; décision (signer, refuser) : le seul signataire désigné, membre de la direction ou administrateur |

### Pointage

Un pointage (arrivée ou départ) est accepté :
- depuis le **réseau du cabinet** : l'IP vue par le serveur est dans `OFFICE_IPS` (méthode « réseau ») ;
- sinon avec la **position du téléphone** : à moins de `OFFICE_RADIUS_M` (50 m) du point
  `OFFICE_LAT` / `OFFICE_LON`, mesurée à ± `GEO_MAX_ACCURACY_M` (100 m) près (méthode « position »).
  La distance et la précision sont enregistrées et visibles par la direction (« À 23 m (± 15 m) »).
- Ni `OFFICE_IPS` ni position configurés : pointage libre (développement).

L'administrateur voit sur l'écran Pointages l'IP publique vue par le serveur : depuis un poste du cabinet,
c'est la valeur à mettre dans `OFFICE_IPS`. La géolocalisation du navigateur exige HTTPS.
`WORKDAY_START` fixe l'heure d'arrivée attendue (heure d'Abidjan) au-delà de laquelle un pointage compte
comme un retard. Une personne en congé accepté apparaît « En congé » au lieu d'« Absent ».

### Congés

| Demandeur | Qui décide (un seul accord suffit) | Qui voit la demande |
|---|---|---|
| Employé, stagiaire, assistante | administrateur **ou** direction | le demandeur, administrateur, direction |
| Administrateur (DT) | direction | le demandeur, direction |
| Direction (DG) | personne : l'absence est **déclarée**, acceptée d'office | le DG, administrateur (prévenu par email) |

- Types : congé payé, permission exceptionnelle (motif obligatoire), maladie, absence sans solde. Justificatif
  facultatif (PDF ou image) pour la maladie et la permission, stocké dans `DOCUMENTS_DIR/conges/`.
- Décompte en jours ouvrés : lundi → vendredi, jours fériés exclus (table `public_holidays`, tenue par
  l'administrateur dans Congés → Soldes ; les fêtes religieuses à date variable sont à saisir chaque année),
  demi-journées possibles au premier et au dernier jour.
- Solde (congés payés) = 2,2 jours par mois complet depuis la plus tardive de la date d'embauche et
  `LEAVE_START_DATE`, + ajustements, − congés payés acceptés. Les stagiaires n'en acquièrent pas.
  Une demande peut dépasser le solde : celui qui décide en est averti.
- Ajustement (report, rattrapage des droits antérieurs) : par un décideur, sur le solde d'une personne qu'il voit,
  jamais le sien ; par demi-journée, motif obligatoire, tracé.
- Refus : commentaire obligatoire. Annulation par le demandeur tant que la demande est en attente, ou acceptée
  et pas encore commencée. Chaque étape est dans `leave_events` et notifiée par email.

Rapports : brouillon → remis → validé, ou « à revoir » (retour au rédacteur, qui corrige puis remet).
Un rapport remis ou validé n'est plus modifiable par son auteur.

Documents : les fichiers sont stockés hors de la base, dans `DOCUMENTS_DIR` (nom = identifiant, jamais le nom
d'origine), avec leur empreinte SHA-256. Taille maximale `DOCUMENT_MAX_MB` (25 Mo par défaut). Types acceptés :
PDF, images (PNG, JPEG, WebP), Word, Excel, PowerPoint, OpenDocument, ZIP, texte et CSV ; le type est vérifié sur
le contenu réel du fichier, pas seulement sur l'extension. Seuls PDF et images s'ouvrent dans le navigateur, le
reste est toujours téléchargé.

### Ventes

- Brouillon (modifiable, sans numéro) → émis : numéro `DEV-` / `FAC-` / `AV-AAAA-0001`, suite continue par sorte
  et par année, sans trou ; le client et l'en-tête de l'entreprise sont copiés dans la pièce, qui ne change plus.
- Montants en francs CFA entiers, quantités au centième, TVA par ligne (18 %, 9 %, exonéré), tous les calculs
  faits par le serveur. Un devis émis se transforme en facture ; une facture émise ne s'annule que par un avoir
  (au plus ce qui reste de la facture). Paiements partiels, historique de chaque pièce (`sales_events`).
- PDF A4 généré par le serveur (`GET /sales/{id}/pdf`), en-tête et pied de page tirés des paramètres de facturation.
- Facture normalisée électronique (FNE) : pas encore connectée à la DGI ; la référence se saisit à la main sur
  chaque facture ou avoir émis. La connexion par API sera une étape suivante.

### Agenda du DG

- Un seul agenda, celui de la direction générale, à l'heure d'Abidjan (UTC). Rendez-vous, réunions, déplacements ;
  journée entière (`all_day`, dernier jour inclus) ; chevauchements signalés à l'enregistrement, sans blocage.
- Abonnement en lecture pour le téléphone du DG : `POST /agenda/feed` donne un lien secret
  `/api/agenda/feed/<jeton>.ics` (90 jours passés, un an à venir). Seul le haché du jeton est gardé ; en créer un
  nouveau désactive l'ancien.

### Nouveau document (modèles)

- Lettre officielle, attestation de travail, attestation de stage, ordre de mission ; les attestations et l'ordre
  de mission se pré-remplissent depuis la fiche du personnel.
- Brouillon modifiable → validé : numéro du registre de départ `001/AAAA/CIACEMS/DG` (lettres), `…/DG/ATT`
  (attestations), `…/DG/OM` (ordres de mission) ; l'en-tête de l'entreprise est copié, le document ne change plus.
- PDF A4 sur papier à en-tête (`GET /letters/{id}/pdf`), signé par le gérant par défaut ;
  `POST /letters/{id}/parapheur` l'envoie à la signature du DG dans le parapheur.

### Coffre-fort

- Une clé de données aléatoire (256 bits) chiffre chaque élément (XChaCha20-Poly1305, lié à son
  propriétaire et à son identifiant). Titre, identifiant, mot de passe, adresse et notes sont tous chiffrés.
- Cette clé n'est jamais stockée en clair : elle est chiffrée par une clé dérivée de la **phrase secrète**
  (Argon2id, 64 Mio) et, à part, par une clé dérivée de la **clé de secours** remise à la création.
  Les deux dérivations utilisent aussi `VAULT_KEY` : une copie de la base seule ne permet pas d'attaquer le coffre.
- Ouverture : phrase secrète + code PIN, une fois par session. Le coffre se referme après
  `VAULT_IDLE_MINUTES` sans activité ; le PIN seul le rouvre alors (la clé est gardée en mémoire, chiffrée
  par le PIN, et oubliée à la déconnexion ou au redémarrage de l'API).
- 3 PIN faux : la phrase secrète est redemandée. 5 phrases (ou clés de secours) fausses : coffre bloqué
  15 min, puis 30 min, 1 h… et email d'alerte. Création, changements, affichages de mots de passe et
  erreurs sont dans le journal (`auth_events`, visibles par le propriétaire).
- Phrase secrète et clé de secours perdues : le contenu est irrécupérable ; le propriétaire peut seulement
  effacer son coffre (mot de passe du compte + « EFFACER »).
- Fichiers joints (scan de carte, contrat, certificat…) : chiffrés avec la même clé, par blocs de 64 Kio
  (XChaCha20-Poly1305, nonce = préfixe aléatoire + numéro de bloc + drapeau « dernier bloc » : un fichier tronqué,
  réordonné ou modifié ne se déchiffre pas). Nom, type, taille et empreinte sont chiffrés aussi. Stockés dans
  `DOCUMENTS_DIR/vault/<utilisateur>/`, toujours téléchargés (jamais affichés par le navigateur), au plus
  20 par élément et 500 Mo par coffre ; chaque téléchargement est journalisé.

### Parapheur

- L'assistante (ou la direction) soumet un **PDF** à un signataire ; le PDF est vérifié à l'envoi
  (lisible, non chiffré). Le signataire est prévenu par email (`[Urgent]` si coché).
- Le signataire lit, puis signe (mot de passe du compte redemandé, 5 essais / 15 min ; plusieurs documents à la fois
  possible) ou refuse avec un motif obligatoire. Le demandeur reçoit la décision par email et peut envoyer une
  nouvelle version après un refus, ou retirer sa demande.
- Copie signée = le PDF d'origine **inchangé**, suivi d'une mise à jour incrémentale : un pied de page
  « Signé électroniquement par … » sur chaque page et une page de certificat (signataire, fonction, date et heure,
  IP, empreinte SHA-256 du document soumis, demandeur). Les N premiers octets de la copie signée sont donc le
  fichier d'origine : son empreinte se vérifie. La copie est classée automatiquement dans Documents (référence
  `P-AAAA-NNNN`).
- C'est une **signature électronique simple** avec piste d'audit (`signature_events` : qui, quand, IP, empreinte),
  pas une signature qualifiée avec certificat d'une autorité de certification.

## Déploiement (Dokploy)

1. Base PostgreSQL dédiée (service Dokploy) → `DATABASE_URL`.
2. Application `erp-api` : `erp-api/Dockerfile`, nom de service réseau `erp-api`, port 8080, **non exposée publiquement**.
   Variables : voir `.env.example`, avec `COOKIE_SECURE=true`, `APP_ORIGIN=https://erp.ciacems.net`,
   `MAIL_TRANSPORT=smtp`, SMTP Hostinger (`smtp.hostinger.com`, 465, `SMTP_TLS=implicit`),
   `PASSWORD_PEPPER` long et aléatoire (à ne jamais changer), `TRUSTED_PROXY_HOPS=2` (Traefik puis Nginx),
   `OFFICE_IPS` = IP publique de la box du bureau ; `OFFICE_LAT` / `OFFICE_LON` = position du cabinet,
   `OFFICE_RADIUS_M=50`, `GEO_MAX_ACCURACY_M=100` ; `LEAVE_START_DATE` = date de mise en service des congés.
   `VAULT_KEY` = `openssl rand -base64 32`, gardé aussi hors du serveur : perdu ou changé, plus aucun coffre ne s'ouvre.
   **Volume persistant** monté sur `/data/documents` (Dokploy → Advanced → Volumes), à inclure dans les
   sauvegardes avec la base : sans lui, les documents disparaissent à chaque redéploiement.
3. Application `erp-web` : `frontend-vue/Dockerfile.erp`, domaine `erp.ciacems.net` (HTTPS Traefik).
   `ERP_API_UPSTREAM` vaut `http://erp-api:8080` par défaut. Nginx accepte 30 Mo sur `/api/documents` (et les justificatifs de congé)
   (64 Ko ailleurs) : à relever en même temps que `DOCUMENT_MAX_MB`.
4. Premier compte : `docker exec -it <conteneur erp-api> erp-api create-admin --email … --name "…"`.

`MAIL_FROM` doit être une adresse de la boîte Hostinger utilisée (sinon l'envoi est refusé).
Vérifiez SPF, DKIM et DMARC du domaine pour que les codes n'arrivent pas en indésirables.
