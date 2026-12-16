# Visibilité des documents — conception

## Intention
Chaque membre de l'équipe range ses documents de travail dans l'ERP sans tout montrer à tout le
monde : le dépôt s'ouvre à tous, et la visibilité passe de 2 à 4 choix.

## Décidé avec le CTO
- **Dépôt ouvert à tous** (employés et stagiaires compris).
- **Quatre visibilités** :
  - **Privé** : l'auteur seul ;
  - **Personnes choisies** : l'auteur sélectionne des comptes (personnel compris) ;
  - **Direction et assistante** : inchangé (inclut l'administrateur, comme aujourd'hui) ;
  - **Toute l'équipe** : inchangé.
- Par défaut : « Privé » pour un employé ou un stagiaire, « Toute l'équipe » pour l'admin, le DG
  et l'assistante.
- Personnes choisies : liste des comptes actifs avec cases à cocher et recherche ; l'auteur voit
  toujours son document.
- L'auteur modifie toujours son document ; l'admin, le DG et l'assistante gardent ce droit sur les
  documents « Toute l'équipe » et « Direction et assistante ».
- Nul ne voit un document privé ou partagé à d'autres, administrateur compris, s'il n'est pas choisi.
- Liste : pastille de visibilité (Privé, N personnes, Direction, Équipe) et filtre « Mes documents ».
- Parapheur inchangé (2 choix) pour l'instant.

## Approches considérées
- **Liste d'identifiants dans la ligne du document** (tableau `uuid[]`) : écartée, pas de clé
  étrangère, un compte supprimé laisserait des identifiants morts.
- **Retenu : table `document_shares (document_id, user_id)`**, clés étrangères en cascade, et une
  seule condition SQL de visibilité réutilisée partout (liste, fiche, fichier, modification).

## Mes choix (à corriger si besoin)
- Valeurs stockées : `prive`, `personnes`, `direction`, `equipe`. La liste des valeurs du parapheur
  reste séparée (il garde 2 choix).
- « Personnes choisies » sans personne → refus « Choisissez au moins une personne. » ; 50 au plus ;
  comptes actifs seulement ; l'auteur n'est pas stocké dans la liste.
- Changer la visibilité remplace la liste des personnes ; quitter « Personnes choisies » la vide.
- Suppression définitive : toujours réservée à l'administrateur, et seulement sur un document
  qu'il voit.
- Onglet « Archives » ouvert à tous : chacun y voit les documents archivés qu'il peut voir.
- Liste des personnes à choisir : nouvelle route ouverte à tout compte connecté (nom et fonction
  des comptes actifs), la liste existante étant réservée aux responsables.
- Le compteur « documents de la semaine » du tableau de bord ne compte que « Toute l'équipe » et
  « Direction et assistante ».
- La page Scanner (admin, DG, assistante) propose les mêmes 4 choix, via un composant commun.

## Laissé au constructeur
Mise en page du sélecteur de personnes, dans le style des fenêtres existantes.
