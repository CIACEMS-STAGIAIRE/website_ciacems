import { useEffect, useRef, useState } from 'react';
import { Link } from 'react-router-dom';
import { Icon } from '@iconify-icon/react';
import '@/assets/styles/formations.css';
import { NavbarBrand } from '../components/Navbar';
import { Paginator } from '../components/Paginator';

interface Formation {
    id: number;
    title: string;
    category: string;
    description: string;
    duration: string;
    level: number;
    levelLabel: string;
    languages: string[];
    image: string;
}

const formationsData: Formation[] = [
    {
        id: 1,
        title: 'HTML & CSS Fondamentaux',
        category: 'web',
        description: 'Maîtrisez les bases du web : structure sémantique, flexbox, grid et responsive design.',
        duration: '30h',
        level: 1,
        levelLabel: 'Débutant',
        languages: ['HTML5', 'CSS3', 'Sass'],
        image: 'https://picsum.photos/seed/html-css-course/800/450.jpg'
    },
    {
        id: 2,
        title: 'JavaScript Avancé',
        category: 'web',
        description: 'ES6+, async/await, closures, prototypage et design patterns modernes.',
        duration: '50h',
        level: 3,
        levelLabel: 'Intermédiaire',
        languages: ['JavaScript', 'TypeScript', 'Node.js'],
        image: 'https://picsum.photos/seed/javascript-course/800/450.jpg'
    },
    {
        id: 3,
        title: 'React & Next.js',
        category: 'web',
        description: 'SSR, SSG, API routes, state management et déploiement d\'applications production-ready.',
        duration: '70h',
        level: 4,
        levelLabel: 'Avancé',
        languages: ['React', 'Next.js', 'TypeScript', 'Tailwind'],
        image: 'https://picsum.photos/seed/react-nextjs-course/800/450.jpg'
    },
    {
        id: 4,
        title: 'Flutter Cross-Platform',
        category: 'mobile',
        description: 'Créez des applications iOS et Android avec un seul codebase Dart.',
        duration: '60h',
        level: 3,
        levelLabel: 'Intermédiaire',
        languages: ['Dart', 'Flutter', 'Firebase'],
        image: 'https://picsum.photos/seed/flutter-mobile-course/800/450.jpg'
    },
    {
        id: 5,
        title: 'React Native',
        category: 'mobile',
        description: 'Développez des apps mobiles natives avec React, Expo et les bridges natifs.',
        duration: '55h',
        level: 4,
        levelLabel: 'Avancé',
        languages: ['React Native', 'Expo', 'TypeScript'],
        image: 'https://picsum.photos/seed/react-native-dev/800/450.jpg'
    },
    {
        id: 6,
        title: 'Swift & iOS Natif',
        category: 'mobile',
        description: 'SwiftUI, UIKit, CoreData et publication sur l\'App Store de A à Z.',
        duration: '80h',
        level: 5,
        levelLabel: 'Expert',
        languages: ['Swift', 'SwiftUI', 'Xcode'],
        image: 'https://picsum.photos/seed/swift-ios-native/800/450.jpg'
    },
    {
        id: 7,
        title: 'UI/UX Design',
        category: 'design',
        description: 'Design thinking, wireframing, prototypage et tests utilisateurs.',
        duration: '35h',
        level: 2,
        levelLabel: 'Initié',
        languages: ['Figma', 'Principle', 'Miro'],
        image: 'https://picsum.photos/seed/uiux-design-course/800/450.jpg'
    },
    {
        id: 8,
        title: 'Design Systems',
        category: 'design',
        description: 'Construisez des systèmes scalables : tokens, composants et documentation vivante.',
        duration: '45h',
        level: 4,
        levelLabel: 'Avancé',
        languages: ['Figma', 'Storybook', 'Tokens Studio'],
        image: 'https://picsum.photos/seed/design-system-figma/800/450.jpg'
    },
    {
        id: 9,
        title: 'Python & Data Science',
        category: 'data',
        description: 'Analyse de données, visualisation et statistiques avec l\'écosystème Python.',
        duration: '65h',
        level: 3,
        levelLabel: 'Intermédiaire',
        languages: ['Python', 'Pandas', 'Matplotlib', 'Jupyter'],
        image: 'https://picsum.photos/seed/python-data-science/800/450.jpg'
    },
    {
        id: 10,
        title: 'Machine Learning',
        category: 'data',
        description: 'Réseaux de neurones, deep learning, NLP et déploiement de modèles IA.',
        duration: '90h',
        level: 5,
        levelLabel: 'Expert',
        languages: ['Python', 'TensorFlow', 'PyTorch', 'scikit-learn'],
        image: 'https://picsum.photos/seed/machine-learning-ai/800/450.jpg'
    },
    {
        id: 11,
        title: 'DevOps & CI/CD',
        category: 'devops',
        description: 'Docker, GitHub Actions, pipelines automatisés et infrastructure as code.',
        duration: '45h',
        level: 4,
        levelLabel: 'Avancé',
        languages: ['Docker', 'GitHub Actions', 'Terraform'],
        image: 'https://picsum.photos/seed/devops-cicd-pipeline/800/450.jpg'
    },
    {
        id: 12,
        title: 'Cloud AWS',
        category: 'devops',
        description: 'Architecture cloud, EC2, S3, Lambda, RDS et préparation à la certification.',
        duration: '75h',
        level: 5,
        levelLabel: 'Expert',
        languages: ['AWS', 'Lambda', 'CloudFormation', 'EC2'],
        image: 'https://picsum.photos/seed/aws-cloud-cert/800/450.jpg'
    }
];

const categories = [
    { id: 'all', label: 'Toutes', color: '#ffffff' },
    { id: 'web', label: 'Web', color: '#4ade80' },
    { id: 'mobile', label: 'Mobile', color: '#60a5fa' },
    { id: 'design', label: 'Design', color: '#f472b6' },
    { id: 'data', label: 'Data & IA', color: '#c084fc' },
    { id: 'devops', label: 'DevOps', color: '#fb923c' }
];

const levelConfig = {
    1: { label: 'Débutant', color: '#4ade80', class: 'level-debutant' },
    2: { label: 'Initié', color: '#facc15', class: 'level-initie' },
    3: { label: 'Intermédiaire', color: '#fb923c', class: 'level-intermediaire' },
    4: { label: 'Avancé', color: '#f87171', class: 'level-avance' },
    5: { label: 'Expert', color: '#c084fc', class: 'level-expert' }
};

export function Formations() {
    const [isVisible, setIsVisible] = useState(false);
    const [activeFilter, setActiveFilter] = useState('all');
    const [counters, setCounters] = useState({ formations: 0, categories: 0, students: 0 });
    const [startIndex, setStartIndex] = useState(0);
    const [endIndex, setEndIndex] = useState(8); // 8 éléments par défaut (2 lignes de 4)
    const [rowsPerPage] = useState(8);

    const heroRef = useRef<HTMLDivElement>(null);
    const observerRefs = useRef<(HTMLDivElement | null)[]>([]);

    useEffect(() => {
        // Hero observer
        const heroObserver = new IntersectionObserver(
            ([entry]) => {
                if (entry.isIntersecting) {
                    setIsVisible(true);
                }
            },
            { threshold: 0.1 }
        );

        if (heroRef.current) {
            heroObserver.observe(heroRef.current);
        }

        return () => heroObserver.disconnect();
    }, []);

    useEffect(() => {
        if (isVisible) {
            const animateCounter = (target: number, key: keyof typeof counters) => {
                let current = 0;
                const duration = 2000;
                const startTime = performance.now();

                const animate = (currentTime: number) => {
                    const elapsed = currentTime - startTime;
                    const progress = Math.min(elapsed / duration, 1);
                    const eased = 1 - Math.pow(1 - progress, 4);

                    current = target * eased;
                    setCounters(prev => ({ ...prev, [key]: Math.round(current) }));

                    if (progress < 1) {
                        requestAnimationFrame(animate);
                    } else {
                        setCounters(prev => ({ ...prev, [key]: target }));
                    }
                };

                requestAnimationFrame(animate);
            };

            animateCounter(12, 'formations');
            animateCounter(5, 'categories');
            animateCounter(350, 'students');
        }
    }, [isVisible]);

    useEffect(() => {
        // Reveal observer for all elements
        const revealObserver = new IntersectionObserver(
            (entries) => {
                entries.forEach(entry => {
                    if (entry.isIntersecting) {
                        entry.target.classList.add('active');
                    }
                });
            },
            { rootMargin: '0px 0px -60px 0px', threshold: 0.1 }
        );

        observerRefs.current.forEach(ref => {
            if (ref) revealObserver.observe(ref);
        });

        return () => revealObserver.disconnect();
    }, []);

    const filteredFormations = activeFilter === 'all'
        ? formationsData
        : formationsData.filter(f => f.category === activeFilter);

    const currentFormations = filteredFormations.slice(startIndex, endIndex);

    // Reset to page 1 when filter changes
    useEffect(() => {
        setStartIndex(0);
        setEndIndex(rowsPerPage);
    }, [activeFilter]);

    const handlePageChange = (newStartIndex: number, newEndIndex: number) => {
        setStartIndex(newStartIndex);
        setEndIndex(newEndIndex);
    };

    const getCategoryColor = (categoryId: string) => {
        const cat = categories.find(c => c.id === categoryId);
        return cat ? cat.color : '#ffffff';
    };

    return (
        <div className="formations-page formations-page-wrapper">
            {/* HERO Section */}
            <section className="formations-hero-section hero-section mesh-gradient" ref={heroRef}>
                <svg className="formations-hero-svg" width="0" height="0" style={{ position: 'absolute' }}>
                    <defs>
                        <clipPath id="shape-6" clipPathUnits="objectBoundingBox">
                            <path d="M 0 0 L 0.1724 0 Q 0.1724 0.1429 0.2414 0.1429 L 0.7586 0.1429 Q 0.8276 0.1429 0.8276 0 L 1 0 L 1 1 L 0 1 L 0 0 Z" />
                        </clipPath>
                    </defs>
                </svg>

                <div className="formations-hero-container" style={{ position: 'relative', width: '100%', aspectRatio: '1450/720' }}>
                    <div className='formations-hero-shape shape-6'>
                        <div className='formations-hero-header global-header'>
                            <NavbarBrand />

                            <div className='formations-hero-btn btnContact'>
                                <Link to="/contact"><span className="formations-hero-btn-span">NOUS CONTACTER</span></Link>
                            </div>
                        </div>
                        <div className="formations-grid-pattern grid-pattern"></div>
                        <div className="formations-floating-circle floating-circle"></div>
                        <div className="formations-floating-square floating-square"></div>

                        <div className="formations-hero-content hero-container">
                            {/* <div ref={el => { observerRefs.current[0] = el }} className="formations-hero-tag reveal">
                                <span className="tag">Formations — 2024</span>
                            </div> */}

                            <h1 ref={el => { observerRefs.current[1] = el }} className={`formations-hero-title hero-title reveal d1 ${isVisible ? 'active' : ''}`}>
                                <span className="formations-hero-block block">Montez en</span>
                                <span className="formations-hero-block block Formation-text-outline-accent">compétences</span>
                            </h1>

                            <div ref={el => { observerRefs.current[2] = el }} className={`formations-hero-info hero-info reveal d2 ${isVisible ? 'active' : ''}`}>
                                <p className="formations-hero-description hero-description">
                                    Des formations pratiques dispensées par des experts. Du code au design, maîtrisez les technologies qui façonnent le futur.
                                </p>
                                <div className="formations-hero-stats hero-stats">
                                    <div className="formations-hero-stat-item">
                                        <div className="formations-counter counter">{counters.formations}</div>
                                        <div className="formations-counter-label counter-label">Formations</div>
                                    </div>
                                    <div className="formations-hero-stat-item">
                                        <div className="formations-counter counter">{counters.categories}</div>
                                        <div className="formations-counter-label counter-label">Catégories</div>
                                    </div>
                                    <div className="formations-hero-stat-item">
                                        <div className="formations-counter counter">{counters.students}</div>
                                        <div className="formations-counter-label counter-label">Élèves</div>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <div ref={el => { observerRefs.current[3] = el }} className={`formations-scroll-indicator scroll-indicator reveal d4 ${isVisible ? 'active' : ''}`}>
                            <div className="formations-scroll-line scroll-line">
                                <div className="formations-scroll-line-inner scroll-line-inner"></div>
                            </div>
                        </div>
                    </div>
                </div>
            </section>

            {/* STATS ROW */}
            <section className="formations-stats-row stats-row">
                <div className="formations-stats-grid stats-grid">
                    <div ref={el => { observerRefs.current[4] = el }} className="formations-stat-card stat-card reveal">
                        <Icon icon="ph:graduation-cap" className="formations-stat-icon stat-icon" />
                        <div className="formations-stat-value stat-value">98%</div>
                        <div className="formations-stat-label stat-label">Taux de réussite</div>
                    </div>
                    <div ref={el => { observerRefs.current[5] = el }} className="formations-stat-card stat-card reveal d1">
                        <Icon icon="ph:users" className="formations-stat-icon stat-icon" />
                        <div className="formations-stat-value stat-value">6</div>
                        <div className="formations-stat-label stat-label">Élèves max / session</div>
                    </div>
                    <div ref={el => { observerRefs.current[6] = el }} className="formations-stat-card stat-card reveal d2">
                        <Icon icon="ph:chats-circle" className="formations-stat-icon stat-icon" />
                        <div className="formations-stat-value stat-value">100%</div>
                        <div className="formations-stat-label stat-label">Pratique & projets</div>
                    </div>
                    <div ref={el => { observerRefs.current[7] = el }} className="formations-stat-card stat-card reveal d3">
                        <Icon icon="ph:certificate" className="formations-stat-icon stat-icon" />
                        <div className="formations-stat-value stat-value">12</div>
                        <div className="formations-stat-label stat-label">Certifications</div>
                    </div>
                </div>
            </section>

            {/* FILTER + COURSES */}
            <section className="formations-courses-section courses-section">
                <div className="formations-courses-container courses-container">
                    <div ref={el => { observerRefs.current[8] = el }} className="formations-section-header section-header reveal">
                        {/* <span className="w-8 h-px bg-neutral-600"></span> */}
                        <span className="formations-section-tag section-tag">Catalogue</span>
                    </div>

                    <div ref={el => { observerRefs.current[9] = el }} className={`formations-filter-section filter-section reveal ${isVisible ? 'active' : ''}`}>
                        <h2 className="formations-section-title section-title">
                            Nos <span className="text-neutral-600 font-light">formations</span>
                        </h2>

                        <div className="formations-filter-buttons filter-buttons">
                            {categories.map((cat) => (
                                <button
                                    key={cat.id}
                                    className={`formations-cat-btn cat-btn ${activeFilter === cat.id ? 'active' : ''}`}
                                    onClick={() => setActiveFilter(cat.id)}
                                >
                                    {cat.id !== 'all' && (
                                        <span
                                            className="formations-cat-color inline-block w-2 h-2 rounded-full mr-2"
                                            style={{ background: cat.color }}
                                        ></span>
                                    )}
                                    {cat.label}
                                </button>
                            ))}
                        </div>
                    </div>

                    {/* Course Grid */}
                    <div className="formations-course-grid course-grid">
                        {currentFormations.map((formation) => {
                            const config = levelConfig[formation.level as keyof typeof levelConfig];
                            return (
                                <div
                                    key={formation.id}
                                    ref={el => { observerRefs.current[formation.id + 10] = el }}
                                    className={`formations-course-card course-card visible-card reveal`}
                                    data-category={formation.category}
                                    data-level={formation.level}
                                >
                                    <div className="formations-course-image-container course-image-container">
                                        <img
                                            src={formation.image}
                                            alt={formation.title}
                                            className="formations-course-image course-image"
                                        />
                                        <div className="formations-course-image-overlay course-image-overlay"></div>
                                        <div className="formations-course-badge course-badge">
                                            <span className="formations-course-tag tag" style={{
                                                borderColor: `${getCategoryColor(formation.category)}33`,
                                                background: `${getCategoryColor(formation.category)}11`
                                            }}>
                                                {categories.find(c => c.id === formation.category)?.label || formation.category}
                                            </span>
                                        </div>
                                        <div className="formations-course-duration-badge course-duration-badge">
                                            <Icon icon="ph:clock" className="formations-duration-icon" />
                                            <span className="formations-duration-text">{formation.duration}</span>
                                        </div>
                                    </div>
                                    <div className="formations-course-content course-content">
                                        <h3 className="formations-course-title course-title">{formation.title}</h3>
                                        <p className="formations-course-description course-description">{formation.description}</p>
                                        <div className="formations-course-languages course-languages">
                                            {formation.languages.map((lang) => (
                                                <span key={lang} className="formations-lang-chip lang-chip">{lang}</span>
                                            ))}
                                        </div>
                                        <div className={`formations-level-indicator ${config.class}`}>
                                            <div className="formations-level-header level-header">
                                                <span className="formations-level-name level-name">Niveau</span>
                                                <span className="formations-level-label level-label" style={{ color: config.color }}>
                                                    {config.label}
                                                </span>
                                            </div>
                                            <div className="formations-level-bars level-bars">
                                                {[1, 2, 3, 4, 5].map((bar) => (
                                                    <div key={bar} className="formations-level-bar level-bar">
                                                        <div
                                                            className={`formations-level-fill level-fill ${bar <= formation.level ? 'active' : ''}`}
                                                            style={{
                                                                background: bar <= formation.level ? config.color : 'rgba(255,255,255,0.04)'
                                                            }}
                                                        ></div>
                                                    </div>
                                                ))}
                                            </div>
                                        </div>
                                    </div>
                                </div>
                            );
                        })}
                    </div>

                    {/* Pagination Controls */}
                    <Paginator
                        totalRecords={filteredFormations.length}
                        rowsPerPage={rowsPerPage}
                        rowsPerPageOptions={[4, 8, 12, 16]}
                        onPageChange={handlePageChange}
                    />
                </div>
            </section>

            {/* HOW IT WORKS */}
            <section className="formations-how-it-works how-it-works mesh-gradient">
                <div className="formations-how-container how-container">
                    <div ref={el => { observerRefs.current[22] = el }} className="formations-how-header how-header reveal">
                        <span className="formations-section-tag section-tag">Déroulement</span>
                        <h2 className="formations-how-title how-title">
                            <span className="text-outline">Comment ça marche</span>
                        </h2>
                    </div>

                    <div className="formations-how-grid how-grid">
                        {[
                            { number: '01', icon: 'ph:target', title: 'Évaluation', desc: 'On évalue votre niveau actuel et vos objectifs pour vous orienter vers la bonne formation.' },
                            { number: '02', icon: 'ph:code', title: 'Pratique', desc: '80% de pratique, 20% de théorie. Vous codez dès la première session sur des projets réels.' },
                            { number: '03', icon: 'ph:rocket-launch', title: 'Projet final', desc: 'Construisez un projet complet à intégrer dans votre portfolio professionnel.' },
                            { number: '04', icon: 'ph:certificate', title: 'Certification', desc: 'Recevez votre certification et intégration à notre réseau d\'alumni.' }
                        ].map((step, index) => (
                            <div
                                key={step.number}
                                ref={el => { observerRefs.current[23 + index] = el }}
                                className={`formations-how-card how-card reveal d${index}`}
                            >
                                <div className="formations-how-card-header how-card-header">
                                    <span className="formations-how-number how-number">{step.number}</span>
                                    <Icon icon={step.icon} className="formations-how-icon how-icon" />
                                </div>
                                <h3 className="formations-how-card-title how-card-title">{step.title}</h3>
                                <p className="formations-how-card-desc how-card-desc">{step.desc}</p>
                            </div>
                        ))}
                    </div>
                </div>
            </section>

            {/* LEVEL LEGEND */}
            <section className="formations-level-legend level-legend">
                <div className="formations-legend-container legend-container">
                    <div ref={el => { observerRefs.current[27] = el }} className="formations-legend-header legend-header reveal">
                        <span className="formations-section-tag section-tag">Référence</span>
                        <h2 className="formations-legend-title legend-title">
                            Échelle de <span className="text-neutral-600 font-light">niveaux</span>
                        </h2>
                    </div>

                    <div className="formations-legend-list legend-list">
                        {Object.entries(levelConfig).map(([key, config], index) => (
                            <div
                                key={key}
                                ref={el => { observerRefs.current[28 + index] = el }}
                                className={`formations-legend-item legend-item reveal d${index}`}
                            >
                                <div className="formations-legend-bars legend-bars">
                                    {[1, 2, 3, 4, 5].map((bar) => (
                                        <div
                                            key={bar}
                                            className="formations-legend-bar legend-bar"
                                            style={{
                                                background: bar <= parseInt(key) ? config.color : 'rgba(255,255,255,0.04)'
                                            }}
                                        ></div>
                                    ))}
                                </div>
                                <div className="formations-legend-content legend-content">
                                    <span className="formations-legend-label legend-label" style={{ color: config.color }}>
                                        {config.label}
                                    </span>
                                    <p className="formations-legend-desc legend-desc">
                                        {key === '1' && 'Aucune expérience requise, on part de zéro'}
                                        {key === '2' && 'Quelques bases, vous avez déjà touché au code'}
                                        {key === '3' && '1 an d\'expérience, vous maîtrisez les fondamentaux'}
                                        {key === '4' && '2+ ans, vous voulez aller vers l\'expertise ou la spécialisation'}
                                        {key === '5' && '3+ ans, vous visez l\'excellence et la maîtrise complète'}
                                    </p>
                                </div>
                            </div>
                        ))}
                    </div>
                </div>
            </section>

            {/* CTA */}
            <section className="formations-cta-section cta-section">
                <div className="formations-cta-gradient cta-gradient"></div>
                <div className="formations-cta-container cta-container">
                    <div ref={el => { observerRefs.current[33] = el }} className="formations-cta-content cta-content reveal">
                        <h2 className="formations-cta-title cta-title">
                            <span className="text-outline-accent formations-cta-word cta-word">Apprenez</span>
                            <span className="text-outline-accent formations-cta-word cta-word">maintenant ?</span>
                        </h2>
                        <p className="formations-cta-subtitle cta-subtitle">Prochaine session bientôt complète. Réservez votre place dès aujourd'hui.</p>
                        <div className="formations-cta-buttons cta-buttons">
                            <Link
                                to="/contact"
                                className="formations-cta-btn cta-btn magnetic-btn"
                            >
                                S'inscrire
                                <Icon icon="ph:arrow-right-bold" className="formations-cta-icon" />
                            </Link>
                            <a
                                href="mailto:formation@studio.dev"
                                className="formations-cta-btn-secondary cta-btn-secondary magnetic-btn"
                            >
                                formation@studio.dev
                            </a>
                        </div>
                    </div>
                </div>
            </section>
        </div>
    );
}
