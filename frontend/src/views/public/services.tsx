import { useEffect, useRef, useState } from 'react';
import type { FormEvent } from 'react';
import { Icon } from '@iconify-icon/react';
import '@/assets/styles/public/services.css';
import heroImage from '@/assets/images/img2.jpg';
import { Link } from 'react-router-dom';
import { NavbarBrand } from '../../components/Navbar';
import { api } from '@/api';


const marqueeItems = [
    'Développement Web',
    'Applications Mobiles',
    'Applications Desktop',
    'UI/UX Design',
    'Solutions Cloud',
    'Intelligence Artificielle',
    'API & Backend',
    'DevOps & CI/CD',
];

const DEFAULT_SERVICES = [
    {
        icon: 'hugeicons:audit-01',
        title: 'Audit & Architecture SI',
        text: "Nous analysons votre organisation avant de toucher une ligne de code. Cartographie des flux, \
        identification des dysfonctionnements, conception d'une architecture cible adaptée à vos réalités.",
        description: "Toute mission sérieuse commence par un cadrage. Nous analysons votre organisation, cartographions vos flux d'information, identifions les dysfonctionnements structurels et concevons une architecture cible — avant tout développement. Cette prestation est payante, documentée, et produit un cahier des charges rédigé par nos soins. Nous ne travaillons pas sur des documents générés par IA que le client ne comprend pas.",
        points: ['Diagnostic', 'Modélisation', 'Architecture', 'Recommandation'],
    },
    {
        icon: 'lucide:globe',
        title: 'Applications Web Métier',
        text: 'ERP, e-commerce, gestion immobilière, tableaux de bord, systèmes administratifs. Conçus après cadrage, pour vos besoins réels.',
        description: "Nous développons des applications web métier sur mesure : ERP et outils de gestion intégrée, plateformes e-commerce, systèmes de gestion immobilière, outils de gestion de processus administratifs et concours, tableaux de bord décisionnels. Chaque application est conçue après un cadrage rigoureux — pas sur la base d'un cahier des charges importé ou généré sans réflexion.",
        points: ['ERP', 'E-commerce', 'Immobilier', 'Gestion', 'Dashboard'],
    },
    {
        icon: 'lucide:smartphone',
        title: 'Applications Mobiles',
        text: 'Applications iOS et Android pour la gestion métier, les services clients et les outils terrain. Expérience native, performance réelle.',
        description: "Nous concevons et développons des applications mobiles cross-platform pour iOS et Android. Outils de gestion métier, applications de services clients, solutions terrain pour les organisations qui ont besoin de mobilité sans sacrifier la performance. Interface soignée, synchronisation robuste, déploiement maîtrisé.",
        points: ['iOS', 'Android', 'Cross-platform', 'Métier', 'Terrain'],
    },
    {
        icon: 'uil:desktop',
        title: 'Applications Desktop',
        text: 'Logiciels bureautiques légers et sécurisés pour les environnements sans connectivité permanente ou nécessitant une installation locale.',
        description: "Certains environnements de travail exigent des logiciels installés en local — faible connectivité, données sensibles, performances critiques. Nous développons des applications desktop légères, sécurisées et performantes, adaptées aux contraintes réelles des organisations africaines.",
        points: ['Desktop', 'Local', 'Sécurisé', 'Performant'],
    },
    {
        icon: 'lucide:server',
        title: 'Systèmes Haute Performance & APIs Critiques',
        text: 'Backends à forte charge, APIs sécurisées, microservices, systèmes temps réel. Quand la performance et la fiabilité ne sont pas négociables.',
        description: "Pour les organisations dont les systèmes doivent tenir sous la charge, répondre en temps réel et ne pas tomber, nous concevons des architectures backend haute performance. APIs critiques, microservices, systèmes de traitement de données en volume. La robustesse est pensée dès la conception, pas ajoutée après coup.",
        points: ['Backend', 'Microservices', 'API', 'Temps réel', 'Performance'],
    },
    {
        icon: 'lucide:bot',
        title: 'Intégration IA & Agents Conversationnels',
        text: 'Intégration de modèles IA dans vos systèmes existants. Chatbots métier, agents conversationnels, automatisation intelligente. L\'IA comme composant — pas comme gadget.',
        description: "Nous intégrons l'intelligence artificielle dans vos systèmes de manière réfléchie et utile : agents conversationnels et chatbots métier adaptés à votre domaine, intégration de modèles de langage dans vos flux de travail, automatisation intelligente de processus répétitifs. Nous n'ajoutons pas l'IA pour faire moderne — nous l'ajoutons quand elle résout un vrai problème.",
        points: ['Chatbots', 'LLM', 'IA', 'Automatisation', 'Agents'],
    },
    {
        icon: 'cib:azure-devops',
        title: 'Déploiement, DevOps & Sécurité',
        text: 'Conteneurisation, déploiement sur VPS Linux, pipelines CI/CD, sécurisation des environnements de production. Vos systèmes déployés et maintenus dans les règles de l\'art.',
        description: "Un système bien conçu mais mal déployé est un système fragile. Nous prenons en charge la conteneurisation de vos applications, leur déploiement sur serveurs VPS Linux, la mise en place de pipelines d'intégration et de déploiement continus, et la sécurisation complète des environnements de production. Chaque déploiement est documenté et reproductible.",
        points: ['Docker', 'CI/CD', 'Linux', 'VPS', 'Sécurité'],
    },
    {
        icon: 'akar-icons:data',
        title: 'Gouvernance & Souveraineté des Données',
        text: 'Politique de données, conformité réglementaire, localisation des données sensibles. Reprenez le contrôle de vos données — c\'est une question de souveraineté.',
        description: "Dans un continent où les données des organisations transitent encore trop souvent par des infrastructures étrangères, la souveraineté numérique est une question existentielle. Nous aidons les organisations à définir leur politique de données, à atteindre la conformité réglementaire, à localiser leurs données sensibles et à auditer la sécurité de leurs systèmes existants. Pour les institutions sous pression réglementaire ou dépendantes de systèmes étrangers, c'est une priorité.",
        points: ['Politique data', 'Conformité', 'Sécurité', 'Souveraineté', 'Audit'],
    },
];

const processSteps = [
    ['01', 'Découverte', 'Ateliers de cadrage, compréhension des objectifs, définition du périmètre et des priorités.'],
    ['02', 'Conception', 'Architecture, prototypes, parcours utilisateurs et plan de livraison incrémental.'],
    ['03', 'Développement', 'Sprints courts, code maintenable, tests, revues et démonstrations régulières.'],
    ['04', 'Lancement', 'Mise en production, monitoring, transfert de connaissances et support post-livraison.'],
];

const stack = [
    { name: 'Python', icon: 'logos:python' },
    { name: 'Go', icon: 'logos:golang' },
    { name: 'Rust', icon: 'logos:rust' },
    { name: 'JavaScript', icon: 'logos:javascript' },
    { name: 'Dart', icon: 'logos:dart-lang' },
    { name: 'Django', icon: 'logos:django-icon' },
    { name: 'FastAPI', icon: 'simple-icons:fastapi' },
    { name: 'Actix-Web', icon: 'simple-icons:rust' },
    { name: 'Gin', icon: 'simple-icons:go' },
    { name: 'Vue.js', icon: 'logos:vue' },
    { name: 'Flutter', icon: 'logos:flutter' },
    { name: 'Tauri', icon: 'simple-icons:tauri' },
    { name: 'Docker', icon: 'logos:docker-icon' },
    { name: 'GitHub', icon: 'logos:github-icon' },
    { name: 'Linux', icon: 'logos:linux-tux' },
];

const projectTypes = ['Application Web', 'Application Mobile', 'UI/UX Design', 'API / Backend', 'Intégration IA', 'Consulting'];

export function Services() {
    const [selectedTypes, setSelectedTypes] = useState<string[]>([]);
    const [formMessage, setFormMessage] = useState<{ text: string; kind: 'success' | 'error' } | null>(null);
    const [selectedService, setSelectedService] = useState<any>(null);
    const [services, setServices] = useState<any[]>([]);
    const [stackTechs, setStackTechs] = useState<any[]>([]);
    const pageRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        // Fetch data from API
        api.services.getAll().then((data) => {
            if (data && data.length > 0) {
                const mappedServices = data.map((s: any) => ({
                    icon: s.image || 'lucide:code',
                    title: s.nom,
                    text: s.descriptionBref || s.description.substring(0, 100),
                    description: s.description,
                    points: s.tags?.map((t: any) => t.tag.nom) || [],
                }));
                setServices(mappedServices);
            }
        }).catch(console.error);

        api.technologies.getAll().then((data) => {
            if (data && data.length > 0) {
                const mappedTechs = data.map((t: any) => ({
                    name: t.nom,
                    icon: t.image || 'lucide:code',
                }));
                setStackTechs(mappedTechs);
            }
        }).catch(console.error);
    }, []);

    useEffect(() => {
        const root = pageRef.current;
        if (!root) return;

        const revealItems = root.querySelectorAll<HTMLElement>('.js-reveal');
        const revealObserver = new IntersectionObserver(
            (entries) => {
                entries.forEach((entry) => {
                    if (!entry.isIntersecting) return;
                    entry.target.classList.add('is-visible');
                    revealObserver.unobserve(entry.target);
                });
            },
            { threshold: 0.1, rootMargin: '0px 0px -50px 0px' },
        );

        revealItems.forEach((item, index) => {
            item.style.transitionDelay = `${Math.min(index * 0.08, 0.48)}s`;
            revealObserver.observe(item);
        });

        const statSection = root.querySelector<HTMLElement>('.services-stats');
        const counters = root.querySelectorAll<HTMLElement>('.counter');
        const statObserver = new IntersectionObserver(
            (entries) => {
                if (!entries.some((entry) => entry.isIntersecting)) return;
                counters.forEach((counter) => {
                    const target = Number(counter.dataset.target ?? '0');
                    const suffix = counter.dataset.suffix ?? '';
                    let current = 0;
                    const step = Math.max(target / 40, 1);
                    const timer = window.setInterval(() => {
                        current += step;
                        if (current >= target) {
                            current = target;
                            window.clearInterval(timer);
                        }
                        counter.textContent = `${Math.floor(current)}${suffix}`;
                    }, 30);
                });
                if (statSection) statObserver.unobserve(statSection);
            },
            { threshold: 0.3 },
        );

        if (statSection) statObserver.observe(statSection);

        return () => {
            revealObserver.disconnect();
            statObserver.disconnect();
        };
    }, []);

    const toggleProjectType = (type: string) => {
        setSelectedTypes((current) => (current.includes(type) ? current.filter((item) => item !== type) : [...current, type]));
    };

    const handleSubmit = async (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        const form = event.currentTarget;
        const inputs = form.querySelectorAll('input, textarea');
        let hasContent = selectedTypes.length > 0;
        if (!hasContent) {
            hasContent = Array.from(inputs).some((input) => {
                const element = input as HTMLInputElement | HTMLTextAreaElement;
                return element.value.trim().length > 0;
            });
        }

        if (!hasContent) {
            setFormMessage({ text: 'Veuillez remplir au moins un champ.', kind: 'error' });
            window.setTimeout(() => setFormMessage(null), 4000);
            return;
        }

        try {
            const formData = new FormData(form);
            await api.contactMessages.create({
                nom: formData.get('name') as string,
                email: formData.get('email') as string,
                sujet: selectedTypes.join(', '),
                message: formData.get('message') as string,
            });

            form.reset();
            setSelectedTypes([]);
            setFormMessage({ text: '✓ Message envoyé avec succès !', kind: 'success' });
        } catch (error) {
            console.error('Submit error', error);
            setFormMessage({ text: 'Erreur lors de l\'envoi du message.', kind: 'error' });
        }
        window.setTimeout(() => setFormMessage(null), 4000);
    };

    return (
        <div className="services-page" ref={pageRef}>
            <section className="services-hero">
                <svg width="0" height="0" style={{ position: 'absolute' }}>
                    <defs>
                        <clipPath id="shape-6" clipPathUnits="objectBoundingBox">
                            <path d="M 0 0 L 0.1724 0 Q 0.1724 0.1429 0.2414 0.1429 L 0.7586 0.1429 Q 0.8276 0.1429 0.8276 0 L 1 0 L 1 1 L 0 1 L 0 0 Z" />
                        </clipPath>
                    </defs>
                </svg>

                <div style={{ position: 'relative', width: '100%', aspectRatio: '1450/720' }}>
                    <div className='shape-6'>
                        <div className='global-header'>
                            <NavbarBrand />

                            <div className='btnContact'>
                                <Link to="/contact"><span>NOUS CONTACTER</span></Link>
                            </div>
                        </div>

                        <div className="services-content">
                            <div className="services-shell">
                                <div className="services-hero-grid">
                                    <div>
                                        <div className="services-available fade-in-up">
                                            <span className="services-pulse">
                                                <span />
                                                <span />
                                            </span>
                                            Disponible pour de nouveaux projets
                                        </div>
                                        <h1 className="services-hero-title fade-in-up fade-in-up-delay-1">
                                            Nous créons
                                            <br />
                                            <span>des expériences</span>
                                            <br />
                                            digitales
                                        </h1>
                                        <p className="services-hero-text fade-in-up fade-in-up-delay-2">
                                            Studio de développement web & mobile. Nous transformons vos idées en produits numériques performants, élégants et scalables.
                                        </p>
                                        <div className="services-hero-actions fade-in-up fade-in-up-delay-3">
                                            <a className="services-btn services-btn-light" href="#contact">
                                                Parlons de votre projet
                                                <Icon icon="lucide:arrow-right" width={14} />
                                            </a>
                                            <a className="services-btn services-btn-ghost" href="#services">
                                                Nos services
                                            </a>
                                        </div>
                                    </div>
                                    <div className="services-hero-media fade-in-up fade-in-up-delay-4">
                                        <div className="services-hero-photo">
                                            <img src={heroImage} alt="Développement digital" />
                                        </div>
                                        <div className="services-hero-badge">
                                            <strong>50+</strong>
                                            <span>
                                                Projets
                                                <br />
                                                livrés
                                            </span>
                                        </div>
                                    </div>
                                </div>
                            </div>
                            <div className="services-scroll-indicator">
                                <span>Scroll</span>
                                <Icon icon="lucide:chevron-down" width={16} />
                            </div>
                        </div>
                    </div>
                </div>
            </section>

            <div className="services-marquee" aria-hidden="true">
                <div className="services-marquee-track">
                    {[...marqueeItems, ...marqueeItems].map((item, index) => (
                        <span className="services-marquee-item" key={`${item}-${index}`}>
                            {item}
                            <b>✦</b>
                        </span>
                    ))}
                </div>
            </div>

            <section className="services-section" id="services">
                <div className="services-shell">
                    <div className="services-section-head">
                        <div>
                            <span className="services-kicker">Services</span>
                            <h2>
                                Ce que nous faisons de mieux
                            </h2>
                        </div>
                        <p>
                            De la conception à la mise en production, nous couvrons l'ensemble du cycle de vie d'un produit digital. Chaque ligne de code est écrite
                            avec précision pour garantir performance et maintenabilité.
                        </p>
                    </div>
                    <div className="services-card-grid">
                        {services.length > 0 ? (
                            services.map((service) => (
                                <article className="service-card js-reveal" key={service.title} onClick={() => setSelectedService(service)}>
                                    <div className="service-icon">
                                        <Icon icon={service.icon} width={22} />
                                    </div>
                                    <h3>{service.title}</h3>
                                    <p>{service.text}</p>
                                    <ul>
                                        {service.points.map((point) => (
                                            <li key={point}>
                                                <Icon icon="lucide:check" width={12} />
                                                {point}
                                            </li>
                                        ))}
                                    </ul>
                                </article>
                            ))
                        ) : (
                            <div style={{ textAlign: 'center', padding: '4rem', gridColumn: '1 / -1', color: 'var(--text-muted)' }}>Aucune donnée</div>
                        )}
                    </div>
                </div>
            </section>

            <section className="services-stats">
                <div className="services-stats-grid">
                    <div>
                        <span className="counter" data-target="50" data-suffix="+">
                            0+
                        </span>
                        <p>Projets livrés</p>
                    </div>
                    <div>
                        <span className="counter" data-target="98" data-suffix="%">
                            0%
                        </span>
                        <p>Satisfaction client</p>
                    </div>
                    <div>
                        <span className="counter" data-target="24" data-suffix="h">
                            0h
                        </span>
                        <p>Premier retour</p>
                    </div>
                    <div>
                        <span className="counter" data-target="6" data-suffix="+">
                            0+
                        </span>
                        <p>Domaines d'expertise</p>
                    </div>
                </div>
            </section>

            <section className="services-section" id="process">
                <div className="services-shell">
                    <div className="services-section-head">
                        <div>
                            <span className="services-kicker">Process</span>
                            <h2>Une méthode simple, précise, lisible</h2>
                        </div>
                        <p>Chaque étape laisse une trace claire: décisions, architecture, backlog, livrables et indicateurs de qualité.</p>
                    </div>
                    <div className="process-grid">
                        {processSteps.map(([num, title, text]) => (
                            <article className="process-step js-reveal" key={num}>
                                <span>{num}</span>
                                <h3>{title}</h3>
                                <p>{text}</p>
                            </article>
                        ))}
                    </div>
                </div>
            </section>

            <section className="services-section" id="stack">
                <div className="services-shell">
                    <div className="services-section-head">
                        <div>
                            <span className="services-kicker">Stack</span>
                            <h2>Technologies maîtrisées</h2>
                        </div>
                        <p>Nous gardons une stack moderne, robuste et pragmatique, choisie selon les contraintes réelles du projet.</p>
                    </div>
                    <div className="stack-grid">
                        {stackTechs.length > 0 ? (
                            stackTechs.map((item) => (
                                <span className="stack-pill js-reveal" key={item.name}>
                                    <Icon icon={item.icon} width={24} height={24} />
                                    {item.name}
                                </span>
                            ))
                        ) : (
                            <div style={{ textAlign: 'center', padding: '4rem', gridColumn: '1 / -1', color: 'var(--text-muted)' }}>Aucune donnée</div>
                        )}
                    </div>
                </div>
            </section>

            {/* <section className="services-section" id="temoignages">
                <div className="services-shell">
                    <div className="services-testimonials">
                        <article className="testimonial-card js-reveal">
                            <Icon icon="lucide:quote" width={28} />
                            <p>
                                NexaDev a transformé une idée floue en produit utilisable. Le cadrage, les choix techniques et la livraison ont été d’une clarté rare.
                            </p>
                            <div>
                                <strong>Sophie Martin</strong>
                                <span>Directrice Digital, RetailPlus</span>
                            </div>
                        </article>
                        <article className="testimonial-card js-reveal">
                            <Icon icon="lucide:quote" width={28} />
                            <p>Leur équipe a su simplifier un système complexe sans sacrifier la performance. Nous avons enfin une base saine pour évoluer.</p>
                            <div>
                                <strong>Karim Diallo</strong>
                                <span>CEO, LogiCore</span>
                            </div>
                        </article>
                    </div>
                </div>
            </section> */}

            <section className="services-contact" id="contact">
                <div className="services-contact-glow" />
                <div className="services-shell services-contact-grid">
                    <div>
                        <span className="services-kicker">Contact</span>
                        <h2>
                            Un projet
                            <br />
                            en tête<span>?</span>
                        </h2>
                        <p>Discutons de votre vision. Nous vous répondons sous 24h avec une première estimation gratuite.</p>
                        <div className="services-contact-list">
                            <span>
                                <Icon icon="lucide:mail" width={16} />
                                hello@nexadev.studio
                            </span>
                            <span>
                                <Icon icon="lucide:phone" width={16} />
                                +33 1 23 45 67 89
                            </span>
                            <span>
                                <Icon icon="lucide:map-pin" width={16} />
                                Paris, France
                            </span>
                        </div>
                    </div>
                    <form className="services-form" onSubmit={handleSubmit}>
                        <div className="services-form-grid">
                            <label>
                                <span>Nom</span>
                                <input name="name" type="text" placeholder="Votre nom" required />
                            </label>
                            <label>
                                <span>Email</span>
                                <input name="email" type="email" placeholder="votre@email.com" required />
                            </label>
                        </div>
                        <div>
                            <span className="services-label">Type de projet</span>
                            <div className="project-type-grid">
                                {projectTypes.map((type) => (
                                    <button
                                        className={`project-type-btn ${selectedTypes.includes(type) ? 'is-active' : ''}`}
                                        type="button"
                                        key={type}
                                        onClick={() => toggleProjectType(type)}
                                    >
                                        {type}
                                    </button>
                                ))}
                            </div>
                        </div>
                        <label>
                            <span>Budget estimé</span>
                            <select name="budget" defaultValue="">
                                <option value="">Sélectionnez une fourchette</option>
                                <option value="5-10k">5 000€ - 10 000€</option>
                                <option value="10-25k">10 000€ - 25 000€</option>
                                <option value="25-50k">25 000€ - 50 000€</option>
                                <option value="50k+">50 000€+</option>
                            </select>
                        </label>
                        <label>
                            <span>Message</span>
                            <textarea name="message" rows={4} placeholder="Décrivez brièvement votre projet..." required />
                        </label>
                        <div className="services-form-footer">
                            {formMessage && <div className={`form-message ${formMessage.kind}`}>{formMessage.text}</div>}
                            <button className="services-btn services-btn-light" type="submit">
                                Envoyer
                                <Icon icon="lucide:send" width={14} />
                            </button>
                        </div>
                    </form>
                </div>
            </section>

            {/* <footer className="services-footer">
                <div className="services-shell services-footer-grid">
                    <div>
                        <a className="services-brand" href="#">
                            <span className="services-brand-mark">N</span>
                            <span>NexaDev</span>
                        </a>
                        <p>Studio de développement web & mobile. Nous créons des produits digitaux qui comptent.</p>
                        <div className="services-socials">
                            {['lucide:twitter', 'lucide:linkedin', 'lucide:github', 'lucide:instagram'].map((icon) => (
                                <a href="#" key={icon} aria-label={icon.replace('lucide:', '')}>
                                    <Icon icon={icon} width={18} />
                                </a>
                            ))}
                        </div>
                    </div>
                    <div>
                        <h4>Services</h4>
                        {services.slice(0, 5).map((service) => (
                            <a href="#services" key={service.title}>
                                {service.title}
                            </a>
                        ))}
                    </div>
                    <div>
                        <h4>Entreprise</h4>
                        {['À propos', 'Équipe', 'Carrières', 'Blog', 'Contact'].map((item) => (
                            <a href="#" key={item}>
                                {item}
                            </a>
                        ))}
                    </div>
                    <div>
                        <h4>Légal</h4>
                        {['Mentions légales', 'Politique de confidentialité', 'CGV', 'Cookies'].map((item) => (
                            <a href="#" key={item}>
                                {item}
                            </a>
                        ))}
                    </div>
                </div>
                <div className="services-shell services-footer-bottom">
                    <p>© 2025 NexaDev. Tous droits réservés.</p>
                    <p>
                        Conçu avec <span>♥</span> à Paris
                    </p>
                </div>
            </footer> */}

            {selectedService && (
                <div className="service-modal-overlay" onClick={() => setSelectedService(null)}>
                    <div className="service-modal" onClick={(e) => e.stopPropagation()}>
                        <button className="service-modal-close" onClick={() => setSelectedService(null)}>
                            <Icon icon="lucide:x" width={24} />
                        </button>
                        <div className="service-modal-content">
                            <div className="service-modal-icon">
                                <Icon icon={selectedService.icon} width={32} />
                            </div>
                            <h2>{selectedService.title}</h2>
                            <p>{selectedService.text}</p>
                            {selectedService.description && (
                                <p className="service-modal-description">{selectedService.description}</p>
                            )}
                            <ul className="service-modal-points">
                                {selectedService.points.map((point) => (
                                    <li key={point}>
                                        <Icon icon="lucide:check" width={16} />
                                        {point}
                                    </li>
                                ))}
                            </ul>
                        </div>
                    </div>
                </div>
            )}
        </div>
    );
}
