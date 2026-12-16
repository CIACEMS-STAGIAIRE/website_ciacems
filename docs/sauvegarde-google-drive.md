# Sauvegarde de l'ERP sur Google Drive : mise en service

Chaque nuit, à partir de 2 h (heure d'Abidjan), l'ERP envoie une archive chiffrée dans le dossier
**Sauvegardes ERP** du Drive du cabinet. L'archive contient la base `db_erp` et le volume des documents.
Elle est conservée selon cette règle : une par jour sur 7 jours, une par semaine sur 4 semaines, une par
mois sur 6 mois. La plus récente n'est jamais effacée.

Pour la mettre en service, il faut faire une seule fois les quatre étapes ci-dessous (compter 20 minutes).

## 1. Google Cloud : autoriser l'ERP à écrire dans le Drive

Connectez-vous à <https://console.cloud.google.com> avec le compte du cabinet (`itciacems@gmail.com`).

1. **Projet** : en haut de la page, ouvrez le sélecteur de projet, cliquez sur **Nouveau projet**, nommez-le
   « ERP CIACEMS Sauvegarde », puis sélectionnez-le.
2. **API** : allez dans **API et services → Bibliothèque**, cherchez « Google Drive API » et cliquez sur **Activer**.
3. **Écran de consentement** (**Google Auth Platform**) :
   - Type d'utilisateur : **Externe**.
   - Nom de l'application : « ERP CIACEMS ». Adresses d'assistance et du développeur : celles du cabinet.
   - **Accès aux données → Ajouter des champs d'application** : cochez seulement
     `https://www.googleapis.com/auth/drive.file`. Ce champ donne accès aux seuls fichiers créés par l'ERP,
     jamais au reste du Drive.
   - **Audience → Publier l'application** pour la passer **En production**. En mode « Test », Google retire
     l'accès au bout de 7 jours et les sauvegardes s'arrêteraient. Comme le champ `drive.file` n'est pas
     sensible, aucune validation par Google n'est demandée.
4. **Identifiants** : allez dans **Clients → Créer un client** et choisissez le type **Application Web**.
   - Origine JavaScript autorisée : `https://erp.ciacems.net`
   - URI de redirection autorisé : `https://erp.ciacems.net/sauvegardes/google` (exactement)
   - Cliquez sur **Créer**, puis **téléchargez le JSON tout de suite** : le secret n'est affiché qu'une fois.
     Rangez ce fichier avec les autres secrets du cabinet. Ne l'envoyez par aucune messagerie.

## 2. La clé de chiffrement (sur un poste du cabinet, pas sur le serveur)

L'archive est chiffrée avec [age](https://age-encryption.org). Le serveur n'a que la clé **publique** :
il peut chiffrer, mais il ne peut pas relire. Une personne qui accède au Drive ne peut donc rien lire non plus.

```bash
age-keygen -o cle-sauvegarde.txt
```

La commande affiche `Public key: age1…` : c'est la clé publique. Le fichier `cle-sauvegarde.txt` contient
la clé **privée**, celle qui permet de restaurer :

- gardez-en deux copies hors du serveur et **hors du Drive** (par exemple une clé USB dans le coffre du
  cabinet et le gestionnaire de mots de passe de la direction) ;
- si elle est perdue, plus aucune sauvegarde ne peut être relue.

Avec age 1.3 ou plus récent, `age-keygen -pq` crée une clé post-quantique (elle commence par
`age1pq1…`). L'ERP accepte les deux sortes de clé.

## 3. Variables dans Dokploy (application backend)

Dans **Environment**, ajoutez ces trois variables, puis redéployez :

| Variable | Valeur |
|---|---|
| `GOOGLE_CLIENT_ID` | `client_id` du JSON téléchargé |
| `GOOGLE_CLIENT_SECRET` | `client_secret` du JSON téléchargé |
| `BACKUP_AGE_RECIPIENT` | la clé publique `age1…` |

`VAULT_KEY` doit déjà être défini. Il sert aussi à sceller le jeton Google stocké en base.

S'il manque une de ces variables, l'ERP démarre normalement, mais la page **Sauvegardes** affiche la liste
des variables manquantes et aucune sauvegarde n'est lancée.

## 4. Connecter le Drive et vérifier

1. Dans l'ERP, connectez-vous en administrateur et ouvrez **Sauvegardes**, puis cliquez sur **Connecter Google Drive**.
2. Choisissez le compte `itciacems@gmail.com` et acceptez. Google affiche peut-être « Google n'a pas validé
   cette application » : cliquez sur **Paramètres avancés → Accéder à ERP CIACEMS**. C'est normal pour
   une application interne.
3. De retour sur la page, le bandeau indique « Drive connecté : itciacems@gmail.com ».
4. Cliquez sur **Sauvegarder maintenant**. Au bout de quelques minutes, la ligne passe à **Réussie**, et
   le fichier `erp-ciacems-AAAA-MM-JJ-HHMM.tar.age` apparaît dans le dossier **Sauvegardes ERP** du Drive.
5. Faites tout de suite un essai de restauration (`docs/restauration-sauvegarde.md`), sur un poste et non
   sur le serveur de production.

## Ce que l'ERP surveille

- **Échec d'une sauvegarde** (Drive injoignable, accès retiré, disque plein…) : la raison est affichée sur
  la page et notée dans le Journal, et un e-mail part vers tous les administrateurs actifs.
- **Aucune sauvegarde réussie depuis 48 h** : e-mail aux administrateurs, une fois par jour au plus.
- **Accès Google retiré** (mot de passe du compte changé, accès révoqué dans le compte Google) : le message
  devient « Accès au Drive refusé : reconnectez Google Drive. ». Il suffit de cliquer à nouveau sur
  **Connecter Google Drive**.
- **Espace** : au-delà de 8 Go occupés par les sauvegardes, la page affiche un avertissement, car le Drive
  gratuit (15 Go) est partagé avec Gmail.
