// Editorial source: frontend/src/views/public/Accueil.tsx, branch frontend,
// commit 86666e7dd0936181b233ff31fc24f432e447dfad.
// Published projects and prices: ciacems.net, consulted 2026-10-17.
export const offers = [
 {title:'Audit & Architecture SI',short:'Comprendre. Structurer.',description:'Nous analysons votre organisation, cartographions vos flux d’information et identifions les dysfonctionnements structurels. Nous concevons une architecture cible adaptée à vos réalités, avant toute ligne de code.',tags:['Diagnostic','Modélisation','Architecture','Recommandation'],deliverable:'Une vision claire de votre système et une feuille de route documentée.'},
 {title:'Ingénierie & Intégration',short:'Concevoir. Construire.',description:'Conception et développement de systèmes sur mesure. Intégration de systèmes existants en silos. APIs, interopérabilité, déploiement sécurisé. Nous construisons ce que nous avons d’abord pensé.',tags:['Développement','API','DevOps','Sécurité'],deliverable:'Un système documenté, testé et intégré à votre environnement.'},
 {title:'Formation & Accompagnement',short:'Transmettre. Autonomiser.',description:'Transfert de compétences, montée en compétences de vos équipes et coaching technique. Nous visons l’autonomie : comprendre votre système, le maîtriser et le faire évoluer.',tags:['Coaching','Formation','Mentorat','Support'],deliverable:'Des équipes capables de prendre pleinement possession de leurs outils.'}
]
export const method = [
 {title:'Cadrage',description:'Immersion dans votre organisation. Nous posons les bonnes questions et construisons avec vous le cahier des charges.',output:'Contexte · Objectifs · Périmètre'},
 {title:'Modélisation',description:'Formalisation des flux, des données et des contraintes. Le système existe sur papier avant d’exister en code.',output:'Flux · Données · Architecture'},
 {title:'Construction',description:'Développement itératif, documenté et testé. L’IA amplifie notre travail ; le jugement d’ingénierie reste humain.',output:'Itérations · Tests · Déploiement'},
 {title:'Transfert',description:'Formation de vos équipes et documentation. Votre système doit pouvoir vous appartenir pleinement.',output:'Documentation · Formation · Autonomie'}
]
export const tracks = [
 {label:'Parcours A · Étudiants en cursus',title:'Fondements & pensée algorithmique',duration:'En parallèle de vos études',description:'Un parcours long qui s’intègre à côté des études. Histoire et philosophie de l’informatique, algorithmique fondamentale et modélisation de problèmes réels ivoiriens. L’IA comme outil de vérification, pas de délégation de la pensée.',tags:['Fondements','Algorithmique','Modélisation']},
 {label:'Parcours B · Jeunes diplômés',title:'Bootcamp compétences démontrables',duration:'6 à 12 semaines',description:'Diagnostic individuel des lacunes. Projet réel porté de bout en bout. Portfolio vérifiable. Mise en relation avec des entreprises partenaires qui recrutent sur les compétences démontrées.',tags:['Projet réel','Portfolio','Accompagnement']},
 {label:'Pour les entreprises',title:'Recrutement par compétences',duration:'Un parcours construit avec vous',description:'Vous définissez vos besoins réels. Nous formons les profils qui y correspondent. Vous cofinancez la formation et accédez en priorité aux meilleurs apprenants. Un pont structuré entre les compétences et vos besoins.',tags:['Besoins métier','Cofinancement','Recrutement']}
]
export const principles = ['Transparence par conception','Souveraineté des données','Responsabilité assumée','Indépendance de jugement','Refus de la complicité technique']
export const projects = [
 {id:'sigs',title:'Système SIGS',category:'Systèmes métier',description:'Solution complète de gestion intégrée du Sport en Côte d’Ivoire.',image:'/projects/sigs.webp',tags:['ERP','Gestion','Sport']},
 {id:'dgs',title:'Tableau de bord DGS',category:'Pilotage & données',description:'Système de gestion moderne pour optimiser les processus administratifs.',image:'/projects/dgs1.webp',tags:['Dashboard','Gestion','Administration']},
 {id:'federations',title:'Portail des Fédérations sportives',category:'Web & plateformes',description:'Plateforme web pour la gestion des Fédérations sportives.',image:'/projects/fed1.webp',tags:['Fédération','Sport','Web']},
 {id:'analytics',title:'DGS Analytics',category:'Pilotage & données',description:'Interface d’analyse avancée avec reporting en temps réel.',image:'/projects/dgs2.webp',tags:['Analytics','Reporting','BI']},
 {id:'restaurant',title:'Restaurant Digital',category:'Web & plateformes',description:'Plateforme de commande en ligne avec gestion des réservations.',image:'/projects/resto.webp',tags:['Restaurant','Commande','Réservation']},
 {id:'ecommerce',title:'E-commerce Premium',category:'Web & plateformes',description:'Boutique en ligne avec paiement intégré et gestion de stock.',image:'/projects/ecom.webp',tags:['E-commerce','Boutique','Paiement']},
 {id:'events',title:'Plateforme Événementielle',category:'Web & plateformes',description:'Solution pour la gestion et la promotion d’événements.',image:'/projects/event.webp',tags:['Événement','Billetterie','Promotion']},
 {id:'fed',title:'Tableau de bord FED',category:'Pilotage & données',description:'Interface de gestion avec tableaux de bord interactifs.',image:'/projects/feddash.webp',tags:['Dashboard','Management','UI/UX']},
 {id:'dsi',title:'Plateforme DSI',category:'Systèmes métier',description:'Interface de la direction des systèmes d’information.',image:'/projects/dsi.webp',tags:['DSI','Management','Tech']}
]
export const plans = [
 {name:'Starter',price:100000,label:'Votre présence en ligne',features:['Site vitrine 5 pages','Design responsive','SEO de base','Formulaire de contact','API simple intégrée','Hébergement 1 an','Support 3 mois']},
 {name:'Professional',price:450000,label:'Votre activité se développe',features:['Site / application jusqu’à 15 pages','Design sur mesure','SEO avancé','Animations & interactions','APIs personnalisées','Tableau de bord administrateur','Hébergement 1 an','Support 6 mois']},
 {name:'IA Premium',price:750000,label:'Des usages intelligents',features:['Tout du plan Professional','Intégration IA avancée','Chatbot intelligent','Analyse prédictive','APIs IA personnalisées','Automatisation des workflows','Formation IA incluse','Support prioritaire 1 an']},
 {name:'Enterprise',price:null,label:'Votre système, sur mesure',features:['Solution complète','Architecture sur mesure','IA & APIs avancées','Intégrations entreprise','Formation des équipes','Support prioritaire','Maintenance incluse','Engagements de service contractuels']}
]
export const subscriptions = [
 {name:'Maintenance Basic',price:25000,features:['Mises à jour de sécurité','Sauvegardes automatiques','Support par email']},
 {name:'Growth',price:45000,features:['Maintenance et ajouts','SEO mensuel','Rapports analytics','Support prioritaire']},
 {name:'Premium',price:85000,features:['Support complet','Nouvelles fonctionnalités','Optimisations','Conseil stratégique']},
 {name:'IA Premium',price:120000,features:['Maintenance IA','Mise à jour des modèles','Optimisation continue','Support expert IA']}
]
export const contact = { email: 'info@ciacems.net', location: 'Abidjan, Côte d’Ivoire' }
export const money = (value: number) => new Intl.NumberFormat('fr-CI').format(value)
