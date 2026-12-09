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
- Contact communiqué par CIACEMS : `itciacems@gmail.com` et WhatsApp `+225 07 97 96 93 94` (lien `https://wa.me/2250797969394`), adresse Cocody Angré 8ème tranche, Cité Ève (Abidjan). La carte de la page Contact est une intégration Google Maps de la fiche CIACEMS.
- Les données publiques sont centralisées dans `src/content.ts`. La page Formations est connectée à l’API Django ; aucun calendrier de session n’est inventé.

## Contact et API Django

Sans `VITE_API_URL`, le formulaire prépare un email dans la messagerie du visiteur (repli `mailto:`). Avec l’API, il envoie `POST /contact-messages` vers le backend Django (`CIACEMS/backend/api/contacts`) avec `{ nom, organisation, email, sujet, budget, message }`. Le succès n’apparaît qu’après une réponse **202** ; les erreurs **422**, **429** et **503** affichent le message renvoyé par le serveur.

```env
# Production (voir aussi .env.production)
VITE_API_URL=https://api-ciacems.ajna-ci.site/api

# Développement local : proxy Vite → Django sur le port 8000
VITE_API_URL=/api
```

Vérifier le CORS (`PUBLIC_WEBSITE_ORIGINS`), Redis, le worker Celery et la configuration SMTP côté backend. Aucun secret ne doit être placé dans une variable `VITE_*`.

Les autres rubriques conservent leur instantané éditorial versionné. La page Formations constitue une exception : elle utilise les données à jour de l’API Django, selon la configuration décrite plus bas.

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

## Formations connectées au backend Django

La page `/formations` charge désormais les formations depuis l'API Django de ce dépôt. Les trois parcours éditoriaux de `content.ts` restent utilisables sur l'accueil ; ils ne servent plus de catalogue sur cette page.

Chaque formation affiche uniquement son titre, sa description, son prix et le catalogue téléchargeable. Les prix sont affichés en FCFA, comme les tarifs existants du site, sans conversion du montant enregistré. Le thème sombre, le bleu `#4A8EC4`, l'orange `#E8A820`, Oswald et Onest sont conservés. Chargement, erreur avec nouvelle tentative, liste vide, catalogue indisponible, pagination et mobile sont gérés.

### Routes publiques et confidentialité

- `GET /api/public/formations/?page=1&page_size=12` : informations publiques, sans cookie ni connexion. Maximum 100 résultats par requête.
- `GET /api/public/formations/{formation_id}/catalogue` : pièce jointe du catalogue de la formation, uniquement si le document est de type `catalogue` et marqué `public=True`.

Un catalogue privé n'est pas téléchargeable et son nom n'est pas exposé : l'interface affiche « Catalogue bientôt disponible ». La publication est revérifiée à chaque téléchargement. Les contenus et guides ne sont pas exposés par ces routes, même si un document de ces types est marqué public. Les endpoints `/api/formations/` de gestion restent réservés aux superusers.

Dans l'administration, créer le parcours, les documents puis la formation. Pour proposer le téléchargement sur la vitrine, modifier son document catalogue et cocher **Marquer comme public**. Il n'est pas nécessaire de rendre le guide ou le document de contenu public.

### Configuration locale

Démarrer le backend Django habituel sur le port 8000. Puis, depuis `frontend-vue` :

```sh
npm run dev
```

Sans variable supplémentaire, les requêtes `/api` sont transmises par Vite vers `http://127.0.0.1:8000`, sans problème de CORS dans le navigateur. Pour un autre port backend :

```sh
FORMATIONS_BACKEND_URL=http://127.0.0.1:8001 npm run dev
```

Le paramètre `VITE_FORMATIONS_API_URL` est distinct de `VITE_API_URL`, réservé au formulaire de contact.

### Production

Le fichier `.env.production` configure :

```dotenv
VITE_FORMATIONS_API_URL=https://api-ciacems.ajna-ci.site/api
```

Recompiler le site après changement de cette adresse. Le proxy Vite ne fait pas partie du site statique déployé.

Déployer aussi le backend Django avec les nouvelles routes. Ses origines publiques autorisées par défaut sont `https://ciacems.net` et `https://www.ciacems.net`. Pour une autre adresse de vitrine, ajouter dans son environnement Dokploy :

```dotenv
PUBLIC_WEBSITE_ORIGINS=https://votre-site.example
```

Cette liste s'ajoute aux `CORS_ALLOWED_ORIGINS` existantes ; conserver les réglages de l'administration. Aucune permission d'écriture n'est accordée aux visiteurs.

Les informations de formation sont chargées dans le navigateur pour refléter les changements de l'administration sans reconstruire le site. Le pré-rendu conserve l'introduction et les contenus pédagogiques, avec un état de chargement et une indication sans JavaScript pour les formations.

### Vérifications

Build TypeScript/Vite et pré-rendu des six routes, tests existants du site, tests backend public/admin et vérification navigateur reliée à un Django et une base temporaires isolés. Aucun email ni aucune modification de la base utilisateur ne sont nécessaires à ces essais.
