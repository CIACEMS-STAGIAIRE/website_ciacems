# Lot 6 (partie 2) : devis et factures — étape 1, sans connexion à la DGI

L'ERP prépare, numérote, imprime et suit les devis et les factures. La certification FNE
(plateforme de la DGI) n'est pas branchée : le DG s'en charge à sa manière. Chaque facture porte
un champ « Référence FNE » saisi à la main, et un statut « à certifier / certifiée ». La connexion
par API à la DGI sera une étape 2, quand le DG la demandera (le modèle de données le prévoit déjà).

## Qui fait quoi

| Action | Admin (CTO) | Direction (DG) | Assistante | Autres |
|---|---|---|---|---|
| Voir devis, factures, paiements | oui | oui | oui | non |
| Créer et modifier des brouillons | oui | oui | oui | non |
| Émettre (numéroter, figer) un devis | oui | oui | oui | non |
| Émettre une facture ou un avoir | non | oui | non | non |
| Enregistrer un paiement, une référence FNE | oui | oui | oui | non |
| Paramètres de facturation (en-tête, RCCM, banque…) | oui | oui | non | non |

Émettre une facture engage l'entreprise auprès du fisc : seul le DG le fait. L'assistante prépare.

## Documents

Un seul modèle pour trois sortes de pièces : `devis`, `facture`, `avoir`.

- **Brouillon** : modifiable, supprimable, sans numéro.
- **Émise** : numérotée, figée (lignes, client, montants ne changent plus). Le client et l'en-tête de
  l'entreprise sont recopiés dans la pièce au moment de l'émission : une facture reste identique même
  si la fiche client change ensuite.
- **Numéros** : `DEV-2026-0001`, `FAC-2026-0001`, `AV-2026-0001` ; suite continue par sorte et par
  année, sans trou (attribuée à l'émission, dans la même transaction, compteur verrouillé).

Statuts :
- Devis : brouillon → émis (en attente) → accepté | refusé ; « expiré » se lit d'après la date de validité.
  Un devis accepté se **transforme en facture** (brouillon pré-rempli, lien vers le devis).
- Facture : brouillon → émise ; paiement : non payée | partiellement payée | payée (calculé) ;
  « en retard » se lit d'après l'échéance. Une facture émise ne se supprime ni ne s'annule :
  on émet un **avoir** qui la référence (total ou partiel, au plus le montant restant à couvrir).
- Certification FNE (factures et avoirs) : à certifier | certifiée, avec la référence saisie.

## Montants

Franc CFA (XOF), sans centimes : entiers. Quantités à deux décimales (1,5 jour), remise par ligne
en pourcentage entier (0–100). TVA par ligne : 18 % (normal), 9 % (taux réduit), 0 % (exonéré,
avec mention d'exonération sur la pièce). Calculs faits par le serveur uniquement :
- HT ligne = arrondi(quantité × prix unitaire × (1 − remise)) ;
- TVA = par taux, arrondi(somme HT du taux × taux) ; TTC = HT + TVA.

## Paiements

Date, montant (≤ reste à payer), mode (virement, chèque, espèces, mobile money, autre), note.
Un paiement mal saisi se supprime (traçé dans l'historique). Les avoirs réduisent le reste à payer.

## Identité de l'entreprise

Pré-remplie à l'installation : CIACEMS — Cabinet d'Ingénierie Avancée et de Conception
d'Environnements Multiservices Sécurisés, SARL pluripersonnelle au capital de 1 000 000 FCFA,
RCCM CI-ABJ-03-2024-M-44362, compte contribuable 2304005 U, siège à Abidjan (Cocody, Angré
8e Tranche), signataire : le gérant et directeur général. Modifiable dans les paramètres.

## PDF

Généré par le serveur (A4) : en-tête de l'entreprise (logo, adresse, RCCM, compte contribuable,
régime), client, lignes, totaux par taux, montant en lettres, conditions, coordonnées bancaires.
Les brouillons portent la mention « BROUILLON — sans valeur ». Pas d'envoi par e-mail au client
dans cette étape : on télécharge le PDF.

## Historique

Chaque pièce garde ses événements : création, émission, changement de statut, paiement,
référence FNE, transformation, avoir — avec l'auteur et l'heure.

## Interface

- **Ventes** dans le menu (Direction, Admin, Assistante) : onglets Devis, Factures ; filtres
  (statut, client, année), recherche.
- Éditeur de pièce : client, objet, dates, lignes (ajout, ordre, suppression), totaux en direct
  (calcul local d'aperçu, le serveur fait foi), conditions.
- Fiche d'une pièce émise : PDF, statut, paiements, avoirs, référence FNE, historique.
- En tête de la page Ventes : facturé du mois et de l'année (avoirs déduits), encaissé, reste à
  encaisser, factures en retard, pièces émises sans référence FNE.
- Paramètres de facturation : nom commercial, raison sociale complète, forme juridique, capital,
  signataire (nom et fonction), adresse du siège, téléphone, e-mail, RCCM, compte
  contribuable, régime, centre des impôts, banque et RIB, conditions et mentions par défaut,
  validité des devis et délai de paiement par défaut.

## Hors de cette étape

Connexion API FNE (certification, QR code, numéro DGI), envoi par e-mail, relances automatiques,
retenue à la source, multi-devises.
