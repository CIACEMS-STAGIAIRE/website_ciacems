# CIACEMS — frontend Vue 3

Refonte du site institutionnel : Vue 3 Composition API (`<script setup lang="ts">`), Vue Router, GSAP ScrollTrigger, Three.js et Vite. Six pages publiques pré-rendues en HTML pour le référencement et la lecture avant JavaScript.

## Démarrage

```sh
npm ci
npm run dev
npm run build
npm test
npm run preview
```

Le build produit `dist/`, prêt pour un hébergement statique. Les routes principales disposent de leur propre `index.html`. Pour les routes inconnues, configurer le serveur pour servir `index.html` (la page 404 est rendue par Vue Router). Les liens avec paramètres de sélection et les liens directs vers les pages restent fonctionnels.

## Intégration dans website_ciacems

Ce frontend est ajouté dans `frontend-vue/` sur une branche dédiée. L'application React `frontend/` et le backend NestJS `backend/` restent disponibles, notamment pour conserver le back-office existant pendant la revue. Le projet Vue remplace la vitrine publique ; il ne migre pas le back-office d'administration. Pour le déploiement définitif, choisir `frontend-vue` comme répertoire de build, puis servir son `dist`. Ne pas supprimer l'ancienne application avant la validation du basculement et du maintien de l'accès à l'administration.

Aucun changement de DNS ni de déploiement de ciacems.net n'est effectué par cette refonte. Une copie privée est publiée avec Sites pour la consultation.

## Identité et contenu

Référence : `CIACEMS-STAGIAIRE/website_ciacems`, branche `frontend`, commit `86666e7dd0936181b233ff31fc24f432e447dfad`.

- Bleu `#4A8EC4`, or `#E8A820`, bleu nuit `#021F35`, fond `#111318`, marque typographique CIA/C/EMS.
- Oswald et Onest issus des familles utilisées dans le dépôt, hébergés localement via Fontsource.
- Positionnement, manifeste, trois offres, méthode, parcours et charte repris et reformulés depuis `Accueil.tsx`.
- Les réalisations et tarifs du frontend React sont alimentés par une API ; son seed ne fournit pas de contenu commercial. Les exemples EcoTrack/DataViz et témoignages génériques ne sont donc pas repris.
- Complément depuis la version publique de `https://ciacems.net/`, consultée le 17 octobre 2026 : neuf réalisations et captures, forfaits Starter / Professional / IA Premium / Enterprise et quatre abonnements. Prix présentés comme prix de départ à préciser au devis.
- Le contact institutionnel `info@ciacems.net` provient du pied de page publié. Les téléphones contradictoires et le numéro provisoire du dépôt sont omis.
- Les données publiques sont centralisées dans `src/content.ts`. Le catalogue de formations correspond aux trois parcours documentés dans le dépôt ; aucun calendrier de session n'est inventé.

## Contact et backend existant

Sans configuration, le formulaire prépare un email adressé à `info@ciacems.net` dans la messagerie du visiteur. Il n'affiche jamais un succès de transmission : le visiteur doit envoyer l'email lui-même. Ses champs restent conservés, avec une option de copie.

Pour utiliser le backend NestJS existant, définir à la construction :

```env
VITE_API_URL=https://votre-api
```

Le formulaire envoie alors `POST /contact-messages` avec `{ nom, email, sujet, message }`, conformément au contrat du dépôt. Un succès n'apparaît qu'après une réponse HTTP réussie. Vérifier le CORS du backend, son URL et ses protections antispam avant activation publique. Aucun secret ne doit être placé dans une variable VITE.

La vitrine utilise un instantané éditorial versionné pour les autres rubriques, sans dépendance obligatoire à une base de données. Les modifications futures de contenus du back-office ne se répercuteront pas automatiquement sur cet instantané.

## Mouvement, performance et accessibilité

- Scène Three.js chargée à la demande ; fallback graphique si WebGL est indisponible.
- Animation suspendue hors écran et lorsque l'onglet est caché ; bouton pause explicite.
- Respect dynamique de `prefers-reduced-motion`, nettoyage des événements, observers, géométries et matériaux.
- Apparitions GSAP limitées à la préférence de mouvement normale ; le contenu reste visible sans animation.
- Pas de détournement du défilement ni de curseur personnalisé imposé.
- Navigation mobile, lien d'évitement, focus visible, filtres accessibles, onglets clavier, fenêtres natives `dialog`, formulaires étiquetés.
- Captures converties en WebP ; polices locales ; routes chargées séparément.

## Validation

`npm run build` effectue le contrôle TypeScript, le build Vite et le pré-rendu des six routes. `npm test` vérifie la construction du mailto, l'intégrité des routes et ressources internes et les éléments de contenu essentiels.

Limites : contrôle visuel dans un navigateur, rendu WebGL sur appareils réels et envoi sur l'API de production à vérifier avant basculement public. Le contrôle navigateur n'était pas disponible dans l'environnement d'exécution.
