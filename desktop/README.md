# CIACEMS ERP — application de bureau

Une fenêtre Windows ouverte sur `https://erp.ciacems.net`, qui ajoute ce qu'un navigateur
ne peut pas faire : **numériser** depuis l'imprimante du bureau (page *Scanner* de l'ERP) et
**imprimer** directement, sans fenêtre Windows (boutons *Imprimer* des documents, factures et
lettres ; page *Imprimer* pour l'état des encres et les fichiers du poste).
Un navigateur refuse qu'un site en HTTPS parle à une adresse du réseau local ; l'application
fait ce relais, et rien d'autre.

## Installer (poste de l'assistante, Windows 10 ou 11)

1. Sur GitHub, onglet **Actions**, workflow **Application de bureau** : ouvrir la dernière
   exécution réussie et télécharger l'artifact `ciacems-erp-windows` (un `.zip`).
2. Extraire et lancer `CIACEMS ERP_x.y.z_x64-setup.exe`. L'installateur n'est pas signé :
   Windows SmartScreen affiche « Windows a protégé votre ordinateur » → *Informations
   complémentaires* → *Exécuter quand même*. Installation pour l'utilisateur courant,
   sans droits administrateur.
3. Ouvrir **CIACEMS ERP** depuis le menu Démarrer, se connecter comme d'habitude, puis
   aller dans *Scanner* ou *Imprimer*. L'adresse de l'imprimante est préremplie
   (`192.168.1.4`) ; elle se change sur ces pages et reste mémorisée sur le poste.

L'adresse doit rester fixe : réserver `192.168.1.4` pour l'imprimante dans le routeur (bail
DHCP réservé). Le nom Bonjour de l'imprimante (`HPxxxxxxxxxxxx.local`) est aussi accepté.

## Fonctionnement

- `escl/` : client eSCL (AirScan / Mopria) — vitre ou chargeur, couleur ou gris, résolution
  proposée par l'imprimante. Les pages arrivent en JPEG et sont assemblées en un PDF à la
  taille réelle. Testé contre une imprimante simulée : `cargo test -p escl`.
- `ipp/` : client IPP (le protocole d'AirPrint et Mopria, port 631) — état, encres, et envoi
  d'un PDF ou d'un JPEG (copies, couleur ou noir et blanc, recto verso si l'imprimante le
  fait). Si l'imprimante n'accepte pas le PDF directement, l'ERP le dit et renvoie à Ctrl+P.
  Testé contre une imprimante simulée : `cargo test -p ipp`.
- `src-tauri/` : l'application (Tauri 2). Les pages numérisées restent en mémoire dans
  l'application jusqu'à l'envoi ; la page *Scanner* les affiche, puis envoie le PDF à
  `/api/documents` avec la session de l'utilisateur, comme un dépôt ordinaire.

## Sécurité

- La fenêtre ne navigue que sur `https://erp.ciacems.net` ; les autres liens sont bloqués.
- Seules les commandes du scanner et de l'imprimante sont exposées, et seulement à ce site (capacité
  `capabilities/erp-scanner.json`) ; les fenêtres secondaires (PDF ouverts) n'y ont pas accès.
- Les clients eSCL et IPP n'acceptent que des adresses du réseau local (10/8, 172.16/12, 192.168/16,
  169.254/16, noms en `.local`) ; le scanner ne quitte jamais l'adresse saisie.
- Aucun secret dans l'application : l'authentification reste celle de l'ERP.

## Développement

Sous Linux, il faut les bibliothèques de WebKitGTK (`libwebkit2gtk-4.1-dev`, `libgtk-3-dev`,
`librsvg2-dev`). L'installateur Windows est construit par `.github/workflows/bureau.yml`.

```bash
cargo test                      # clients eSCL et IPP, règles de navigation
npx @tauri-apps/cli@2 dev       # lance l'application
```
