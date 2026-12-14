# Impression des PDF sur la HP du bureau (application de bureau) — conception

## Pourquoi

L'application de bureau imprime en envoyant le document à l'imprimante (IPP). La HP DeskJet Ink
Advantage 4200 du bureau n'accepte pas le PDF. Elle annonce, relevé sur le poste de l'assistante le 14/12/2026 :

- `document-format-supported` : `application/vnd.hp-PCL, image/jpeg, application/PCLm, image/urf, image/pwg-raster, application/octet-stream` ;
- `pwg-raster-document-type-supported` : `sgray_8, srgb_8, …` ; `pwg-raster-document-resolution-supported` : `300x300, 600x600` ;
- `pwg-raster-document-sheet-back` : `rotated` ; `sides-supported` : `one-sided` ; `media-ready` : `iso_a4_210x297mm` ;
- `print-color-mode-supported` : `auto, auto-monochrome, monochrome` (pas `color`) ;
- `marker-levels` : `-2, -2` (niveaux non communiqués) ;
- `multiple-document-jobs-supported` : `False`.

Aujourd'hui, un PDF (documents, factures, lettres de l'ERP) est refusé avec « Cette imprimante n'accepte pas ce
document directement ». Le but : que l'assistante imprime un PDF de l'ERP en un clic, sans pilote Windows.

## Buts

1. Un PDF s'imprime sur une imprimante qui ne lit pas le PDF mais accepte `image/pwg-raster` : chaque page est
   rendue en image à 300 dpi et le tout part en **un seul travail** PWG Raster.
2. Plusieurs exemplaires sortent **assemblés** (1-2-3, 1-2-3).
3. Noir et blanc → pages en gris (`sgray_8`) ; couleur → `srgb_8`.
4. La couleur est demandée avec le mot que l'imprimante connaît : `color` s'il est annoncé, sinon `auto`.
5. Des niveaux d'encre négatifs s'affichent « niveau non communiqué » au lieu de « ? ».

## Non-buts

- Lire les niveaux d'encre sur la page « Niveaux d'encre estimés » de la HP (plus tard, si demandé).
- URF, PCLm, PCL : PWG Raster suffit pour cette imprimante.
- Recto verso (la HP ne le fait pas ; l'option reste masquée comme aujourd'hui).
- Toute modification du site de l'ERP autre que l'affichage des encres.

## Anti-buts (échec même si « ça marche »)

- Une page imprimée rognée, déformée ou décalée par rapport au PDF.
- Une imprimante qui lit le PDF se voit envoyer des images (plus lent, moins net) : le PDF part tel quel quand il est accepté.
- Le poste de l'assistante bloqué ou l'application qui plante sur un gros PDF.

## Approches envisagées

- **A. Rendu dans la fenêtre de l'ERP (pdf.js), encodage PWG dans l'application.** Rien à installer en plus,
  mais +1 Mo pour le site et un rendu difficile à tester automatiquement.
- **B. Rendu dans l'application avec Pdfium (moteur PDF de Chrome) — retenue par le CTO.** Tout se teste en
  intégration continue ; le site ne change pas ; l'installateur grossit d'environ 5 Mo.

## Conception (B)

### Choix du format

Dans `print` (crate `ipp`) : PDF accepté par l'imprimante → envoi tel quel (inchangé) ; sinon
`image/pwg-raster` accepté → conversion ; sinon refus actuel. JPEG : inchangé.

### Rendu (nouveau crate `desktop/pdfpage`)

- `pdfium-render` (0.9.x), lié **dynamiquement** à la bibliothèque Pdfium (`pdfium.dll` sous Windows,
  `libpdfium.so` pour les tests Linux), chargée depuis un chemin donné (le dossier des ressources de l'application).
- Chaque page est rendue sur une feuille **A4 à 300 dpi (2480 × 3508 px)**, fond blanc : la page est mise à
  l'échelle pour tenir dans la feuille en gardant ses proportions, centrée. Une page paysage est tournée d'un
  quart de tour pour remplir la feuille portrait.
- Rendu page par page, encodé au fil de l'eau, pour ne garder qu'une page en mémoire.
- Limite : 200 pages par impression (au-delà : message en français invitant à imprimer en plusieurs fois).

### Encodage PWG Raster (module `ipp::raster`)

- Format PWG 5102.4 : en-tête de flux `RaS2`, puis pour chaque page un en-tête de 1796 octets
  (dimensions, 300 dpi, `sgray_8` ou `srgb_8`, A4, `MediaType` vide, `TotalPageCount`) et les lignes
  compressées (répétition de lignes + PackBits par pixel, comme le définit PWG 5102.4).
- Exemplaires : les pages sont répétées dans le flux (assemblées) et `copies` vaut 1.
- Tests : en-tête octet par octet sur des valeurs connues, et un décodeur de référence dans les tests qui
  relit le flux et retrouve exactement les pixels.

### Envoi

`Print-Job` avec `document-format = image/pwg-raster`, `print-color-mode` choisi selon le point 4.
Le corps est envoyé en une fois (une page A4 grise compressée pèse typiquement quelques centaines de Ko).

### Pdfium dans l'installateur et en intégration continue

- Binaires de `bblanchon/pdfium-binaries`, **version figée** (`chromium/8206`) et **empreinte SHA-256
  vérifiée** dans le workflow `.github/workflows/bureau.yml` :
  - job Linux : `libpdfium.so` pour les tests du rendu ;
  - job Windows : `pdfium.dll` copiée dans les ressources Tauri et livrée dans l'installateur.
- La version de `pdfium-render` est choisie compatible avec cette version de Pdfium.
- Licences : Pdfium (BSD), mention ajoutée au README de `desktop/`.

### Messages (français)

- Pdfium absent ou illisible : « Le moteur PDF de l'application est introuvable : réinstallez l'application. »
- PDF illisible ou protégé par mot de passe : « Ce PDF ne peut pas être lu pour l'impression. »

### Site de l'ERP

`PrintDialog.vue` : niveau négatif → « niveau non communiqué » (barre vide, sans « ? »).

## Contraintes

- Travail sur la branche `feature/impression-pdf` ; aucune fusion dans `develop` sans l'accord du CTO.
- Tests d'abord (TDD) ; `cargo clippy -D warnings`, `cargo fmt`, tests du site au vert.
- Adresses d'imprimante : règle actuelle inchangée (réseau privé ou `.local`).

## Laissé au constructeur

- Découpage exact entre crates, noms des fonctions.
- Choix du PDF de test (généré dans les tests, sans donnée personnelle).
- Vérification finale : essai de bout en bout contre l'imprimante simulée (IPP) qui annonce les formats de la HP,
  et décodage du flux reçu ; l'essai sur la vraie HP est fait par le CTO.
