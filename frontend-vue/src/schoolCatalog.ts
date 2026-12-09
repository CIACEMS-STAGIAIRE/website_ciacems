export type CatalogFamily = 'enseignants' | 'ateliers' | 'administration' | 'certifiants'

export interface CatalogModule {
  code: string
  title: string
  family: CatalogFamily
  audience: string
  hours: number
  rate: number
  groupPrice: number
  perPerson: number
  why: string
  objective: string
  sequences: string[]
  skills: string[]
  delivers: string[]
  organization: string
  prerequisite: string
}

export const catalogFamilies: {id: CatalogFamily | 'tous'; label: string}[] = [
  {id: 'tous', label: 'Tout le catalogue'},
  {id: 'enseignants', label: 'Enseignants'},
  {id: 'ateliers', label: 'Ateliers'},
  {id: 'administration', label: 'Administration'},
  {id: 'certifiants', label: 'Certifiants'}
]

export const catalogGroups: {id: CatalogFamily; kicker: string; title: string; intro: string}[] = [
  {id: 'enseignants', kicker: 'Partie A.1 · Tronc commun', title: 'Personnel enseignant', intro: 'Six modules transversaux pour le secondaire général, technique et professionnel. Tarif standard : 35 000 FCFA de l’heure.'},
  {id: 'ateliers', kicker: 'Partie A.2 · Pôles disciplinaires', title: 'Ateliers par discipline', intro: 'Quatre approfondissements après le tronc commun. Tarif spécialisé : 45 000 FCFA de l’heure.'},
  {id: 'administration', kicker: 'Partie B · Direction et services', title: 'Personnel administratif', intro: 'Un module transversal pour tous les personnels, puis six modules par fonction. Le module de direction est au tarif spécialisé.'},
  {id: 'certifiants', kicker: 'Partie C · Projet tutoré', title: 'Parcours certifiants', intro: 'Trois parcours de 36 à 40 heures, avec projet dans l’établissement et certificat CIACEMS. Tarif : 45 000 FCFA de l’heure.'}
]

export const catalogModules: CatalogModule[] = [
  {
    code: 'ENS-01', title: 'Fondamentaux de l’IA générative pour l’enseignant', family: 'enseignants',
    audience: 'Tous les enseignants du secondaire général et technique',
    hours: 12, rate: 35000, groupPrice: 420000, perPerson: 21000,
    why: 'Vos élèves utilisent déjà l’intelligence artificielle. L’enseignant qui la maîtrise en fait un allié ; celui qui l’ignore la subit. Ce module est la porte d’entrée du catalogue.',
    objective: 'Maîtriser les usages essentiels des assistants d’IA générative, sur smartphone comme sur ordinateur, pour gagner du temps dans les tâches quotidiennes.',
    sequences: ['2 h — Principes, usages en éducation, limites et précautions', '2 h — Prise en main sur smartphone : ChatGPT, Gemini, Claude, Copilot, Meta AI', '3 h — L’art du prompt : rôle, contexte, tâche, format, contraintes', '2 h — Vérifier, corriger et adapter au contexte ivoirien', '2 h — Cahier de textes, appréciations, dictée vocale', '1 h — Évaluation des acquis et plan d’usage personnel'],
    skills: ['Utiliser au moins deux assistants IA sur son smartphone', 'Formuler un prompt exploitable en une ou deux itérations', 'Détecter une erreur et la corriger', 'Rédiger des appréciations personnalisées pour toute une classe'],
    delivers: ['Guide illustré de prise en main', 'Bibliothèque de 50 prompts', 'Plan d’usage personnel'],
    organization: '2 journées de 6 h, ou 4 demi-journées.',
    prerequisite: 'Savoir utiliser un smartphone (WhatsApp, navigation Internet).'
  },
  {
    code: 'ENS-02', title: 'Préparer ses leçons avec l’IA à partir des programmes officiels', family: 'enseignants',
    audience: 'Enseignants du secondaire général et technique, toutes disciplines',
    hours: 14, rate: 35000, groupPrice: 490000, perPerson: 24500,
    why: 'Programmes, guides d’exécution et progressions 2026-2027 évoluent. L’IA les transforme en fiches de leçons conformes à l’approche par les compétences.',
    objective: 'Concevoir rapidement des fiches de leçons conformes à l’APC et aux progressions officielles de sa discipline.',
    sequences: ['2 h — Lecture des documents DPFC : programme, guide, progression', '2 h — Interroger un PDF officiel avec l’IA', '3 h — Situations d’apprentissage contextualisées', '4 h — Fiche de leçon APC, de l’habileté à la trace écrite', '2 h — Planification hebdomadaire, trimestrielle et cahier de textes', '1 h — Validation entre pairs et évaluation des acquis'],
    skills: ['Produire une fiche de leçon conforme en moins d’une heure', 'Rédiger une situation d’apprentissage motivante', 'Planifier un trimestre avec la progression nationale', 'Contrôler la justesse d’une production de l’IA'],
    delivers: ['3 fiches de leçons de sa discipline', 'Modèles de prompts « fiche de leçon APC »', 'Répertoire des documents officiels 2026-2027'],
    organization: '2 journées de 7 h.',
    prerequisite: 'Module ENS-01, ou une pratique de base d’un assistant IA.'
  },
  {
    code: 'ENS-03', title: 'Concevoir évaluations, sujets, corrigés et barèmes avec l’IA', family: 'enseignants',
    audience: 'Enseignants du secondaire général et technique, toutes disciplines',
    hours: 14, rate: 35000, groupPrice: 490000, perPerson: 24500,
    why: 'Préparer un devoir, son corrigé et son barème prend des heures. Bien utilisée, l’IA réduit ce temps et permet d’exploiter les résultats pour remédier.',
    objective: 'Produire des évaluations conformes aux formats officiels, avec corrigés et barèmes, puis exploiter les résultats de la classe.',
    sequences: ['2 h — Formats officiels et exigences du BEPC, du BAC, du CAP et du BT', '3 h — QCM, exercices et situations à difficulté graduée', '3 h — Corrigés, barèmes et grilles critériées', '2 h — Banque d’items de l’unité pédagogique', '3 h — Correction assistée et analyse des résultats', '1 h — Évaluation des acquis'],
    skills: ['Concevoir un devoir complet avec corrigé et barème en une heure environ', 'Calibrer la difficulté selon le niveau de la classe', 'Construire une grille critériée', 'Repérer les notions non maîtrisées à partir des notes'],
    delivers: ['Un sujet complet avec corrigé et barème', 'Banque d’au moins 30 items', 'Modèle de tableur d’analyse des résultats'],
    organization: '2 journées de 7 h.',
    prerequisite: 'Module ENS-01, ou une pratique de base d’un assistant IA.'
  },
  {
    code: 'ENS-04', title: 'Créer des supports de cours visuels et interactifs', family: 'enseignants',
    audience: 'Enseignants du secondaire général et technique, toutes disciplines',
    hours: 12, rate: 35000, groupPrice: 420000, perPerson: 21000,
    why: 'Un schéma, une affiche, un quiz : des supports lisibles captent l’attention, même dans une classe de 60 élèves. Avec l’IA, ils se réalisent en minutes, sur smartphone.',
    objective: 'Concevoir des supports visuels et interactifs adaptés aux grands effectifs et à la faible connectivité.',
    sequences: ['1 h — Principes d’un support lisible : projection, affichage, photocopie', '3 h — Canva et ses fonctions IA', '2 h — Schémas, cartes mentales et infographies', '3 h — Quiz : Kahoot!, Google Forms, Plickers sans téléphone élève', '2 h — Capsules audio et vidéo sur smartphone', '1 h — Mini-projet et évaluation des acquis'],
    skills: ['Produire un diaporama ou une affiche en moins de 20 minutes', 'Transformer une leçon en carte mentale', 'Animer un quiz avec ou sans téléphone élève', 'Enregistrer une capsule vidéo de 3 minutes'],
    delivers: ['Kit de séquence : diaporama, fiche élève, quiz, capsule', 'Gabarits Canva réutilisables'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Module ENS-01 recommandé.'
  },
  {
    code: 'ENS-05', title: 'Différencier et remédier avec l’IA dans les classes à grands effectifs', family: 'enseignants',
    audience: 'Enseignants du secondaire général et technique, toutes disciplines',
    hours: 12, rate: 35000, groupPrice: 420000, perPerson: 21000,
    why: 'Classes pléthoriques, niveaux hétérogènes : préparer trois versions de chaque activité à la main est impossible. L’IA rend la différenciation et la remédiation réalistes.',
    objective: 'Mettre en œuvre une pédagogie différenciée et des remédiations efficaces malgré les effectifs.',
    sequences: ['2 h — Diagnostic rapide de l’hétérogénéité', '3 h — Activités à trois niveaux : socle, consolidation, approfondissement', '3 h — Fiches de remédiation, de soutien et de révision des examens', '2 h — Travail de groupe, tutorat et plans de travail', '1 h — Adaptations pour les élèves à besoins particuliers', '1 h — Évaluation des acquis'],
    skills: ['Concevoir et exploiter une évaluation diagnostique', 'Décliner une activité en trois niveaux', 'Produire un plan de remédiation ciblé', 'Organiser une séance en groupes avec consignes différenciées'],
    delivers: ['Évaluation diagnostique de sa discipline', 'Série d’activités à trois niveaux', 'Fiches de remédiation prêtes à l’emploi'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Module ENS-01 recommandé.'
  },
  {
    code: 'ENS-06', title: 'Classe hybride et continuité pédagogique, même hors connexion', family: 'enseignants',
    audience: 'Enseignants du secondaire général et technique, toutes disciplines',
    hours: 12, rate: 35000, groupPrice: 420000, perPerson: 21000,
    why: 'Intempéries, grèves, révisions d’examens : l’établissement qui poursuit les cours à distance rassure les familles, y compris lorsque la connexion est faible.',
    objective: 'Organiser l’enseignement hybride et la continuité pédagogique avec des outils adaptés à la faible connectivité.',
    sequences: ['1 h — Principes et scénarios d’enseignement hybride', '3 h — Google Classroom et groupes WhatsApp pédagogiques', '3 h — Parcours de révision et devoirs à correction automatique', '2 h — Kolibri, Kiwix, PhET et GeoGebra hors connexion', '2 h — Cadrer l’assistant IA de révision pour les élèves', '1 h — Évaluation des acquis'],
    skills: ['Animer une classe Classroom ou un groupe WhatsApp structuré', 'Publier un devoir corrigé automatiquement', 'Installer des ressources sans connexion', 'Rédiger une consigne d’usage de l’IA pour les révisions'],
    delivers: ['Classe virtuelle opérationnelle', 'Parcours de révision d’un chapitre', 'Kit de ressources hors connexion'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Module ENS-01 recommandé.'
  },
  {
    code: 'ATL-01', title: 'Atelier Lettres et Sciences humaines', family: 'ateliers',
    audience: 'Français, Philosophie, Histoire-Géographie, EDHC',
    hours: 12, rate: 45000, groupPrice: 540000, perPerson: 27000,
    why: 'Textes, sujets de dissertation, cartes et frises gagnent beaucoup à l’IA, à condition de préserver l’effort de pensée de l’élève.',
    objective: 'Appliquer l’IA aux exigences des disciplines littéraires et des sciences humaines, de la préparation à la correction.',
    sequences: ['3 h — Français : textes, résumé, commentaire, dissertation', '2 h — Expression écrite : grilles et rétroaction guidée', '2 h — Philosophie : problématisation et débats', '3 h — Histoire-Géographie : cartes, frises, croquis, documents', '1 h — EDHC : situations civiques et jeux de rôle', '1 h — Évaluation des acquis'],
    skills: ['Constituer un dossier de textes adaptés au niveau', 'Rédiger un sujet avec son corrigé indicatif', 'Produire une frise ou un croquis de synthèse', 'Concevoir un écrit qui résiste à la triche par l’IA'],
    delivers: ['Dossier de textes et sujets', 'Grilles critériées d’expression écrite', 'Banque de prompts disciplinaires'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Module ENS-01 ou ENS-02.'
  },
  {
    code: 'ATL-02', title: 'Atelier Mathématiques et Sciences', family: 'ateliers',
    audience: 'Mathématiques, Physique-Chimie, SVT',
    hours: 12, rate: 45000, groupPrice: 540000, perPerson: 27000,
    why: 'Exercices gradués, simulations, travaux pratiques : les sciences ont des outils puissants. L’IA se trompe parfois en calcul, et l’enseignant doit savoir la vérifier.',
    objective: 'Exploiter l’IA et les outils numériques scientifiques pour enrichir les mathématiques et les sciences expérimentales.',
    sequences: ['3 h — Exercices et problèmes contextualisés, vérification des corrigés', '2 h — GeoGebra : visualiser et manipuler', '2 h — Physique-Chimie : simulations PhET et fiches TP', '2 h — SVT : schémas, TP et fiches DPFC', '2 h — Formules, unités et graphiques au tableur', '1 h — Évaluation des acquis'],
    skills: ['Produire des exercices gradués avec corrigés vérifiés', 'Construire une figure dynamique sous GeoGebra', 'Préparer un TP par simulation lorsque le matériel manque', 'Repérer une erreur de calcul dans une réponse de l’IA'],
    delivers: ['Série d’exercices gradués avec corrigés', 'Scénario de TP avec simulation', 'Fichiers GeoGebra prêts à projeter'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Module ENS-01 ou ENS-02.'
  },
  {
    code: 'ATL-03', title: 'Atelier Langues vivantes', family: 'ateliers',
    audience: 'Anglais, Espagnol, Allemand',
    hours: 12, rate: 45000, groupPrice: 540000, perPerson: 27000,
    why: 'L’IA est un interlocuteur disponible dans la langue étudiée : un levier pour l’oral, point souvent fragile des élèves.',
    objective: 'Exploiter l’IA pour développer les compétences orales et écrites en langues vivantes.',
    sequences: ['2 h — Supports authentiques adaptés au niveau', '2 h — Compréhension orale : audios et lecture à voix haute', '3 h — Production orale, prononciation et jeux de rôle', '2 h — Vocabulaire, grammaire et fiches de mémorisation', '2 h — Production écrite : correction commentée', '1 h — Évaluation des acquis'],
    skills: ['Produire un dialogue et son audio au niveau de la classe', 'Organiser un entraînement oral avec un assistant vocal', 'Générer les fiches de vocabulaire d’une unité', 'Corriger un écrit avec des commentaires formatifs'],
    delivers: ['Unité didactique complète avec audios', 'Jeu de fiches de vocabulaire', 'Banque de prompts en langue cible'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Module ENS-01 ou ENS-02.'
  },
  {
    code: 'ATL-04', title: 'Atelier Enseignement technique et professionnel', family: 'ateliers',
    audience: 'Lycées techniques, lycées professionnels et centres de formation (séries F, G, BT, CAP, BTS)',
    hours: 12, rate: 45000, groupPrice: 540000, perPerson: 27000,
    why: 'Dossiers techniques, études de cas, épreuves pratiques : l’enseignement technique doit coller au monde professionnel, qui utilise déjà l’IA.',
    objective: 'Préparer des enseignements techniques et professionnels proches des entreprises ivoiriennes.',
    sequences: ['3 h — Dossiers techniques et fiches de travaux pratiques', '2 h — Études de cas et mises en situation', '2 h — Filières tertiaires : comptabilité, gestion, secrétariat, commerce', '2 h — Filières industrielles : schémas, notices, sécurité', '2 h — Épreuves pratiques et rapport de stage', '1 h — Évaluation des acquis'],
    skills: ['Rédiger un dossier technique ou une fiche de TP', 'Concevoir une étude de cas tirée du tissu économique local', 'Construire un exercice de gestion avec corrigé', 'Accompagner la structuration d’un rapport de stage'],
    delivers: ['Dossier technique ou fiche de TP', 'Étude de cas avec corrigé', 'Grille d’accompagnement du rapport de stage'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Module ENS-01 ou ENS-02.'
  },
  {
    code: 'TRV-01', title: 'IA responsable : éthique, intégrité, protection des données et cybersécurité', family: 'administration',
    audience: 'Direction, enseignants et administratifs',
    hours: 6, rate: 35000, groupPrice: 210000, perPerson: 10500,
    why: 'Notes, bulletins, photos, coordonnées : l’établissement manipule des données sensibles. Une fuite, une arnaque ou une fraude peut ruiner sa réputation.',
    objective: 'Adopter un usage éthique, sûr et conforme au cadre ivoirien, et doter l’établissement d’une charte.',
    sequences: ['1 h — Enjeux éthiques : biais, fiabilité, place de l’humain', '1 h 30 — Données personnelles : loi n° 2013-450 et rôle de l’ARTCI', '1 h 30 — Intégrité académique et évaluations qui résistent à la triche', '1 h — Cybersécurité : comptes, WhatsApp, hameçonnage, mobile money', '1 h — Atelier : charte d’usage de l’IA'],
    skills: ['Anonymiser des données avant de les soumettre à une IA', 'Reconnaître une tentative d’hameçonnage', 'Sécuriser ses comptes par la double authentification', 'Faire appliquer la charte IA de l’établissement'],
    delivers: ['Projet de charte d’usage', 'Fiche réflexe cybersécurité', 'Guide d’anonymisation'],
    organization: '1 journée de 6 h. Session distincte possible selon le public.',
    prerequisite: 'Aucun.'
  },
  {
    code: 'ADM-01', title: 'Piloter un établissement privé à l’ère de l’IA', family: 'administration',
    audience: 'Fondateurs, promoteurs, directeurs, proviseurs, principaux',
    hours: 12, rate: 45000, groupPrice: 540000, perPerson: 27000,
    why: 'La différence entre deux établissements privés se jouera sur l’innovation, les résultats et la rigueur de gestion. Ce module donne au dirigeant une vision et des outils de pilotage.',
    objective: 'Définir et conduire la transformation numérique de son établissement, et piloter par les données.',
    sequences: ['2 h — Enjeux, opportunités et risques pour un établissement privé', '2 h — Feuille de route : priorités, budget, calendrier', '3 h — Tableaux de bord : effectifs, résultats, recouvrement', '2 h — L’IA, assistant de direction', '2 h — Conduite du changement et valorisation auprès des familles', '1 h — Plan d’action personnalisé'],
    skills: ['Formaliser la feuille de route numérique et IA', 'Exploiter un tableau de bord hebdomadaire', 'Rédiger un rapport ou un projet d’établissement en une heure', 'Mobiliser les équipes autour de la transformation'],
    delivers: ['Feuille de route de l’établissement', 'Modèle de tableau de bord de direction', 'Plan d’action à 12 mois'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Aucun.'
  },
  {
    code: 'ADM-02', title: 'Direction des études et censorat assistés par l’IA', family: 'administration',
    audience: 'Censeurs, directeurs des études, coordonnateurs d’unités pédagogiques',
    hours: 12, rate: 35000, groupPrice: 420000, perPerson: 21000,
    why: 'Emplois du temps, progressions, conseils de classe, analyse des résultats : des tâches lourdes que l’IA et le tableur allègent.',
    objective: 'Organiser et suivre la vie pédagogique de l’établissement avec l’appui de l’IA et du tableur.',
    sequences: ['3 h — Emplois du temps et répartition des services', '2 h — Suivi des progressions et des cahiers de textes', '3 h — Statistiques et synthèses de conseil de classe', '2 h — Analyse des résultats et plans d’amélioration', '1 h — Rapports de rentrée et de fin d’année', '1 h — Évaluation des acquis'],
    skills: ['Construire un suivi des progressions par discipline et par classe', 'Produire les statistiques d’un conseil de classe', 'Identifier les classes et disciplines en difficulté', 'Rédiger un rapport pédagogique structuré'],
    delivers: ['Tableau de suivi des progressions', 'Modèle de dossier de conseil de classe', 'Modèle de rapport de fin d’année'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Pratique de base du tableur souhaitée.'
  },
  {
    code: 'ADM-03', title: 'Secrétariat et scolarité augmentés par l’IA', family: 'administration',
    audience: 'Secrétaires, agents de scolarité, assistants de direction',
    hours: 12, rate: 35000, groupPrice: 420000, perPerson: 21000,
    why: 'Courriers, inscriptions, bulletins, attestations, saisies ministérielles : le secrétariat est le cœur administratif. L’IA y fait gagner des heures chaque semaine.',
    objective: 'Gagner en rapidité et en qualité sur l’ensemble des tâches de secrétariat et de scolarité.',
    sequences: ['3 h — Courriers, notes, convocations, procès-verbaux', '2 h — Inscriptions et dossiers élèves numériques', '2 h — Bulletins, attestations et publipostage', '2 h — Contrôle des données transmises au Ministère', '2 h — Classement et archivage numérique', '1 h — Évaluation des acquis'],
    skills: ['Rédiger un courrier administratif en quelques minutes', 'Créer un formulaire d’inscription et exploiter les réponses', 'Éditer les attestations d’une classe en une opération', 'Détecter les incohérences d’un fichier élèves'],
    delivers: ['Kit de modèles de courriers', 'Formulaire d’inscription en ligne', 'Modèles de publipostage'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Pratique de base de l’ordinateur ou du smartphone.'
  },
  {
    code: 'ADM-04', title: 'Communication de l’établissement et relation avec les familles', family: 'administration',
    audience: 'Direction, chargés de communication, secrétariat',
    hours: 12, rate: 35000, groupPrice: 420000, perPerson: 21000,
    why: 'Les familles choisissent un établissement sur sa réputation et la qualité du lien avec les parents. L’IA permet de communiquer avec les moyens d’une petite équipe.',
    objective: 'Concevoir et animer la communication de l’établissement et la relation avec les familles.',
    sequences: ['1 h — Stratégie de communication d’un établissement privé', '3 h — Messages, affiches, dépliants, vidéos courtes', '3 h — WhatsApp Business et Facebook', '2 h — Campagne de rentrée et de recrutement', '2 h — Réclamations et enquêtes de satisfaction', '1 h — Évaluation des acquis'],
    skills: ['Concevoir une affiche ou une publication en moins de 20 minutes', 'Configurer un WhatsApp Business pour l’établissement', 'Planifier une campagne d’inscriptions', 'Répondre à une réclamation avec fermeté et calme'],
    delivers: ['Plan de communication annuel', 'Kit graphique Canva', 'Bibliothèque de messages aux familles'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Aucun.'
  },
  {
    code: 'ADM-05', title: 'Comptabilité, économat et recouvrement des écolages', family: 'administration',
    audience: 'Comptables, économes, caissiers, gestionnaires financiers',
    hours: 14, rate: 35000, groupPrice: 490000, perPerson: 24500,
    why: 'Le recouvrement des écolages conditionne la vie de l’établissement. Un suivi des encaissements, des relances ciblées et un tableau de bord fiable changent la trésorerie.',
    objective: 'Fiabiliser la gestion financière et améliorer le recouvrement grâce au tableur et à l’IA.',
    sequences: ['3 h — Formules et tableaux croisés avec l’aide de l’IA', '3 h — Matrice des encaissements et des impayés par classe', '2 h — Relances personnalisées et mobile money', '3 h — Budget prévisionnel, masse salariale, simulations', '2 h — Tableau de bord financier pour la direction', '1 h — Évaluation des acquis'],
    skills: ['Obtenir une formule de tableur exacte et la contrôler', 'Connaître l’état du recouvrement par classe et par élève', 'Envoyer des relances personnalisées en masse', 'Simuler l’impact d’une variation d’effectifs'],
    delivers: ['Matrice des encaissements', 'Modèle de budget prévisionnel', 'Tableau de bord financier'],
    organization: '2 journées de 7 h.',
    prerequisite: 'Pratique de base du tableur.'
  },
  {
    code: 'ADM-06', title: 'Vie scolaire : assiduité, discipline et accompagnement', family: 'administration',
    audience: 'Éducateurs, surveillants généraux, conseillers d’éducation et d’orientation',
    hours: 12, rate: 35000, groupPrice: 420000, perPerson: 21000,
    why: 'Absences, retards, incidents, lien avec les familles : une vie scolaire outillée prévient le décrochage et rassure les parents.',
    objective: 'Moderniser le suivi de l’assiduité, de la discipline et de l’accompagnement des élèves.',
    sequences: ['2 h — Suivi numérique des absences et des retards', '2 h — Rapports d’incidents, convocations, comptes rendus', '2 h — Communication avec les familles et entretiens difficiles', '2 h — Statistiques pour les conseils de classe', '3 h — Harcèlement, cyberharcèlement, orientation', '1 h — Évaluation des acquis'],
    skills: ['Tenir un registre d’absences et alerter les familles le jour même', 'Rédiger un rapport d’incident objectif', 'Présenter les indicateurs d’assiduité au conseil', 'Mener une action de prévention du cyberharcèlement'],
    delivers: ['Registre numérique d’assiduité', 'Modèles de rapports et de convocations', 'Kit de prévention du cyberharcèlement'],
    organization: '2 journées de 6 h.',
    prerequisite: 'Aucun.'
  },
  {
    code: 'PRC-01', title: 'Parcours certifiant « Référent IA de l’établissement »', family: 'certifiants',
    audience: '1 à 3 enseignants ou cadres pédagogiques désignés par la direction',
    hours: 40, rate: 45000, groupPrice: 1800000, perPerson: 90000,
    why: 'Former tout le personnel est un début. Le référent IA garde la compétence dans la maison : il accompagne ses collègues, anime les ateliers internes et fait vivre la charte.',
    objective: 'Piloter, animer et pérenniser l’usage pédagogique de l’IA dans son établissement.',
    sequences: ['6 h — Usages avancés, automatisations, IA hors connexion', '6 h — Scénariser une séquence numérique complète', '6 h — Animer une formation entre pairs', '4 h — Veille et évaluation des outils', '4 h — Charte, gouvernance des données, conduite du changement', '10 h — Projet tutoré : plan de déploiement', '4 h — Soutenance et certification'],
    skills: ['Animer un atelier IA de 2 heures pour ses collègues', 'Évaluer un outil selon des critères pédagogiques, techniques et juridiques', 'Piloter le plan de déploiement', 'Accompagner un collègue en difficulté avec le numérique'],
    delivers: ['Plan de déploiement de l’IA', 'Kit d’animation pour les collègues', 'Certificat CIACEMS « Référent IA »'],
    organization: '5 journées de 6 h et 10 h de projet tutoré dans l’établissement.',
    prerequisite: 'Modules ENS-01 et ENS-02, ou une pratique confirmée de l’IA.'
  },
  {
    code: 'PRC-02', title: 'Parcours certifiant « Administration 100 % numérique »', family: 'certifiants',
    audience: 'Secrétariat, scolarité, économat, vie scolaire et direction',
    hours: 36, rate: 45000, groupPrice: 1620000, perPerson: 81000,
    why: 'Dossiers égarés, encaissements difficiles à rapprocher, informations éparpillées : numériser les processus fait gagner du temps, de l’argent et de la crédibilité.',
    objective: 'Numériser les processus administratifs et financiers et les relier par des tableaux de bord partagés.',
    sequences: ['4 h — Cartographie des processus', '6 h — Inscriptions et réinscriptions en ligne', '4 h — Circuit des courriers et archivage électronique', '6 h — Encaissements, mobile money et rapprochements', '6 h — Tableaux de bord partagés entre services', '4 h — Automatisations : formulaires, publipostage, notifications', '6 h — Projet tutoré, soutenance et certification'],
    skills: ['Décrire et optimiser un processus administratif', 'Déployer les inscriptions en ligne', 'Rapprocher les encaissements d’une période', 'Partager un tableau de bord entre plusieurs services'],
    delivers: ['Cartographie des processus', 'Dispositif d’inscription en ligne', 'Tableaux de bord partagés', 'Certificat CIACEMS'],
    organization: '6 journées de 6 h, dont le projet tutoré.',
    prerequisite: 'Pratique de base de l’ordinateur et du tableur.'
  },
  {
    code: 'PRC-03', title: 'Parcours certifiant « Concepteur de ressources numériques et e-learning »', family: 'certifiants',
    audience: 'Enseignants volontaires, référents numériques, animateurs d’unités pédagogiques',
    hours: 36, rate: 45000, groupPrice: 1620000, perPerson: 81000,
    why: 'Une banque de cours en ligne propre à l’établissement sert les révisions, le rattrapage et la continuité pédagogique. Ce patrimoine reste acquis à l’école.',
    objective: 'Concevoir, produire et diffuser des ressources numériques et des cours en ligne de l’établissement.',
    sequences: ['4 h — Scénariser un cours à partir du programme officiel', '8 h — Capsules vidéo et audio sur smartphone', '6 h — Exerciseurs, quiz et évaluations en ligne', '6 h — Diffusion : Classroom en ligne, Kolibri hors connexion', '4 h — Banque de ressources : droits, classement, partage', '6 h — Projet tutoré : un chapitre complet', '2 h — Présentation et certification'],
    skills: ['Scénariser un chapitre en ressources numériques', 'Produire une capsule vidéo pédagogique', 'Publier un parcours accessible en ligne et hors connexion', 'Documenter une banque de ressources partagée'],
    delivers: ['Un chapitre en ligne : capsules, quiz, évaluation', 'Banque de ressources structurée', 'Certificat CIACEMS'],
    organization: '6 journées de 6 h, dont le projet tutoré.',
    prerequisite: 'Modules ENS-01 et ENS-04, ou une pratique équivalente.'
  }
]

export const catalogPacks = [
  {name: 'Pack Démarrage IA', hours: '18 h', discount: '10 %', price: 567000, instead: 630000, pitch: 'Lancer le corps enseignant : les fondamentaux et les règles d’un usage responsable.', content: 'ENS-01, TRV-01'},
  {name: 'Pack Enseignant augmenté', hours: '58 h', discount: '15 %', price: 1725500, instead: 2030000, pitch: 'Le cœur du métier : préparer, évaluer, illustrer, en toute sécurité.', content: 'ENS-01, ENS-02, ENS-03, ENS-04, TRV-01'},
  {name: 'Pack Administration connectée', hours: '56 h', discount: '15 %', price: 1768000, instead: 2080000, pitch: 'Direction, secrétariat, communication et économat au même niveau.', content: 'ADM-01, ADM-03, ADM-04, ADM-05, TRV-01'},
  {name: 'Pack Établissement IA 360°', hours: '166 h', discount: '20 %', price: 5160000, instead: 6450000, pitch: 'La transformation complète : enseignants, un atelier disciplinaire, administration et un référent IA certifié.', content: 'ENS-01 à ENS-04, TRV-01, un atelier au choix, ADM-01, ADM-03, ADM-04, ADM-05, PRC-01'}
]

export const catalogGains: [string, string, string, string][] = [
  ['Préparer une fiche de leçon complète (APC)', '2 h', '45 min', '− 62 %'],
  ['Concevoir un devoir avec corrigé et barème', '3 h', '1 h', '− 67 %'],
  ['Rédiger les appréciations d’une classe de 50 élèves', '2 h', '40 min', '− 67 %'],
  ['Préparer des exercices de remédiation sur trois niveaux', '1 h 30', '30 min', '− 67 %'],
  ['Rédiger un courrier ou une note administrative', '45 min', '15 min', '− 67 %'],
  ['Préparer les statistiques d’un conseil de classe', '3 h', '45 min', '− 75 %'],
  ['Relancer 100 familles en retard de paiement', '8 h', '1 h', '− 88 %']
]

export const catalogEngagements = [
  ['Référentiels officiels', 'Programmes, guides d’exécution, progressions 2026-2027 et formats d’évaluation de la DPFC.'],
  ['Smartphone d’abord', 'Tout se fait sur le téléphone du participant. Des solutions existent pour la faible connexion et le hors-ligne.'],
  ['Outils gratuits', 'Aucun abonnement n’est imposé à l’établissement.'],
  ['Dans vos murs', 'Mercredis après-midi, samedis, journées pédagogiques ou congés scolaires.'],
  ['70 % de pratique', 'Chacun travaille sur ses leçons, ses classes et ses dossiers, et repart avec des productions utilisables.'],
  ['Usage responsable', 'Protection des données, intégrité académique et cybersécurité, approfondies dans TRV-01.']
]

export const cataloguePdf = '/formations/CIACEMS_Catalogue_Formations_IA_Education_2026-2027.pdf'
export const plaquettePdf = '/formations/CIACEMS_Plaquette_Formations_IA_2026-2027.pdf'
