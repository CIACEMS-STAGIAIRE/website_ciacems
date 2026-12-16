# Restaurer l'ERP depuis une sauvegarde

Ces étapes sont celles qu'exécute le test automatique `restauration_complete`
(`erp-api/tests/sauvegardes.rs`). Ce test restaure une sauvegarde dans une base neuve, puis vérifie que
les comptes, les ventes, les documents et les fichiers sont identiques à l'original.

## Ce qu'il faut avoir

- Le fichier `erp-ciacems-AAAA-MM-JJ-HHMM.tar.age`, téléchargé depuis le dossier **Sauvegardes ERP** du Drive.
- La clé privée `cle-sauvegarde.txt` (voir `docs/sauvegarde-google-drive.md`).
- Les valeurs **d'origine** de `VAULT_KEY` et `PASSWORD_PEPPER`. Sans `PASSWORD_PEPPER`, plus personne ne
  peut se connecter. Sans `VAULT_KEY`, les coffres restent illisibles.
- Les outils `age`, `tar` et `pg_restore`, en version 18 ou plus récente pour lire les sauvegardes de la
  production.

## Étapes

```bash
# 1. Déchiffrer
age -d -i cle-sauvegarde.txt erp-ciacems-AAAA-MM-JJ-HHMM.tar.age > sauvegarde.tar

# 2. Extraire : LISEZMOI.txt, base.dump, documents/
mkdir restauration && tar xf sauvegarde.tar -C restauration && cd restauration
cat LISEZMOI.txt
```

**3. La base.** Pour un essai, restaurez dans une base neuve :

```bash
createdb erp_essai
pg_restore --no-owner --no-privileges --exit-on-error --dbname erp_essai base.dump
```

Pour remplacer la base de production (ERP arrêté, après une copie de l'état actuel) :

```bash
pg_restore --clean --if-exists --no-owner --dbname "$DATABASE_URL" base.dump
```

**4. Les documents.** Copiez le contenu de `documents/` dans le volume des documents du conteneur
backend (`/data/documents`), puis rendez-le à l'utilisateur `erp` :

```bash
cp -a documents/. /data/documents/
chown -R erp:erp /data/documents
```

**5. Les clés.** Remettez dans Dokploy les `VAULT_KEY` et `PASSWORD_PEPPER` d'origine, puis redéployez
le backend.

**6. Sur un serveur neuf** : reconnectez Google Drive depuis la page **Sauvegardes**. Le jeton stocké en
base ne marche qu'avec le `VAULT_KEY` d'origine et l'adresse configurée chez Google.

## Vérification mensuelle conseillée

Une fois par mois, prenez la dernière sauvegarde et faites les étapes 1 à 3 sur un poste du cabinet, dans
une base `erp_essai`. Ensuite :

```bash
psql erp_essai -c "SELECT count(*) FROM users" -c "SELECT count(*) FROM sales_documents" -c "SELECT count(*) FROM documents"
```

Comparez ces nombres avec ceux de l'ERP, et ouvrez deux ou trois fichiers de `documents/`. Effacez ensuite
la base d'essai (`dropdb erp_essai`) et le dossier `restauration` : ils contiennent des données du cabinet
en clair.
