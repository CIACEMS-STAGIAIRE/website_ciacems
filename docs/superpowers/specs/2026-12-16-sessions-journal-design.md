# Mes sessions et journal des actions — conception

## Intention
Toute l'équipe utilise l'ERP. Chacun doit pouvoir repérer et fermer une connexion qu'il ne
reconnaît pas, et l'administrateur doit pouvoir savoir qui a fait quoi : connexions, comptes,
sécurité, et actions de travail sensibles.

## Décidé avec le CTO
- Page « Mes sessions » pour tout compte : voir ses connexions ouvertes, en fermer une ou toutes
  les autres.
- Page « Journal » réservée à l'administrateur.
- Option B : le journal montre ce qui est déjà noté (connexions, comptes, sécurité, coffre,
  parapheur) **et** les actions de travail sensibles, pas chaque consultation.

## Approches considérées
- **Trace automatique de toute requête d'écriture** (intergiciel : méthode, chemin, statut) :
  écartée. Tout serait noté sans tri, en langage technique (« PUT /api/documents/… »), sans le nom
  du document ni la décision prise.
- **Retenu : un appel explicite dans chaque action sensible**, vers la table `auth_events`
  existante (même fonction `users::audit`). Le détail est lisible (« Facture F-2026-0012 émise,
  1 250 000 FCFA ») et la liste des actions est choisie.

## Mes sessions (dans « Mon compte »)
- Liste des sessions actives (non fermées, non expirées) du compte. Pour chacune :
  - navigateur et système, déduits du user-agent (« Chrome sur Windows », « Application de
    bureau ») ;
  - adresse IP, avec la mention « Réseau du bureau » si elle fait partie des IP du bureau déjà
    configurées pour le pointage ;
  - ouverte le …, dernière activité « il y a 3 min ».
- La session en cours est marquée « Cet appareil » et n'a pas de bouton « Fermer » (on s'y
  déconnecte comme d'habitude).
- Bouton « Fermer » sur chaque autre session ; bouton « Fermer toutes les autres ».
- Fermer une session la révoque : la personne qui l'utilisait est renvoyée à la connexion à sa
  prochaine action.
- Une personne ne voit et ne ferme que ses propres sessions (une session d'un autre → 404).
- Chaque fermeture est notée au journal (`session_revoked`, `sessions_revoked_others`).

## Journal (administrateur seulement)
- Tableau : date et heure, personne (nom, ou l'e-mail saisi si le compte est inconnu), action en
  français, détail, adresse IP.
- Filtres : personne, type (Connexions, Comptes, Coffre-fort, Parapheur, Documents, Dépenses,
  Ventes, Congés, Courriers, Projets), période (du … au …), recherche dans le détail.
- 50 lignes par page, plus récentes d'abord, pages suivantes.
- Lecture seule : aucune route ne modifie ni n'efface une ligne. La conservation reste de 400 jours
  (nettoyage existant).
- Coffre-fort : l'administrateur voit l'action (« Coffre ouvert », « Secret affiché ») mais jamais
  le détail (nom d'un élément ou d'un fichier).
- Toute action inconnue de l'interface s'affiche avec son code brut, pour ne rien cacher.

## Actions de travail ajoutées au journal (mes choix)
- **Comptes** : fiche du personnel modifiée, avec changement de rôle signalé (« rôle : employé →
  assistante »).
- **Documents** : déposé, modifié (visibilité changée signalée), archivé, restauré, supprimé.
- **Dépenses** : ordre créé, envoyé au DG, renvoyé, annulé, supprimé ; pièce jointe supprimée ;
  réglages (prochain numéro, structures, catégories).
- **Ventes** : document émis, statut changé, transformé en facture, avoir créé, paiement ajouté ou
  supprimé, brouillon supprimé, numéro FNE saisi, paramètres de facturation modifiés.
- **Congés** : demande acceptée, refusée, annulée ; solde ajusté ; jour férié ajouté ou retiré.
- **Parapheur** : demande créée, nouvelle version, refusée, annulée (la signature est déjà notée).
- **Courriers** : validé, envoyé au parapheur, supprimé.
- **Projets** : projet supprimé.
- Pas noté : consultations, pointage, agenda, raccourcis, tâches, rapports d'activité, création ou
  modification de clients et projets (volume sans enjeu de sécurité).

## Non-objectifs
- L'administrateur ne ferme pas les sessions d'un autre depuis cette page (désactiver le compte le
  fait déjà).
- Pas d'export du journal, pas d'alerte en temps réel, pas de géolocalisation des IP.

## Contraintes
- Messages et libellés en français ; erreurs `{"error": "…"}` comme ailleurs.
- Le détail d'une ligne ne contient jamais de secret, de mot de passe ni de contenu de document.
- Requêtes SQL littérales (macros `concat!` permises).

## Laissé au constructeur
Mise en page des deux pages dans le style existant ; libellés exacts des actions ; analyse du
user-agent (simple, sans dépendance lourde).
