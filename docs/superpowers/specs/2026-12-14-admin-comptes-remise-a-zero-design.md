# Administration des comptes et remise à zéro — conception

## Intention
Avant le vrai démarrage de l'ERP, l'administrateur doit pouvoir effacer les essais et tenir
les comptes à jour sans passer par la base : modifier un compte (sauf son mot de passe), le
désactiver, ou le supprimer quand il n'a rien laissé qui doive être conservé.

## Décidé avec le CTO
**Page Comptes (admin)**
- Modifier : tout sauf le mot de passe, e-mail compris (nom, e-mail, rôle, poste, service,
  téléphone, contrat, dates, initiales). Un changement d'e-mail ou de rôle ferme les sessions
  ouvertes de la personne.
- Désactiver / réactiver : inchangé.
- Supprimer définitivement :
  - seulement pour un compte sans trace à conserver (parapheur, ordres de dépense, documents) ;
  - sinon le bouton explique pourquoi et propose de désactiver ;
  - confirmation : l'admin retape le nom de la personne et son propre mot de passe ;
  - impossible sur son propre compte et sur le dernier administrateur actif ;
  - chaque suppression est notée dans le journal.

**Remise à zéro (effacer les essais)**
- Pas de bouton dans l'interface : une commande du serveur, lancée depuis le terminal Dokploy.
- Elle sauvegarde d'abord (base et fichiers), puis efface les données métier, garde les comptes
  admin et les paramètres ; une option efface aussi les autres comptes ; une phrase de
  confirmation est exigée.

## Approches considérées
- **Bouton « Vider la base » dans l'ERP** : écarté, un clic d'erreur efface la production.
- **Script SQL fourni à part** : écarté, il dérive du schéma à chaque migration et ne touche pas
  aux fichiers.
- **Retenu : sous-commande du binaire `erp-api`**, comme `create-admin` existante : même code,
  mêmes migrations, testée avec le reste.

## Mes choix (à corriger si besoin)
- Commande : `erp-api remise-a-zero` ; confirmation en tapant `EFFACER LES ESSAIS` ;
  `--comptes` efface aussi les comptes non administrateurs.
- Sauvegarde avant tout effacement : `pg_dump` (client PostgreSQL ajouté à l'image) et archive du
  dossier des documents, dans `<documents_dir>/../sauvegardes/AAAAMMJJ-HHMM/`. Si la sauvegarde
  échoue, rien n'est effacé.
- Effacé : clients, ventes (documents, lignes, paiements, événements), dépenses (ordres, lignes,
  pièces), documents et fichiers, parapheur, courriers, projets, tâches, agenda, congés,
  pointages, rapports d'activité, sessions, jetons, défis de connexion, journal de connexion ;
  tous les compteurs de numérotation repartent à 1.
- Gardé : comptes administrateurs (et les autres sans `--comptes`), paramètres de facturation,
  structures et catégories de dépenses, jours fériés, raccourcis, coffres-forts (ce sont des
  secrets réels, pas des essais). Les soldes de congés repartent de zéro (ajustements effacés).
- Le journal garde une seule ligne après coup : « remise à zéro », avec la date.
- « Trace à conserver » bloquant la suppression d'un compte : demandeur ou signataire au
  parapheur, auteur d'un ordre de dépense, d'un document, d'un courrier ou d'une pièce de vente.
  Le message cite ce qui bloque (ex. « 3 demandes au parapheur, 1 ordre de dépense »).
- Suppression d'un compte sans trace : ses données personnelles (congés, pointages, tâches,
  agenda, coffre, sessions) partent avec lui ; ailleurs l'auteur devient vide.
- Changement d'e-mail : unicité vérifiée (409 si déjà pris) ; l'invitation éventuelle en cours
  est annulée.

## Laissé au constructeur
Mise en page de la fenêtre de modification et de la confirmation de suppression, dans le style
des pages existantes.
