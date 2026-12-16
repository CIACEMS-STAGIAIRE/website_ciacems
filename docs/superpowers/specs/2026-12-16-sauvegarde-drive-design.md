# Sauvegarde automatique de l'ERP vers Google Drive — conception

Date : 2026-12-16 · Statut : validée par le CTO (« Seulement l'ERP, conception validée »).

## Intention

Aujourd'hui, aucune sauvegarde de l'ERP n'existe : pas de sauvegarde programmée sur `db_erp` dans Dokploy, aucune destination. Perdre le serveur (panne, piratage, rançongiciel, fausse manœuvre) ferait tout perdre : comptes, ventes, dépenses, congés, documents, PDF signés, coffre-fort. Le but est qu'une copie complète et récente existe chaque matin **hors du serveur**, sur le Drive du cabinet (itciacems@gmail.com), et qu'on sache la remettre en place.

## Objectifs

- Chaque nuit à 2 h (heure d'Abidjan = UTC), une sauvegarde complète de l'ERP : base `db_erp` + tout le volume des documents (documents, pièces jointes, PDF signés, coffre-fort, certificats de congés).
- Archive **chiffrée avant de quitter le serveur** ; seule la personne qui détient la clé privée de sauvegarde peut la lire. Le serveur ne détient que la clé publique : un attaquant qui prend le serveur ne peut pas lire les anciennes sauvegardes du Drive.
- Envoi dans un dossier « Sauvegardes ERP » du Drive.
- Rétention : 7 sauvegardes quotidiennes, 4 hebdomadaires (la dernière de chaque semaine), 6 mensuelles (la dernière de chaque mois ; plus sûr qu'un jour fixe, qui serait perdu si la sauvegarde de ce jour-là échouait) ; le reste est supprimé du Drive automatiquement.
- Visibilité pour l'administrateur : page « Sauvegardes » (état, liste, bouton « Sauvegarder maintenant », connexion du Drive), lignes au Journal (« Sauvegarde réussie — 412 Mo », « Sauvegarde échouée — motif »), e-mail à l'administrateur en cas d'échec ou si aucune sauvegarde n'a réussi depuis 48 h.
- Procédure de restauration écrite et **testée une fois** avant de déclarer la fonction terminée.

## Non-objectifs

- Le site public (base `db`, médias) : exclu, décision du CTO.
- Restauration en un clic depuis l'interface : la restauration reste une procédure manuelle documentée (elle se fait rarement, et sur un serveur qui peut être neuf).
- Synchronisation fichier par fichier du Drive (type Drive Desktop) : on envoie des archives, pas un miroir.

## Anti-objectifs (ce qui serait un échec même si « ça marche »)

- Une archive en clair sur le Drive (le compte Gmail devient la clé de tout l'ERP).
- Des sauvegardes qui échouent en silence pendant des semaines.
- Des sauvegardes qu'on ne sait pas restaurer.
- Un secret (clé de chiffrement privée, secret OAuth, jeton) dans le code, dans une variable `VITE_*`, dans le journal ou affiché à l'écran.
- Remplir le Drive gratuit (15 Go partagés avec Gmail) au point de bloquer la messagerie du cabinet.

## Contraintes

- Serveur : Axum/Rust `erp-api`, image Alpine qui contient déjà `pg_dump` (postgresql18-client) et `tar`. `reset::backup` produit déjà `base.dump` (format custom) et `documents.tar.gz` (sans `.sauvegardes`) : on le réutilise.
- Un seul conteneur `backend-erp` ; volume `ciacems-erp-documents` monté sur `/data/documents`.
- Accès Google : client OAuth créé par le CTO dans Google Cloud Console, application **publiée en « Production »** (en « Test », les jetons expirent au bout de 7 jours), portée **`drive.file` uniquement** (l'ERP ne voit que les fichiers qu'il a créés).
- Les secrets (identifiant et secret du client OAuth, clé publique de sauvegarde) viennent de l'environnement Dokploy, jamais du code.
- Les clés `VAULT_KEY` et `PASSWORD_PEPPER` ne sont **pas** dans la sauvegarde ; sans elles, coffre-fort et mots de passe sont irrécupérables. La page Sauvegardes le rappelle ; le CTO les range hors du Drive.
- Nouvelle table → classée dans `reset::KEPT` ou `reset::WIPED`.

## Approches envisagées

1. **Dans le serveur ERP (retenue — choix de Claude, validé avec la conception).** Une tâche planifiée dans `erp-api` fabrique l'archive, la chiffre, l'envoie au Drive par son API. + une seule application à déployer, état et alertes dans l'ERP (Journal, e-mail via le SMTP existant, page admin), réutilise `reset::backup`. − du code à écrire pour l'envoi Drive (envoi par morceaux, reprise).
2. **Conteneur séparé avec rclone + cron.** + rclone est éprouvé pour Drive (chiffrement, reprise). − un service de plus dans Dokploy, accès au volume et à la base à redonner, secrets SMTP à dupliquer pour les alertes, aucun état visible dans l'ERP.
3. **Sauvegardes intégrées de Dokploy.** Écartée : elles ne vont que vers un stockage S3, pas vers Google Drive, et ne couvrent pas le volume des documents.

## Comment ça marche (décidé)

### Connexion du Drive (une fois)

- Variables Dokploy : `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, `BACKUP_AGE_RECIPIENT` (clé publique age, `age1…`). Si l'une manque, la sauvegarde est désactivée et la page le dit.
- Page admin « Sauvegardes » → bouton **« Connecter Google Drive »** : redirection vers Google (portée `drive.file` seule — l'adresse du compte se lit par l'API Drive `about` — `access_type=offline`, `prompt=consent`, paramètre `state` aléatoire).
- *Choix de Claude (cookie `SameSite=Strict`) :* au retour de Google, le navigateur n'envoie pas le cookie de session. Google renvoie donc vers une **page de l'interface** (`https://erp.ciacems.net/sauvegardes/google`) ; cette page envoie aussitôt `code` + `state` à l'API par un appel ordinaire (le cookie part, contrôle admin + Origin habituels). Le `state` est enregistré en base, lié à la session qui l'a demandé, à usage unique, valable 10 minutes. Le jeton de rafraîchissement reçu est **chiffré avec la clé du serveur (`VAULT_KEY`)** et stocké en base ; il n'est jamais renvoyé au navigateur. La page affiche ensuite « Drive connecté : itciacems@gmail.com » et un bouton « Déconnecter ». Connexion et déconnexion sont notées au Journal avec l'adresse du compte.
- *Choix de Claude :* tout compte Google est accepté (pas de liste d'adresses autorisées), mais l'adresse est affichée en évidence sur la page et dans le Journal ; changer de compte reste possible sans redéployer.
- `VAULT_KEY` est défini en production. S'il manquait, la sauvegarde serait désactivée (comme pour les trois variables Google/age), sans empêcher le serveur de démarrer.
- *Choix de Claude :* ce parcours dans la page remplace l'idée initiale « jeton collé dans les secrets Dokploy » : personne n'a à copier de jeton, et Google renvoie l'adresse du compte, ce qui évite de connecter le mauvais Drive.

### Clé de sauvegarde

- Chiffrement **age** (crate Rust `age`) vers la clé publique `BACKUP_AGE_RECIPIENT`. Le CTO génère la paire une fois (`age-keygen`), met la publique dans Dokploy et garde la privée **hors du serveur et hors du Drive** (gestionnaire de mots de passe + copie papier sous clé). La procédure est dans le mode d'emploi.

### Une sauvegarde

1. Verrou (verrou consultatif PostgreSQL) : jamais deux sauvegardes en même temps.
2. `pg_dump` (format custom, même appel que `reset::backup`) écrit `base.dump` dans un dossier temporaire privé (la base est petite).
3. *Choix de Claude (place disque inconnue sur le serveur) :* l'archive n'est **pas** préparée en entier sur le disque. Un tar contenant `LISEZMOI.txt` (date, version de l'ERP, taille de la base), `base.dump` et l'arborescence des documents (sans `.sauvegardes`) est produit en flux, chiffré à la volée avec age, et envoyé au fil de l'eau → `erp-ciacems-AAAA-MM-JJ-HHMM.tar.age`. Il faut seulement la place de `base.dump`.
4. Envoi au Drive par **envoi reprenable par morceaux** (resumable upload, taille totale inconnue jusqu'au dernier morceau) dans le dossier « Sauvegardes ERP » (créé par l'ERP au premier envoi). Un morceau qui échoue est renvoyé jusqu'à 3 fois ; si l'envoi échoue malgré tout, la session d'envoi est abandonnée et toute la sauvegarde recommence une fois, puis elle est déclarée échouée.
5. Vérification : la taille annoncée par Drive = la taille locale.
6. Rétention : on liste les fichiers du dossier et on supprime ceux hors de la règle 7/4/6 (la plus récente n'est jamais supprimée). *Choix de Claude :* la règle s'applique **par jour** : pour chaque jour on ne garde que la dernière sauvegarde réussie, qu'elle vienne de la nuit ou du bouton ; les sauvegardes manuelles ne poussent donc pas dehors les quotidiennes et ne s'accumulent pas.
7. Le dossier temporaire est effacé dans tous les cas.
8. Résultat enregistré dans une table `backups` (début, fin, statut, taille, identifiant Drive, message d'erreur, déclencheur : nuit/manuel) + ligne au Journal (`backup_succeeded` / `backup_failed`, groupe « Sauvegardes ») + e-mail si échec.
9. *Choix de Claude :* les e-mails d'alerte vont à **tous les comptes administrateurs actifs** (leurs adresses de l'ERP, via le SMTP existant), pas au Gmail sauvegardé, qui peut lui-même être bloqué par un Drive plein.

### Planification et alertes

- Tâche de fond dans `erp-api` qui se réveille chaque minute et lance la sauvegarde de nuit si aucune n'a été tentée aujourd'hui après 2 h. Un redémarrage du serveur après 2 h rattrape donc la sauvegarde manquée.
- À chaque passage, si la dernière sauvegarde réussie a plus de 48 h, e-mail à l'administrateur (au plus un par jour).
- Bouton « Sauvegarder maintenant » (admin) : lance une sauvegarde en arrière-plan ; refusé avec un message clair si une est déjà en cours.

### Page « Sauvegardes » (admin seulement)

```
Sauvegardes
[●] Drive connecté : itciacems@gmail.com          [Déconnecter]
Dernière sauvegarde réussie : cette nuit à 02:03 — 412 Mo      [Sauvegarder maintenant]
Rappel : sans VAULT_KEY et PASSWORD_PEPPER, le coffre-fort et les mots de passe ne se restaurent pas.

Date              Déclencheur  État       Taille   Conservée jusqu'à
16/12/2026 02:03  Nuit         Réussie    412 Mo   (quotidienne)
15/12/2026 02:02  Nuit         Échouée    —        Drive : quota dépassé
```
- Menu Administration : « Sauvegardes » après « Journal ».
- La DG et les autres rôles : 403 sur toutes les routes.

### Restauration (procédure écrite, `docs/restauration-sauvegarde.md`)

Télécharger le fichier du Drive → `age -d -i cle-privee.txt` → `tar x` → `pg_restore --clean --if-exists` dans une base vide → copier l'arborescence des documents dans le volume → remettre `VAULT_KEY` et `PASSWORD_PEPPER` d'origine → redémarrer → **reconnecter le Drive** depuis la page Sauvegardes si le serveur est neuf. **Restauration d'essai** réalisée une fois en local par Claude sur une sauvegarde réelle produite par le code (avec un Drive de test ou un faux Drive), et une fois par le CTO sur la première vraie sauvegarde de production.

## Laissé au développeur

- Structure exacte des modules, noms internes, format exact du `LISEZMOI.txt`.
- Taille des morceaux d'envoi (multiples de 256 Kio), délais de reprise.
- Comment simuler Google Drive dans les tests (faux serveur HTTP local recommandé, adresse de l'API configurable).
- Le serveur API sert aussi la page `/sauvegardes/google` par l'interface Vue (route ajoutée côté front).
- Mesure de la taille réelle du volume à la première sauvegarde ; si la règle 7/4/6 dépasse ~8 Go, le signaler au CTO plutôt que de changer la règle en silence.
