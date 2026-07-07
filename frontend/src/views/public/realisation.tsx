import { useEffect, useRef, useState } from 'react';
import { Icon } from '@iconify-icon/react';
import '@/assets/styles/public/realisation.css';
import { Link, useLocation } from 'react-router-dom';
import { NavbarBrand } from '../../components/Navbar';
import ImgRealisation from "@/assets/images/img6.png"
import { Paginator } from '../../components/Paginator';
import { api } from '@/api';

const DEFAULT_MARQUEE_ITEMS = [
    'React', 'Next.js', 'Flutter', 'Swift', 'Kotlin', 'Node.js',
    'TypeScript', 'Python', 'Figma', 'AWS', 'Vercel', 'Supabase'
];

const DEFAULT_PROJECTS = [
    {
        title: 'EcoTrack',
        description: 'Application mobile de suivi écologique avec gamification et challenges communautaires.',
        type: 'mobile',
        tags: ['React Native', 'Firebase', 'Node.js'],
        image: 'https://picsum.photos/seed/ecotrack-mobile/600/400.jpg'
    },
    {
        title: 'DataViz Pro',
        description: 'Dashboard web pour la visualisation de données en temps réel avec graphiques interactifs.',
        type: 'web',
        tags: ['React', 'D3.js', 'Python', 'FastAPI'],
        image: 'https://picsum.photos/seed/dataviz-web/600/400.jpg'
    },
    {
        title: 'SecureVault',
        description: 'Application desktop de gestion sécurisée de mots de passe et données sensibles.',
        type: 'desktop',
        tags: ['Electron', 'TypeScript', 'SQLite'],
        image: 'https://picsum.photos/seed/securevault-desktop/600/400.jpg'
    },
    {
        title: 'ShopHub',
        description: 'Plateforme e-commerce multi-vendeurs avec système de paiement et gestion des stocks.',
        type: 'web',
        tags: ['Next.js', 'Stripe', 'PostgreSQL', 'Redis'],
        image: 'https://picsum.photos/seed/shophub-ecommerce/600/400.jpg'
    },
    {
        title: 'FitLife',
        description: 'Application de fitness avec programmes personnalisés et suivi de progression.',
        type: 'mobile',
        tags: ['Flutter', 'Dart', 'AWS', 'DynamoDB'],
        image: 'https://picsum.photos/seed/fitlife-mobile/600/400.jpg'
    },
    {
        title: 'TaskMaster',
        description: 'Application de gestion de tâches d\'équipe avec collaboration en temps réel.',
        type: 'desktop',
        tags: ['Electron', 'React', 'Socket.io', 'MongoDB'],
        image: 'https://picsum.photos/seed/taskmaster-desktop/600/400.jpg'
    }
];

const processSteps = [
    {
        number: '01',
        title: 'Discovery',
        description: 'Analyse du marché, des utilisateurs et définition de la stratégie produit.',
        icon: 'ph:magnifying-glass'
    },
    {
        number: '02',
        title: 'Design',
        description: 'UX research, wireframes, maquettes haute fidélité et prototypes.',
        icon: 'ph:pen-nib'
    },
    {
        number: '03',
        title: 'Build',
        description: 'Développement agile, CI/CD, tests automatisés et revues de code.',
        icon: 'ph:code'
    },
    {
        number: '04',
        title: 'Launch',
        description: 'Déploiement, monitoring, itération continue et support dédié.',
        icon: 'ph:rocket-launch'
    }
];

const metrics = [
    { label: 'Satisfaction client', value: 98 },
    { label: 'Taux de livraison à temps', value: 95 },
    { label: 'Rétention clients', value: 92 },
    { label: 'Performance moyenne Lighthouse', value: 96 }
];

const testimonials = [
    {
        text: "L'équipe a transformé notre vision en un produit qui dépasse toutes nos attentes. L'application est rapide, belle et nos utilisateurs l'adorent.",
        author: 'Sophie Laurent',
        role: 'CEO, NeoBank',
        initials: 'SL'
    },
    {
        text: "Notre taux de conversion a bondi de 340% après le lancement. Leur expertise mobile est simplement remarquable.",
        author: 'Amélie Chen',
        role: 'Directrice Digital, Maison',
        initials: 'AC'
    }
];

export function Realisation() {
    const pageRef = useRef<HTMLDivElement>(null);
    const [counters, setCounters] = useState({ projects: 0, clients: 0, awards: 0 });
    const [progressBars, setProgressBars] = useState<{ [key: string]: number }>({});
    const [startIndex, setStartIndex] = useState(0);
    const [endIndex, setEndIndex] = useState(6);
    const [rowsPerPage] = useState(6);
    const location = useLocation();

    const [portfolioProjects, setPortfolioProjects] = useState<any[]>([]);
    const [marqueeItems, setMarqueeItems] = useState<string[]>([]);
    const [pageStats, setPageStats] = useState<any[]>([]);

    useEffect(() => {
        const fetchData = async () => {
            try {
                const [dbProjets, dbTechs, dbStats] = await Promise.all([
                    api.projets.getAll(),
                    api.technologies.getAll(),
                    api.statistiques.getAll()
                ]);

                if (dbProjets.length > 0) {
                    const mappedProjets = dbProjets.map((p: any) => ({
                        title: p.nom,
                        description: p.description,
                        type: p.type.toLowerCase(),
                        tags: p.technologies?.map((t: any) => t.technologie.nom) || [],
                        image: p.image || 'https://picsum.photos/seed/placeholder/600/400.jpg'
                    }));
                    setPortfolioProjects(mappedProjets);
                }

                if (dbTechs.length > 0) {
                    setMarqueeItems(dbTechs.map((t: any) => t.nom));
                }

                const mappedStats = dbStats.filter((s: any) => s.page === 'REALISATION');
                if (mappedStats.length > 0) {
                    setPageStats(mappedStats);
                }
            } catch (err) {
                console.error(err);
            }
        };
        fetchData();
    }, []);

    useEffect(() => {
        // Reset counters and progress bars when route changes
        setCounters({ projects: 0, clients: 0, awards: 0 });
        setProgressBars({});
        const root = pageRef.current;
        if (!root) return;

        // Reveal animations
        const revealItems = root.querySelectorAll<HTMLElement>('.reveal, .reveal-left, .reveal-right, .reveal-scale');
        const revealObserver = new IntersectionObserver(
            (entries) => {
                entries.forEach((entry) => {
                    if (!entry.isIntersecting) return;
                    entry.target.classList.add('active');
                    revealObserver.unobserve(entry.target);
                });
            },
            { rootMargin: '0px 0px -60px 0px', threshold: 0.1 }
        );

        revealItems.forEach((item) => revealObserver.observe(item));

        // Force reveal for elements already in viewport on initial load
        const forceReveal = () => {
            revealItems.forEach((item) => {
                const rect = item.getBoundingClientRect();
                if (rect.top < window.innerHeight && rect.bottom > 0) {
                    item.classList.add('active');
                }
            });
        };

        // Use requestAnimationFrame to ensure DOM is ready
        requestAnimationFrame(() => {
            requestAnimationFrame(() => {
                forceReveal();
            });
        });

        // Counter animation
        const counterElements = root.querySelectorAll<HTMLElement>('.counter');
        const counterObserver = new IntersectionObserver(
            (entries) => {
                entries.forEach((entry) => {
                    if (!entry.isIntersecting) return;
                    const el = entry.target as HTMLElement;
                    const target = parseInt(el.dataset.target || '0');
                    const duration = 2000;
                    const start = performance.now();

                    function animate(now: number) {
                        const elapsed = now - start;
                        const progress = Math.min(elapsed / duration, 1);
                        const eased = 1 - Math.pow(1 - progress, 4);
                        const value = Math.round(target * eased);

                        if (el.dataset.key) {
                            setCounters(prev => ({ ...prev, [el.dataset.key as string]: value }));
                        }
                        el.textContent = value.toString();

                        if (progress < 1) requestAnimationFrame(animate);
                        else el.textContent = target.toString();
                    }
                    requestAnimationFrame(animate);
                    counterObserver.unobserve(el);
                });
            },
            { threshold: 0.5 }
        );

        counterElements.forEach((el) => counterObserver.observe(el));

        // Progress bars animation
        const progressElements = root.querySelectorAll<HTMLElement>('.progress-bar');
        const progressObserver = new IntersectionObserver(
            (entries) => {
                entries.forEach((entry) => {
                    if (!entry.isIntersecting) return;
                    const bar = entry.target as HTMLElement;
                    const target = parseInt(bar.dataset.target || '0');

                    setTimeout(() => {
                        if (bar.dataset.metric) {
                            setProgressBars(prev => ({ ...prev, [bar.dataset.metric as string]: target }));
                        }
                    }, 200);
                    progressObserver.unobserve(bar);
                });
            },
            { threshold: 0.3 }
        );

        progressElements.forEach((bar) => progressObserver.observe(bar));

        return () => {
            revealObserver.disconnect();
            counterObserver.disconnect();
            progressObserver.disconnect();
        };
    }, [location.pathname]);

    const handleMagneticMove = (e: Event, btn: HTMLAnchorElement) => {
        const mouseEvent = e as MouseEvent;
        const rect = btn.getBoundingClientRect();
        const x = mouseEvent.clientX - rect.left - rect.width / 2;
        const y = mouseEvent.clientY - rect.top - rect.height / 2;
        btn.style.transform = `translate(${x * 0.2}px, ${y * 0.2}px) scale(1.02)`;
    };

    const handleMagneticLeave = (btn: HTMLAnchorElement) => {
        btn.style.transform = 'translate(0, 0) scale(1)';
    };

    // Pagination logic
    const currentProjects = portfolioProjects.slice(startIndex, endIndex);

    const handlePageChange = (newStartIndex: number, newEndIndex: number) => {
        setStartIndex(newStartIndex);
        setEndIndex(newEndIndex);
    };

    return (
        <div className="realisation-page" ref={pageRef}>

            {/* Hero Section */}
            <section className="realisation-hero">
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
                        <div className="realisation-hero-bg"></div>

                        <div className="realisation-hero-content">
                            {/* <div className="reveal">
                                <span className="realisation-tag">Réalisations — 2024</span>
                            </div> */}

                            <div className="realisation-hero-title-container">
                                <h1 className="realisation-hero-title">
                                    <span className="reveal d1">Nous<span className="reveal d2 realisation-text-outline-accent">créons</span></span>
                                    <span className="reveal d3">l'avenir.</span>
                                </h1>
                                <img src={ImgRealisation} alt="Realisation" />
                            </div>

                            <div className="realisation-hero-info reveal">
                                <p className="realisation-hero-description">
                                    Des produits digitaux qui repoussent les limites du possible. Web, mobile, design — chaque projet est une pièce unique.
                                </p>
                                <div className="realisation-hero-stats">
                                    {pageStats.length > 0 ? (
                                        pageStats.slice(0, 3).map((stat: any, index: number) => {
                                            const key = `stat_${index}`;
                                            return (
                                                <div className="realisation-stat" key={key}>
                                                    <div className="counter realisation-stat-number" data-target={parseInt(stat.chiffre) || 0} data-key={key}>{(counters as any)[key] || 0}</div>
                                                    <div className="realisation-stat-label">{stat.nom}</div>
                                                </div>
                                            );
                                        })
                                    ) : (
                                        <>
                                            <div className="realisation-stat">
                                                <div className="counter realisation-stat-number" data-target="87" data-key="projects">{counters.projects}</div>
                                                <div className="realisation-stat-label">Projets</div>
                                            </div>
                                            <div className="realisation-stat">
                                                <div className="counter realisation-stat-number" data-target="42" data-key="clients">{counters.clients}</div>
                                                <div className="realisation-stat-label">Clients</div>
                                            </div>
                                            <div className="realisation-stat">
                                                <div className="counter realisation-stat-number" data-target="12" data-key="awards">{counters.awards}</div>
                                                <div className="realisation-stat-label">Awards</div>
                                            </div>
                                        </>
                                    )}
                                </div>
                            </div>
                        </div>

                        <div className="realisation-scroll-indicator reveal d4">
                            <div className="realisation-scroll-line"></div>
                        </div>
                    </div>
                </div>
            </section>

            {/* Marquee Section */}
            {marqueeItems.length > 0 && (
                <div className="realisation-marquee">
                    <div className="realisation-marquee-track">
                        <span className="realisation-marquee-content">
                            {marqueeItems.map((item, index) => (
                                <span key={index} className="realisation-marquee-item">
                                    {item}<span className="realisation-marquee-separator">●</span>
                                </span>
                            ))}
                        </span>
                        <span className="realisation-marquee-content">
                            {marqueeItems.map((item, index) => (
                                <span key={`dup-${index}`} className="realisation-marquee-item">
                                    {item}<span className="realisation-marquee-separator">●</span>
                                </span>
                            ))}
                        </span>
                    </div>
                </div>
            )}

            {/* Portfolio Projects Section */}
            <section className="realisation-portfolio">
                <div className="realisation-portfolio-header reveal">
                    <span className="realisation-section-label">Nos Projets</span>
                    <h2 className="realisation-portfolio-title">
                        <span className="realisation-text-outline">Portfolio</span>
                    </h2>
                </div>

                <div className="realisation-portfolio-grid">
                    {currentProjects.length > 0 ? (
                        currentProjects.map((project, index) => (
                            <div
                                key={index}
                                className="realisation-portfolio-card reveal"
                                style={{ transitionDelay: `${index * 100}ms` }}>
                                    
                                <div className="realisation-portfolio-card-image">
                                    <img src={project.image} alt={project.title} />
                                    <div className="realisation-portfolio-card-overlay">
                                        <div className="realisation-portfolio-type-badge">
                                            {project.type === 'mobile' && (
                                                <>
                                                    <Icon icon="ph:device-mobile" />
                                                    <span>Mobile</span>
                                                </>
                                            )}
                                            {project.type === 'web' && (
                                                <>
                                                    <Icon icon="ph:globe" />
                                                    <span>Web</span>
                                                </>
                                            )}
                                            {project.type === 'desktop' && (
                                                <>
                                                    <Icon icon="ph:desktop" />
                                                    <span>Desktop</span>
                                                </>
                                            )}
                                        </div>
                                    </div>
                                </div>
                                <div className="realisation-portfolio-card-content">
                                    <h3 className="realisation-portfolio-card-title">{project.title}</h3>
                                    <p className="realisation-portfolio-card-description">{project.description}</p>
                                    <div className="realisation-portfolio-card-stack">
                                        {project.tags.map((tag: string, tagIndex: number) => (
                                            <span key={tagIndex} className="realisation-portfolio-stack-tag">
                                                {tag}
                                            </span>
                                        ))}
                                    </div>
                                </div>
                            </div>
                        ))
                    ) : (
                        <div style={{ textAlign: 'center', padding: '4rem', gridColumn: '1 / -1', color: 'var(--text-muted)' }}>Aucune donnée</div>
                    )}
                </div>

                {/* Pagination Controls */}
                <Paginator
                    totalRecords={portfolioProjects.length}
                    rowsPerPage={rowsPerPage}
                    rowsPerPageOptions={[3, 6, 9, 12]}
                    onPageChange={handlePageChange}
                />
            </section>

            {/* Process Timeline */}
            <section className="realisation-process">
                <div className="realisation-process-header reveal">
                    <span className="realisation-section-label">Comment nous travaillons</span>
                    <h2 className="realisation-process-title">
                        <span className="realisation-text-outline">Processus</span>
                    </h2>
                </div>

                <div className="realisation-process-grid">
                    {processSteps.map((step, index) => (
                        <div
                            key={index}
                            className="realisation-process-card reveal"
                            style={{ transitionDelay: `${index * 100}ms` }}
                        >
                            <div className="realisation-process-card-header">
                                <span className="realisation-process-number">{step.number}</span>
                                <Icon icon={step.icon} width={28} className="realisation-process-icon" />
                            </div>
                            <h3 className="realisation-process-card-title">{step.title}</h3>
                            <p className="realisation-process-card-description">{step.description}</p>
                        </div>
                    ))}
                </div>
            </section>

            {/* Metrics + Testimonials */}
            <section className="realisation-metrics">
                <div className="realisation-metrics-grid">
                    {/* Metrics Column */}
                    <div className="realisation-metrics-column">
                        <div className="reveal">
                            <span className="realisation-section-label">En chiffres</span>
                            <h2 className="realisation-metrics-title">
                                Résultats<br /><span className="realisation-text-neutral">mesurables</span>
                            </h2>
                        </div>

                        <div className="realisation-metrics-list">
                            {metrics.map((metric, index) => (
                                <div key={index} className="realisation-metric-item reveal" style={{ transitionDelay: `${(index + 1) * 100}ms` }}>
                                    <div className="realisation-metric-header">
                                        <span className="realisation-metric-label">{metric.label}</span>
                                        <span className="realisation-metric-value">{metric.value}%</span>
                                    </div>
                                    <div className="realisation-metric-bar-bg">
                                        <div
                                            className="realisation-metric-bar progress-bar"
                                            data-target={metric.value}
                                            data-metric={`metric${index}`}
                                            style={{ width: progressBars[`metric${index}`] ? `${progressBars[`metric${index}`]}%` : '0%' }}
                                        />
                                    </div>
                                </div>
                            ))}
                        </div>
                    </div>

                    {/* Testimonials Column */}
                    <div className="realisation-testimonials-column">
                        <div className="reveal">
                            <span className="realisation-section-label">Témoignages</span>
                        </div>

                        <div className="realisation-testimonials-list">
                            {testimonials.map((testimonial, index) => (
                                <div
                                    key={index}
                                    className="realisation-testimonial-card reveal"
                                    style={{ transitionDelay: `${(index + 1) * 100}ms` }}
                                >
                                    <div className="realisation-testimonial-stars">
                                        {[...Array(5)].map((_, i) => (
                                            <Icon key={i} icon="ph:star-fill" width={12} />
                                        ))}
                                    </div>
                                    <p className="realisation-testimonial-text">"{testimonial.text}"</p>
                                    <div className="realisation-testimonial-author">
                                        <div className="realisation-testimonial-avatar">
                                            {testimonial.initials}
                                        </div>
                                        <div>
                                            <div className="realisation-testimonial-name">{testimonial.author}</div>
                                            <div className="realisation-testimonial-role">{testimonial.role}</div>
                                        </div>
                                    </div>
                                </div>
                            ))}
                        </div>
                    </div>
                </div>
            </section>

            {/* CTA Section */}
            <section className="realisation-cta cta-section">
                <div className="realisation-cta-bg"></div>

                <div className="realisation-cta-content reveal">
                    <div className="realisation-cta-text">
                        <h3 className="realisation-cta-subtitle">Un projet ?</h3>
                        <h2 className="realisation-cta-title">
                            <span className="realisation-text-outline-hover">On</span>
                            <span className="realisation-text-outline-hover">en</span>
                            <span className="realisation-text-outline-hover">parle<span className="realisation-text-neutral">?</span></span>
                        </h2>
                    </div>

                    <div className="realisation-cta-buttons">
                        <Link
                            to="/contact"
                            className="realisation-cta-btn realisation-cta-btn-primary magnetic-btn"
                            ref={(el) => {
                                if (el) {
                                    el.addEventListener('mousemove', (e) => handleMagneticMove(e, el));
                                    el.addEventListener('mouseleave', () => handleMagneticLeave(el));
                                }
                            }}
                        >
                            Lancer un projet
                            <Icon icon="ph:arrow-right-bold" width={16} />
                        </Link>
                        <a
                            href="mailto:hello@studio.dev"
                            className="realisation-cta-btn realisation-cta-btn-secondary magnetic-btn"
                            ref={(el) => {
                                if (el) {
                                    el.addEventListener('mousemove', (e) => handleMagneticMove(e, el));
                                    el.addEventListener('mouseleave', () => handleMagneticLeave(el));
                                }
                            }}
                        >
                            hello@studio.dev
                        </a>
                    </div>
                </div>
            </section>
        </div>
    );
}
