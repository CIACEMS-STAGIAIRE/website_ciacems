// Editorial source: frontend/src/views/public/Accueil.tsx, branch frontend,
// commit 86666e7dd0936181b233ff31fc24f432e447dfad.
// Published projects and prices: ciacems.net, consulted 2026-10-17.
export const offers = [
 {title:'Audit & Architecture SI',short:'Comprendre. Structurer.',description:'Nous analysons votre organisation, cartographions vos flux d’information et identifions les dysfonctionnements structurels. Nous concevons une architecture cible adaptée à vos réalités, avant toute ligne de code.',tags:['Diagnostic','Modélisation','Architecture','Recommandation'],deliverable:'Une vision claire de votre système et une feuille de route documentée.'},
 {title:'Ingénierie & Intégration',short:'Concevoir. Construire.',description:'Conception et développement de systèmes sur mesure. Intégration de systèmes existants en silos. APIs, interopérabilité, déploiement sécurisé. Nous construisons ce que nous avons d’abord pensé.',tags:['Développement','API','DevOps','Sécurité'],deliverable:'Un système documenté, testé et intégré à votre environnement.'},
 {title:'Formation & Accompagnement',short:'Transmettre. Autonomiser.',description:'Transfert de compétences, montée en compétences de vos équipes et coaching technique. Nous visons l’autonomie : comprendre votre système, le maîtriser et le faire évoluer.',tags:['Coaching','Formation','Mentorat','Support'],deliverable:'Des équipes capables de prendre pleinement possession de leurs outils.'}
]
export const expertises = [
 {id:'architecture',title:'Architecture & Conseil',benefit:'Décider à partir d’une vision claire de votre système.',description:'Nous analysons votre organisation et vos flux d’information, puis concevons une architecture cible adaptée à vos réalités, avant toute ligne de code.',services:['Diagnostic de l’existant et des flux','Modélisation des données et des processus','Architecture cible et feuille de route'],link:{to:'/services',label:'Découvrir l’offre conseil'}},
 {id:'logiciels',title:'Logiciels & Intégration',benefit:'Des outils métier qui fonctionnent avec vos systèmes existants.',description:'Conception et développement sur mesure, intégration des applications aujourd’hui en silos, déploiement sécurisé et maintenance.',services:['Plateformes web, applications mobiles et systèmes métier','APIs et interopérabilité','Déploiement, exploitation et maintenance'],link:{to:'/realisations',label:'Voir les réalisations'}},
 {id:'ia',title:'IA & Automatisation',benefit:'Automatiser les tâches répétitives, sans perdre le contrôle.',description:'Des usages ciblés, intégrés à vos applications : assistants, analyse et automatisation des processus, guidés par le jugement d’ingénierie.',services:['Assistants conversationnels reliés à vos contenus','Automatisation des workflows','APIs d’IA intégrées à vos outils'],link:{to:'#ia',label:'Voir notre approche de l’IA'}},
 {id:'formation',title:'Formation & Transfert',benefit:'Des équipes autonomes pour faire évoluer leurs outils.',description:'Transfert de compétences, documentation et coaching technique : votre système doit pouvoir vous appartenir pleinement.',services:['Documentation et formation des utilisateurs','Coaching technique des équipes','Formations IA pour les établissements scolaires'],link:{to:'/formations',label:'Découvrir les formations'}}
]
// Figures supplied by CIACEMS on 2026-10-27.
export const stats = [
 {value:5,prefix:'+',suffix:'',label:'ans d’expérience'},
 {value:100,prefix:'+',suffix:'',label:'clients satisfaits'},
 {value:20,prefix:'+',suffix:'',label:'technologies maîtrisées'},
 {value:24,prefix:'',suffix:'/7',label:'assistance et suivi'}
]
export const aiUses = [
 {title:'Dans notre ingénierie',description:'Nous utilisons l’IA pour amplifier notre travail de conception et de développement. Chaque production est relue, testée et validée par un ingénieur : le jugement reste humain.',points:['Assistance à la conception et au développement','Relecture, tests et validation par l’équipe']},
 {title:'Dans vos outils métier',description:'Nous intégrons des fonctions d’IA à vos applications là où elles réduisent un travail répétitif, avec des contrôles et des droits adaptés à chaque rôle.',points:['Assistants et automatisation des workflows','APIs d’IA connectées à vos applications']}
]
export const commitments = [
 ['Documentation','Chaque système livré est documenté pour être compris, exploité et repris.'],
 ['Maîtrise des données','Vos données restent les vôtres : leur organisation et leur accès sont définis avec vous.'],
 ['Transparence par conception','Les choix techniques et leurs limites sont expliqués, pas dissimulés.'],
 ['Déploiement sécurisé','La mise en service et l’exploitation font partie du travail, pas d’un après.'],
 ['Transfert de compétences','Vos équipes sont formées pour maîtriser et faire évoluer leurs outils.']
]
export const method = [
 {title:'Cadrage',step:'Cadrer',summary:'Comprendre votre organisation, vos contraintes et vos objectifs, puis construire avec vous le cahier des charges.',deliverable:'Périmètre et priorités',description:'Immersion dans votre organisation. Nous posons les bonnes questions et construisons avec vous le cahier des charges.',output:'Contexte · Objectifs · Périmètre'},
 {title:'Modélisation',step:'Concevoir',summary:'Formaliser les flux, les données et les contraintes avant le développement.',deliverable:'Architecture et modèle de données',description:'Formalisation des flux, des données et des contraintes. Le système existe sur papier avant d’exister en code.',output:'Flux · Données · Architecture'},
 {title:'Construction',step:'Construire et déployer',summary:'Développer par itérations documentées et testées, jusqu’à la mise en service dans votre environnement.',deliverable:'Solution testée et mise en service',description:'Développement itératif, documenté et testé. L’IA amplifie notre travail ; le jugement d’ingénierie reste humain.',output:'Itérations · Tests · Déploiement'},
 {title:'Transfert',step:'Transmettre',summary:'Former vos équipes et documenter le système pour qu’il vous appartienne pleinement.',deliverable:'Documentation et formation',description:'Formation de vos équipes et documentation. Votre système doit pouvoir vous appartenir pleinement.',output:'Documentation · Formation · Autonomie'}
]
export const tracks = [
 {label:'Parcours A · Étudiants en cursus',audience:'Étudiants',title:'Fondements & pensée algorithmique',skills:['Algorithmique fondamentale','Modélisation de problèmes réels','L’IA comme outil de vérification'],example:'Modéliser un problème réel ivoirien avant d’en coder la solution.',duration:'En parallèle de vos études',description:'Un parcours long qui s’intègre à côté des études. Histoire et philosophie de l’informatique, algorithmique fondamentale et modélisation de problèmes réels ivoiriens. L’IA comme outil de vérification, pas de délégation de la pensée.',tags:['Fondements','Algorithmique','Modélisation']},
 {label:'Parcours B · Jeunes diplômés',audience:'Jeunes diplômés',title:'Bootcamp compétences démontrables',skills:['Diagnostic individuel des lacunes','Conduite d’un projet de bout en bout','Portfolio vérifiable'],example:'Un projet réel porté de bout en bout, versé à votre portfolio.',duration:'6 à 12 semaines',description:'Diagnostic individuel des lacunes. Projet réel porté de bout en bout. Portfolio vérifiable. Mise en relation avec des entreprises partenaires qui recrutent sur les compétences démontrées.',tags:['Projet réel','Portfolio','Accompagnement']},
 {label:'Pour les entreprises',audience:'Entreprises',title:'Recrutement par compétences',skills:['Compétences définies selon vos besoins réels','Formation des profils correspondants','Accès prioritaire aux apprenants'],example:'Un parcours construit avec vous à partir de vos besoins métier.',duration:'Un parcours construit avec vous',description:'Vous définissez vos besoins réels. Nous formons les profils qui y correspondent. Vous cofinancez la formation et accédez en priorité aux meilleurs apprenants. Un pont structuré entre les compétences et vos besoins.',tags:['Besoins métier','Cofinancement','Recrutement']}
]
export const principles = ['Transparence par conception','Souveraineté des données','Responsabilité assumée','Indépendance de jugement','Refus de la complicité technique']
export interface Project {
 id:string;title:string;category:string;description:string;image:string;tags:string[]
 sector?:string;thumb?:string;size?:[number,number];alt?:string;featured?:boolean
 need?:string;scope?:string;delivered?:string[];links?:{href:string;label:string}[];gallery?:{image:string;alt:string}[]
}
// Public pages consulted on 2026-10-27. Credits quoted in `scope` appear in each site footer.
export const projects: Project[] = [
 {id:'sigs',title:'SIGS',sector:'Sport · Administration publique',category:'Systèmes métier',featured:true,description:'Système d’Information et de Gestion du Sport : portail public, espaces des fédérations et tableau de bord de la DGSVF.',image:'/projects/sigs-portail.webp',thumb:'/projects/sigs-portail-720.webp',size:[1440,647],alt:'Page d’accueil du portail SIGS : « Le sport ivoirien, désormais connecté et digitalisé »',tags:['Gestion','Sport','Tableaux de bord'],need:'Centraliser la gestion des clubs, des fédérations, des ligues et des athlètes, et donner à l’administration du sport des tableaux de bord de suivi.',scope:'Réalisation de la plateforme : portail public et espaces de gestion. CIACEMS est crédité sur le site public.',delivered:['Portail public d’information et d’accès aux services','Espaces fédérations : ligues, clubs, athlètes, licences et compétitions','Tableau de bord DGSVF : structures, demandes, rapports d’activité et couverture territoriale'],links:[{href:'https://ms-sigs.org/',label:'ms-sigs.org'}],gallery:[{image:'/projects/sigs-dgsvf-720.webp',alt:'Vue d’ensemble du tableau de bord DGSVF du SIGS : fédérations, ligues, clubs, athlètes et licences'},{image:'/projects/fed1-720.webp',alt:'Tableau de bord d’une fédération dans le SIGS'},{image:'/projects/dgs2.webp',alt:'Graphiques du tableau de bord DGSVF : répartition des fédérations et évolution des athlètes'},{image:'/projects/feddash.webp',alt:'Écran de gestion d’une fédération dans le SIGS'}]},
 {id:'egrenier',title:'E-Grenier',sector:'Agriculture · Commercialisation du vivrier',category:'Web & plateformes',featured:true,description:'Marché vivrier en ligne de l’OCPV : enrôlement des producteurs, contrôle des lots avant publication, commande et suivi d’achat.',image:'/projects/egrenier.webp',thumb:'/projects/egrenier-720.webp',size:[1440,772],alt:'Page d’accueil d’E-Grenier : « Votre marché vivrier, à portée de main »',tags:['Vivrier','Marché en ligne','PWA'],need:'Rapprocher producteurs, coopératives et acheteurs du vivrier, avec un contrôle des lots par l’OCPV avant leur mise en vente.',scope:'Réalisation de la plateforme, mentionnée « Réalisation CIACEMS IT » sur le site public.',delivered:['Parcours producteur : enrôlement vérifié et déclaration des récoltes','Contrôle des lots et publication par les agents habilités','Marché, commande et suivi d’achat, application web installable (PWA)'],links:[{href:'https://egrenier.ci/',label:'egrenier.ci'}]},
 {id:'hambol',title:'Conseil régional du Hambol',sector:'Collectivité territoriale',category:'Pilotage & données',featured:true,description:'Site institutionnel et SIGPT, système intégré de gestion des programmes triennaux : programmes, projets, validations et documents.',image:'/projects/hambol-site.webp',thumb:'/projects/hambol-site-720.webp',size:[1440,649],alt:'Page d’accueil du site du Conseil régional du Hambol : « Le Hambol avance avec ses territoires »',tags:['Collectivité','Pilotage','Validation'],need:'Informer les populations sur l’action régionale et piloter les programmes triennaux d’investissement, de la planification à la validation des projets.',scope:'Site institutionnel et plateforme SIGPT-Hambol, tous deux mentionnés « Développé par CIACEMS IT ».',delivered:['Site institutionnel : la région, l’agenda, les actions publiques et la médiathèque','SIGPT : programmes, projets, validations, documents et pilotage','Accès à la plateforme réservé aux acteurs habilités du Conseil régional'],links:[{href:'https://crh-ci.org/',label:'crh-ci.org'},{href:'https://gestion.crh-ci.org/',label:'gestion.crh-ci.org'}],gallery:[{image:'/projects/hambol-sigpt-720.webp',alt:'Page d’accès de SIGPT-Hambol, système intégré de gestion des programmes triennaux'}]},
 {id:'cpvoman',title:'Collège Privé Voman',sector:'Éducation',category:'Web & plateformes',featured:true,description:'Site du Collège Privé Voman de Luenoufla : vie de l’établissement, admissions, vie académique et espaces dédiés aux parents et aux équipes.',image:'/projects/cpvoman.webp',thumb:'/projects/cpvoman-720.webp',size:[1440,650],alt:'Page d’accueil du site du Collège Privé Voman',tags:['Éducation','Site institutionnel','Admissions'],scope:'Site mentionné « Développé par Ciacems Technologies ».',delivered:['Présentation de l’établissement et de la vie scolaire','Parcours d’inscription et d’admission','Espaces parents, partenaires, enseignants et administration'],links:[{href:'https://cpvoman.net/',label:'cpvoman.net'}]},
 {id:'vendeursenlive',title:'VendeursEnLive',sector:'Commerce en ligne',category:'Web & plateformes',featured:true,description:'Place de marché des vendeurs en live : catalogue de vendeurs, recherche par catégorie et par prix, achats et administration des commandes.',image:'/projects/vendeursenlive.webp',thumb:'/projects/vendeursenlive-720.webp',size:[1440,649],alt:'Catalogue des vendeurs de VendeursEnLive, avec filtres par catégorie et par prix',tags:['Marketplace','Catalogue','Commandes'],scope:'Service mentionné « Un service exploité par CIACEMS ».',delivered:['Catalogue de vendeurs et recherche par spécialité, prix ou produit','Filtres par catégorie et par gamme de prix','Suivi des achats et administration des commandes'],links:[{href:'https://vendeursenlive.shop/',label:'vendeursenlive.shop'}]},
 {id:'ledondesoi',title:'ONG Le Don de Soi',sector:'Solidarité',category:'Web & plateformes',featured:true,description:'Site de l’ONG Le Don de Soi : actions, bénéficiaires, actualités et gouvernance, avec des parcours pour devenir bénévole ou faire un don.',image:'/projects/ledondesoi.webp',thumb:'/projects/ledondesoi-720.webp',size:[1440,649],alt:'Page d’accueil du site de l’ONG Le Don de Soi',tags:['ONG','Site institutionnel','Dons'],delivered:['Présentation des actions et des bénéficiaires','Actualités et gouvernance','Parcours bénévolat et don, site bilingue'],links:[{href:'https://ledondesoi.org/',label:'ledondesoi.org'}]},
 {id:'babibistro',title:'Babi Bistro',sector:'Restauration',category:'Web & plateformes',featured:true,description:'Site du restaurant Babi Bistro : menu, plats, commande en ligne, vente à emporter et réservation de table.',image:'/projects/babibistro.webp',thumb:'/projects/babibistro-720.webp',size:[1440,646],alt:'Page d’accueil du site du restaurant Babi Bistro',tags:['Restaurant','Commande','Réservation'],delivered:['Menu et présentation des plats','Commande en ligne et vente à emporter','Réservation de table et offres entreprises'],links:[{href:'https://babibistro.ci/',label:'babibistro.ci'}]},
 {id:'antigoumin',title:'AntiGoumin',sector:'Service numérique grand public',category:'Web & plateformes',featured:true,description:'Registre de confiance en ligne : vérification d’un numéro, déclarations et demandes de transparence, avec paiement Mobile Money.',image:'/projects/antigoumin.webp',thumb:'/projects/antigoumin-720.webp',size:[1440,650],alt:'Page d’accueil d’AntiGoumin',tags:['Service en ligne','Mobile Money','Vérification'],delivered:['Vérification d’un numéro ivoirien','Déclarations et demandes de transparence','Paiement par Mobile Money et offre par abonnement'],links:[{href:'https://antigoumin.live/',label:'antigoumin.live'}]},
 {id:'dsi',title:'Plateforme DSI',category:'Systèmes métier',description:'Interface de la direction des systèmes d’information.',image:'/projects/dsi.webp',tags:['DSI','Management','Tech']},
 {id:'restaurant',title:'Restaurant Digital',category:'Web & plateformes',description:'Plateforme de commande en ligne avec gestion des réservations.',image:'/projects/resto.webp',tags:['Restaurant','Commande','Réservation']},
 {id:'ecommerce',title:'E-commerce Premium',category:'Web & plateformes',description:'Boutique en ligne avec paiement intégré et gestion de stock.',image:'/projects/ecom.webp',tags:['E-commerce','Boutique','Paiement']},
 {id:'events',title:'Plateforme Événementielle',category:'Web & plateformes',description:'Solution pour la gestion et la promotion d’événements.',image:'/projects/event.webp',tags:['Événement','Billetterie','Promotion']}
]
export const plans = [
 {name:'Starter',price:100000,label:'Votre présence en ligne',features:['Site vitrine 5 pages','Design responsive','SEO de base','Formulaire de contact','API simple intégrée','Hébergement 1 an','Support 3 mois']},
 {name:'Professional',price:450000,label:'Votre activité se développe',features:['Site / application jusqu’à 15 pages','Développement mobile','Design sur mesure','SEO avancé','Animations & interactions','APIs personnalisées','Tableau de bord administrateur','Hébergement 1 an','Support 6 mois']},
 {name:'IA Premium',price:750000,label:'Des usages intelligents',features:['Tout du plan Professional','Intégration IA avancée','Chatbot intelligent','Analyse prédictive','APIs IA personnalisées','Automatisation des workflows','Formation IA incluse','Support prioritaire 1 an']},
 {name:'Enterprise',price:null,label:'Votre système, sur mesure',features:['Solution complète web et mobile','Architecture sur mesure','IA & APIs avancées','Intégrations entreprise','Formation des équipes','Support prioritaire','Maintenance incluse','Engagements de service contractuels']}
]
export const subscriptions = [
 {name:'Maintenance Basic',price:25000,features:['Mises à jour de sécurité','Sauvegardes automatiques','Support par email']},
 {name:'Growth',price:45000,features:['Maintenance et ajouts','SEO mensuel','Rapports analytics','Support prioritaire']},
 {name:'Premium',price:85000,features:['Support complet','Nouvelles fonctionnalités','Optimisations','Conseil stratégique']},
 {name:'IA Premium',price:120000,features:['Maintenance IA','Mise à jour des modèles','Optimisation continue','Support expert IA']}
]
// Listed on the FDFP register as of 2026-10-14 (consulted 2026-10-27).
export const fdfp = {
 url: 'https://fdfp.ci/liste-des-operateurs-de-formation-habilites/',
 domains: ['Management, gestion d’entreprise et entrepreneuriat','Spécialités plurivalentes de l’informatique','Spécialités plurivalentes des échanges et de la gestion']
}
export const contact = {
  email: 'info@ciacems.net',
  emailSecondary: 'itciacems@gmail.com',
  phones: [
    { display: '+225 27 22 30 08 40', tel: 'tel:+2252722300840' },
    { display: '+225 07 97 96 93 94', tel: 'tel:+2250797969394' },
  ],
  whatsapp: '+2250797969394',
  whatsappDisplay: '+225 07 97 96 93 94',
  whatsappUrl: 'https://wa.me/2250797969394',
  addressLines: [
    'Cocody Angré 8ème tranche',
    'Cité Ève / CNPS',
    'Immeuble Bleuet I09, 3ème étage, porte 104',
    '09 BP 3815 Abidjan 09',
  ],
  location: 'Abidjan, Côte d’Ivoire',
  mapUrl: 'https://share.google/7VaPWzhqin2zY3qqh',
  mapEmbed:
    'https://www.google.com/maps?q=Immeuble+Bleuet+I09%2C+Cit%C3%A9+%C3%88ve+CNPS%2C+Cocody+Angr%C3%A9%2C+Abidjan&output=embed',
}
export const money = (value: number) => new Intl.NumberFormat('fr-CI').format(value)
