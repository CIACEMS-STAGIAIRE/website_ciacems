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
  fait), et encodeur PWG Raster (`ipp::raster`). Testé contre une imprimante simulée : `cargo test -p ipp`.
- `pdfpage/` : impression des PDF sur une imprimante qui ne les lit pas (la HP DeskJet 4200 du
  bureau n'accepte que des pages en images). Chaque page est rendue par **Pdfium** (le moteur PDF
  de Chrome) sur une feuille A4 à 300 dpi — mise à l'échelle sans déformation, centrée, tournée si
  paysage — puis envoyée en un seul travail PWG Raster, exemplaires assemblés, en gris pour le noir
  et blanc. Une imprimante qui lit le PDF le reçoit tel quel. 200 pages au plus par impression.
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

### Pdfium

Binaires de [bblanchon/pdfium-binaries](https://github.com/bblanchon/pdfium-binaries), version figée
`chromium/8179` (celle que vise `pdfium-render` 0.9.7), empreinte SHA-256 vérifiée par le workflow.
Licence BSD ; le fichier `LICENSE` de Pdfium est livré avec l'installateur (`pdfium/LICENSE`), à côté de
`pdfium/pdfium.dll` (ressources déclarées dans `src-tauri/tauri.windows.conf.json`). Pour changer de
version : changer le tag et les deux empreintes dans le workflow, et la fonctionnalité `pdfium_XXXX` de
`pdfpage/Cargo.toml`.

En local, les tests du rendu cherchent `libpdfium.so` dans `pdfium/lib` (ignoré par git) ou dans
`PDFIUM_DIR` :

```bash
curl -fsSL -o pdfium.tgz https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F8179/pdfium-linux-x64.tgz
echo "b4766a6bf2856efbcc6c3cc7d6ae9022bdc6bb36ddc1acdd92d1f1873f773f4b  pdfium.tgz" | sha256sum -c -
mkdir -p pdfium && tar -xzf pdfium.tgz -C pdfium && rm pdfium.tgz
```

```bash
cargo test                      # eSCL, IPP, rendu Pdfium, règles de navigation
npx @tauri-apps/cli@2 dev       # lance l'application
```
