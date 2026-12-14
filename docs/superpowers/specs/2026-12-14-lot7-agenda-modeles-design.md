# Lot 7 : agenda du DG et documents à partir de modèles

## 1. Agenda du DG

Un seul agenda : celui de la direction générale.

| | Direction (DG) | Assistante | Administrateur (CTO) | Autres |
|---|---|---|---|---|
| Créer, modifier, supprimer | oui | oui | non | non |
| Voir le détail | oui | oui, sauf rendez-vous « privés » | non : créneaux « Occupé » seulement | non |
| Lien d'abonnement (iCal) | oui, le sien | non | non | non |

Rendez-vous : titre, début et fin (ou journée entière), lieu, type (rendez-vous, réunion,
déplacement, autre), participants (texte libre), notes, « privé ». Heure d'Abidjan (UTC, pas
d'heure d'été). Un chevauchement est signalé à l'enregistrement, sans être bloquant.
Création et modifications sont tracées (auteur, heure).

**Abonnement en lecture** : le DG obtient un lien secret (`/api/agenda/feed/<jeton>.ics`) à
ajouter une fois dans Google Agenda, Outlook ou l'agenda de l'iPhone. Les rendez-vous des
90 derniers jours et de l'année à venir y apparaissent, en lecture seule. Le jeton n'est
stocké que haché ; le DG peut le régénérer (l'ancien lien cesse de fonctionner).

**Écrans** : page Agenda (semaine, avec navigation et « Aujourd'hui »), formulaire de
rendez-vous ; « Aujourd'hui » sur l'accueil du DG et sur le bureau de l'assistante ; l'icône
calendrier de la barre du haut ouvre l'agenda.

## 2. Nouveau document (modèles CIACEMS)

Modèles : **lettre officielle**, **attestation de travail**, **attestation de stage**,
**ordre de mission**. Préparés par l'assistante ou la direction (et l'administrateur).

- Formulaire propre à chaque modèle ; les attestations et l'ordre de mission se pré-remplissent
  depuis la fiche du personnel (nom, fonction, contrat, dates), tout reste modifiable.
- Aperçu PDF à tout moment. Brouillon modifiable ; **validé** : il reçoit son numéro dans le
  registre du courrier départ et ne change plus.
  Numéros : `001/2026/CIACEMS/DG` (lettres), `…/DG/ATT` (attestations), `…/DG/OM` (ordres de mission).
- PDF A4 sur papier à en-tête CIACEMS (logo, raison sociale, RCCM, identité légale en pied de
  page, tirés des paramètres de facturation), signature : le gérant (par défaut).
- **Envoyer au parapheur** : le document validé part à la signature du DG dans le parapheur
  existant ; la copie signée y est disponible.
- Registre : liste des documents produits, recherche, filtres par modèle et par année.

## 3. Scanner et Imprimer — étude

- **Imprimer** : un navigateur imprime déjà sur l'imprimante du poste (HP DeskJet comprise) via
  la boîte d'impression du système ; les PDF de l'ERP s'ouvrent et s'impriment ainsi. Rien à
  installer.
- **Scanner** : un navigateur n'a pas accès aux scanners. Il faut une application installée sur
  le poste de l'assistante. Piste : encapsuler l'ERP dans **Tauri** (l'interface Vue reste la
  même ; Rust côté poste) et piloter le scanner :
  - HP DeskJet en Wi-Fi : protocole **eSCL** (AirScan) sur le réseau local, sans pilote ;
  - en USB sous Windows : **WIA**.
  Le document scanné est ensuite déposé dans Documents. À confirmer : modèle exact de
  l'imprimante, branchement (Wi-Fi ou USB) et système du poste (Windows ?).
  GPUI n'est pas adapté : il faudrait réécrire toute l'interface.
- En attendant : numériser avec l'appareil photo du téléphone, directement dans Documents.

## 4. Décisions prises pendant la réalisation

- Journée entière : l'API parle du dernier jour inclus (saisi comme tel) ; la base garde le minuit suivant, et le
  flux iCal l'écrit ainsi (`DTEND;VALUE=DATE`, exclusif, comme le veut la norme).
- L'assistante peut valider un document (le numéro est celui du registre de départ, qu'elle tient) ; la signature
  reste au DG, dans le parapheur.
- Les attestations s'écrivent au nom de la société (« La société CIACEMS …, représentée par … atteste … ») :
  formule neutre, sans « Je soussigné(e) ».
- Aperçu : le PDF s'ouvre dans un nouvel onglet (comme les factures), pas dans la page : l'API interdit d'être
  intégrée dans un cadre.
- nginx : les PDF des ventes et des documents passent par la règle des fichiers (`object-src 'self'`), comme les
  documents et le parapheur, pour que le lecteur PDF du navigateur s'ouvre.
