# Module « Dépenses et caisse » — conception

Date : 14 décembre 2026. Statut : en attente de validation du CTO (relue par un constructeur).

## 1. Pourquoi

Aujourd'hui, l'assistante rédige chaque ordre de dépense (OD) sous Word. Le DG le signe, puis
l'assistante recopie la dépense à la main dans un cahier de caisse Excel (une feuille par mois).
Volume observé : 58 OD en 2025, 45 de janvier à juillet 2026 (7 à 8 par mois), environ
500 000 FCFA de mouvements par mois.

La saisie à la main produit déjà des erreurs :
- numéros en double (deux 2025/02/012, deux 2025/07/034) ;
- soldes de caisse négatifs (février et mars 2025) ;
- montants en lettres tapés à la main ;
- chaque dépense saisie deux fois, en Word puis en Excel.

Le module remplace Word et Excel pour ce travail. Il produit :
- des OD numérotés sans doublon, signés par le DG dans le parapheur existant ;
- un cahier de caisse qui se remplit tout seul au moment du paiement, avec des soldes justes ;
- un échéancier qui prépare les dépenses qui reviennent.

**Le DG doit pouvoir faire confiance au solde affiché.** C'est le critère de réussite.

## 2. Objectifs, non-objectifs, anti-objectifs

**Objectifs**
- Préparer un OD dans l'ERP, l'envoyer au parapheur et obtenir un PDF signé, classé dans Documents.
- Numérotation continue et sans trou, au format actuel.
- Écrire la sortie dans le bon compte le jour où l'argent part, au clic « Payé ».
- Suivre les avances et leur remboursement.
- Suivre les approvisionnements du DG, les soldes de chaque compte et les arrêtés (comptage réel
  comparé au solde de l'ERP).
- Préparer les brouillons des dépenses récurrentes : loyer, électricité, internet, salaires, etc.
- Donner les totaux par structure (CIACEMS, CPDK, CPMT, Tingrela) et par mois.

**Non-objectifs (pas dans cette version)**
- La paie : bulletins, CNPS et ITS calculés. Les salaires sont un OD global par structure, avec
  l'état des salaires joint.
- La comptabilité générale : plan comptable, écritures, TVA.
- Le suivi du compte bancaire. Un virement est noté sur l'OD, avec son justificatif, et n'entre
  dans aucun compte suivi.
- Une saisie par les employés. Ils passent par l'assistante.
- La reprise des OD et des cahiers Excel passés. On part d'un solde d'ouverture.
- Les paiements automatiques par l'API Wave ou Orange Money.

**Anti-objectifs (ce qui serait un échec, même si « ça marche »)**
- Un solde qu'on peut rendre faux sans laisser de trace : mouvement modifié ou supprimé, paiement
  daté au hasard.
- Une dépense qui sort sans OD signé.
- Un montant payé différent du montant signé.
- Des salaires individuels visibles dans le cahier ou par des personnes qui n'ont pas à les voir.
- Plus de clics qu'aujourd'hui pour le cas courant. Une dépense récurrente doit se préparer en
  deux gestes.

## 3. Contraintes

- Rôles existants (`users::Role`) :
  - **Assistante** : prépare, paie, approvisionne, arrête, gère l'échéancier.
  - **Direction** : signe dans le parapheur et voit tout le module.
  - **Admin (CTO)** : gère le paramétrage (comptes, structures, numéro de départ). Il ne voit ni le
    cahier, ni les soldes, ni les pièces jointes. Il voit les PDF d'OD dans le parapheur et dans
    Documents, comme tout ce qui passe par le parapheur (décision du CTO).
  - **Employé, Stagiaire** : aucun accès.
- Montants en FCFA, entiers, sans centimes.
- Montant en lettres avec `sales::money::in_words`. Mise en page du PDF dans le style des
  courriers (`letters/pdf.rs`, `pdfdoc.rs`).
- Signature par le circuit existant `signatures::submit_generated`, comme
  `letters::to_parapheur`. L'état de la signature se lit par jointure sur `signature_requests`,
  sans copie à synchroniser.
- Notifications : la cloche est calculée à chaque appel (`notifications.rs`). Le module y ajoute
  ses éléments, sans table d'événements.
- Les pièces justificatives sont stockées comme les autres fichiers de l'ERP (dossier
  `documents_dir`). Chaque consultation est notée dans l'historique (`users::audit`).
- Heure d'Abidjan = UTC.

## 4. Approches envisagées

**A. OD en PDF signé dans le parapheur (retenue par le CTO).** L'ERP produit le PDF de l'OD et
l'envoie au parapheur. Le DG le signe avec son mot de passe, comme un courrier. La copie signée
est classée dans Documents.
- Pour : une pièce signée et vérifiable pour chaque dépense, utilisable hors de l'ERP (auditeur,
  associé). Le DG valide là où il signe déjà tout. On réutilise un circuit éprouvé.
- Contre : un PDF à mettre en page. Changer le montant après signature oblige à refaire un OD.

**B. Validation dans l'écran, comme les congés.** Le DG clique « Valider » ou « Refuser » ;
l'historique garde la trace.
- Pour : plus rapide à construire et à utiliser.
- Contre : pas de pièce signée, la preuve n'existe que dans l'ERP. Le DG surveille deux endroits.

Choix du CTO : **A**, pour la pièce signée et pour un seul endroit où le DG valide.

## 5. Ce qui a été décidé avec le CTO

1. Une seule caisse pour toutes les structures. Chaque dépense indique sa structure (CIACEMS,
   CPDK, CPMT, Tingrela).
2. Modes de paiement : espèces, Mobile Money (compte Wave ou Orange Money de l'entreprise) et,
   parfois, virement.
3. Comptes suivis : la **caisse espèces** et **chaque portefeuille Mobile Money** de l'entreprise,
   chacun avec ses entrées, ses sorties et son solde. Le virement n'est pas un compte suivi.
4. L'argent entre uniquement par le DG : il remet des espèces et recharge le compte Wave. C'est
   l'opération « Approvisionnement ».
5. Avances : l'OD porte « Avancé par » (la personne qui a payé de sa poche) et, au paiement,
   « Remboursé par » (la caisse, un compte Mobile Money ou le DG directement). Un OD avancé et
   signé figure dans « Remboursements en attente » jusqu'au remboursement.
6. **La sortie s'écrit le jour où l'argent est réellement remis** : l'assistante clique « Payé »,
   avec le reçu si possible. Un remboursement fait directement par le DG n'écrit rien dans les
   comptes.
7. Toutes les dépenses passent par le parapheur, récurrentes comprises, sans exception.
8. Dépenses récurrentes : loyer, électricité, internet, salaires (et d'autres à ajouter). Les
   imprévus sont des OD ordinaires.
9. Salaires : **un OD par structure et par mois**, pour le total, avec l'état des salaires joint.
10. Les employés passent par l'assistante pour leurs avances. Ils n'ont aucun écran. « Avance » veut
    dire ici **argent payé de sa poche pour l'entreprise, puis remboursé**. Les avances sur salaire
    (prêt de l'entreprise retenu sur la paie) ne font pas partie du module.
11. Visibilité : l'état des salaires n'est visible que par la Direction et l'assistante.
12. L'Admin voit les OD signés : le parapheur et Documents restent inchangés. Il ne voit ni le
    cahier, ni les soldes, ni les pièces jointes. Les pièces jointes sont privées au module : elles
    ne sont pas classées dans Documents.

## 6. Le module tel que l'assistante et le DG le rencontrent

### 6.1 Ordre de dépense

Un OD contient :
- **un objet** (ex. « Dépenses de fonctionnement — janvier ») ;
- **des lignes**, comme dans le modèle Word actuel. Chaque ligne a un libellé, une structure, un
  montant et une catégorie (voir 6.7). Le total, en chiffres et en lettres, est calculé ;
- **un bénéficiaire** (texte libre : fournisseur, CIE, propriétaire, « Personnel CPDK ») ;
- **le mode de paiement prévu** (espèces, un compte Mobile Money ou virement), modifiable au
  paiement ;
- **« Avancé par »**, facultatif : un membre du personnel, choisi dans la liste ;
- **« Urgent »** : l'OD remonte en tête du parapheur (champ `urgent` existant) ;
- **des pièces jointes** : factures, reçus, état des salaires, captures du SMS Mobile Money.

**Le PDF** (A4, en-tête CIACEMS comme les courriers) reprend :
- le numéro et la date ;
- l'objet, le bénéficiaire et le tableau des lignes, avec la structure de chaque ligne ;
- le total en chiffres et en lettres, le mode de paiement prévu, « Avancé par » s'il y a lieu ;
- la **liste** des pièces jointes (noms seulement : leur contenu n'entre pas dans le PDF) ;
- « Préparé par » (nom de l'assistante) et l'emplacement de la signature du DG.

Le circuit du parapheur ajoute ensuite son pied de page et sa page de certificat.

**Numéro** : `AAAA/MM/NNN/CIACEMS/II`, au format actuel.
- `NNN` suit une **série annuelle** continue (001 en janvier, puis sans retour à 001 chaque mois,
  comme dans les fichiers de 2025 et 2026).
- `MM` est le mois de la numérotation.
- `II` sont les initiales de la personne qui prépare l'OD (choix du rédacteur). On ajoute un champ
  « Initiales » au compte utilisateur, réglé par l'Admin. On ne les déduit pas du nom, car l'ordre
  nom/prénom varie. Préparer un OD est refusé tant que ce champ est vide.
- Le numéro est attribué à l'envoi au parapheur et n'est jamais réutilisé.
- `AAAA/MM` sont ceux du **premier** envoi au parapheur (choix du rédacteur). Un OD refusé en
  décembre et renvoyé en janvier garde son numéro de décembre.
- Un OD annulé garde son numéro, avec l'état « Annulé » : la série reste sans trou visible.
- **Numéro de départ** : pour 2027, l'Admin fixe une seule fois le prochain numéro de la série
  (ex. 001 si la bascule a lieu au 1er janvier). Cela permet de prendre la suite de la série Word
  en cours d'année.

### 6.2 États d'un OD

```
Brouillon ──envoyer──▶ Au parapheur ──signé──▶ À payer ──Payé──▶ Payé
    ▲                       │                     │
    └──nouvelle version◀─ Refusé                  └─annuler─▶ Annulé
                            └─────annuler─────────▶ Annulé
```

- **Brouillon** : tout est modifiable ; pas de numéro.
- **Au parapheur** : non modifiable ; numéro attribué.
- **Refusé** : le commentaire du DG est affiché. L'assistante corrige, puis envoie une nouvelle
  version (`signatures::new_version`), avec le même numéro.
- **À payer** : signé. Si « Avancé par » est rempli, l'OD figure aussi dans « Remboursements en
  attente ».
- **Payé** : terminal. On peut seulement annuler le paiement (voir 6.4).
- **Annulé** : possible depuis « Au parapheur », « Refusé » ou « À payer ». Le motif est obligatoire.

**Annulation d'un OD signé** (choix du rédacteur) : la copie signée reste dans Documents, mais son
titre est préfixé « ANNULÉ — » et sa note reçoit le motif et la date. Ainsi, personne ne la prend
pour une dépense autorisée en cours.

Un OD signé n'est plus modifiable. Si la dépense réelle diffère, on annule l'OD et on en fait un
nouveau.

### 6.3 « Payé »

Sur un OD « À payer », l'assistante clique « Payé » et indique :
- **la date de la remise** : aujourd'hui par défaut. Elle ne peut être ni future ni antérieure à
  la signature, ni antérieure au dernier arrêté du compte ;
- **d'où part l'argent** :
  - la caisse espèces ou un compte Mobile Money : une sortie du montant signé s'écrit dans ce
    compte, à cette date ;
  - un virement : rien ne s'écrit dans les comptes suivis ; la référence est obligatoire ;
  - « Le DG directement », proposé seulement si « Avancé par » est rempli : rien ne s'écrit ;
- **la référence** : code de transaction du SMS pour Mobile Money, référence du virement ;
  facultative pour les espèces ;
- **le reçu**, facultatif mais demandé (« avec le reçu si possible »).

Le paiement est refusé s'il rend le solde du compte négatif. Message : « Solde insuffisant dans
la caisse (reste X FCFA). Enregistrez d'abord l'approvisionnement du DG. » Cette règle corrige
les soldes négatifs de 2025.

**Frais Mobile Money** (choix du rédacteur) : le formulaire « Payé » a un champ « Frais », facultatif.
S'il est rempli, une deuxième sortie « Frais Mobile Money — OD n° … » s'écrit dans le même compte,
liée à l'OD. Le montant de l'OD reste le montant signé. Ces frais n'ont pas besoin d'une signature :
le DG les voit dans le cahier et sur l'OD. Les frais du rechargement sont saisis de la même façon,
sur l'approvisionnement. Sans ce champ, chaque frais apparaîtrait comme un écart inexpliqué à
l'arrêté.

Un OD avancé et payé (quel que soit le moyen) sort de « Remboursements en attente » et affiche
« Remboursé à <personne> le <date>, par <moyen> ».

### 6.4 Mouvements et comptes

Chaque compte suivi (caisse espèces, Wave, Orange Money le cas échéant) a ses **mouvements** :
- **Approvisionnement** (entrée) : saisi par l'assistante quand le DG remet l'argent ou recharge
  le compte. Date, montant, référence SMS pour le Mobile Money, note facultative.
- **Paiement d'OD** (sortie) : écrit par « Payé », relié à l'OD.
- **Transfert** entre deux comptes suivis (rare) : une sortie et une entrée liées.
- **Écart d'arrêté** : voir 6.5.
- **Contre-passation** : annule un mouvement par un mouvement de sens inverse. Le motif est
  obligatoire. « Annuler le paiement » d'un OD passe par là, et l'OD revient à « À payer ».

**On ne modifie ni ne supprime un mouvement.** Toute correction est une contre-passation visible.

**Le cahier** est une vue par compte et par mois :
- date, numéro d'OD ou libellé, structure(s), entrée, sortie, solde courant ;
- solde au début du mois et solde à la fin ;
- pour un OD de salaires, la ligne affiche « Salaires CPDK — janvier 2027 » et le total, rien de plus.

L'assistante l'imprime ou l'exporte en Excel, pour garder l'habitude de la feuille mensuelle.

### 6.5 Arrêté

À tout moment (en pratique en fin de semaine ou de mois), l'assistante fait l'arrêté d'un compte :
1. elle saisit ce qu'elle compte réellement (les billets, ou le solde affiché sur le téléphone) ;
2. l'ERP affiche son propre solde et l'écart ;
3. s'il y a un écart, une explication est obligatoire. Un mouvement « Écart d'arrêté » ramène le
   solde de l'ERP au montant compté ;
4. l'arrêté est daté et signé du nom de l'assistante. Aucun mouvement ne peut ensuite être daté
   avant lui.

Le DG voit la liste des arrêtés et leurs écarts. Un écart non nul s'affiche dans sa cloche.

**Ouverture** : le premier arrêté d'un compte fixe son solde d'ouverture.

### 6.6 Échéancier

Une **échéance récurrente** a :
- un libellé et un bénéficiaire ;
- une structure et une catégorie ;
- un montant habituel, ou « variable » (électricité) ;
- une fréquence : mensuelle, trimestrielle ou annuelle ;
- un jour d'échéance ;
- un mode de paiement habituel ;
- un délai de préparation (5 jours par défaut) ;
- une option « pièce obligatoire » (facture, état des salaires).

Exemples : « Internet CIACEMS, le 25, 30 000, Wave » ; « Salaires CPDK, le 28, montant variable,
état des salaires obligatoire ».

Fonctionnement :
- Dans le délai de préparation, l'échéance apparaît dans la cloche de l'assistante :
  « Internet CIACEMS — échéance le 25 : préparer l'OD ».
- **« Préparer l'OD »** crée un brouillon prérempli (une ligne, montant habituel ou montant du
  dernier OD de cette échéance si le montant est variable) et l'ouvre. Rien n'est créé sans ce
  clic.
- L'assistante ajuste, joint la pièce (obligatoire si l'échéance l'exige, sinon l'envoi au
  parapheur est refusé), puis l'envoie : deux gestes dans le cas courant.
- L'échéance est « faite » pour sa période dès qu'un OD de cette période est créé. Elle ne
  rappelle plus. Si cet OD est annulé, elle redevient « à faire ».
- Une échéance passée sans OD reste dans la cloche, marquée « en retard ».
- On peut désactiver une échéance, sans la supprimer, pour garder l'historique.

### 6.7 Structures et catégories

- **Structures** : CIACEMS, CPDK, CPMT, Tingrela au départ. L'Admin peut en ajouter ou en
  désactiver.
- **Catégories** de dépense, pour les totaux : loyer, électricité et eau, internet et téléphone,
  salaires et primes, impôts et taxes, cotisations sociales (CNPS, CNAM), honoraires, fournitures,
  entretien et ménage, transport, autre. La liste est paramétrable par l'Admin.

### 6.8 Tableau de bord du module

Pour la Direction et l'assistante :
- les soldes actuels de chaque compte et la date du dernier arrêté ;
- les OD au parapheur, à payer et les remboursements en attente (nom, montant, depuis quand) ;
- les échéances des 15 prochains jours et celles en retard ;
- les dépenses du mois par structure et par catégorie, comparées au mois précédent.

### 6.9 Qui voit quoi

| | Assistante | Direction | Admin | Employé, Stagiaire |
|---|---|---|---|---|
| OD : préparer, envoyer, payer | oui | voit tout, signe | voit le PDF (parapheur, Documents) | non |
| Cahier, soldes, arrêtés | saisit | lit seulement | non | non |
| Pièces jointes, état des salaires compris | oui | oui | non | non |
| Paramétrage (comptes, structures, catégories, numéro de départ) | non | non | oui | non |
| Échéancier | gère | voit | non | non |

La Direction lit, mais n'écrit pas dans le cahier (choix du rédacteur). C'est l'assistante qui saisit
les approvisionnements que le DG lui remet : celui qui donne l'argent n'est pas celui qui l'enregistre.

Chaque ouverture d'une pièce jointe est notée dans l'historique (qui, quand, quel fichier).

### 6.10 Notifications (cloche)

- **Assistante** :
  - OD signé, donc à payer ;
  - OD refusé, avec le commentaire ;
  - échéances à préparer ou en retard ;
  - remboursements en attente depuis plus de 7 jours.
- **Direction** :
  - OD au parapheur (déjà fait par le parapheur) ;
  - arrêté avec écart.

## 7. Ce qui reste au choix du constructeur

- Le schéma exact des tables et les noms des routes, dans le style des modules `letters` et
  `sales` : compteur annuel transactionnel, `CHECK` sur les états, etc.
- La mise en page fine du PDF, dans le style des courriers existants.
- La façon de relier un OD à sa demande de signature : une colonne `signature_request_id`, comme
  pour `letters`, est le chemin attendu.
- Le format de l'export Excel du cahier.
- Le découpage en lots de livraison. Ordre suggéré :
  1. OD, PDF et parapheur ;
  2. paiement, comptes, cahier et arrêtés ;
  3. échéancier, cloche et tableau de bord.
