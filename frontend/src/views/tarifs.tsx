import { useEffect, useState } from 'react';
import '@/assets/styles/tarifs.css';
import { Link } from 'react-router-dom';
import { Icon } from '@iconify-icon/react';
import { NavbarBrand } from '../components/Navbar';

const pricingPlans = [
    {
        id: 1,
        title: 'Essentiel',
        category: 'Vitrine',
        description: 'Un site vitrine professionnel pour lancer votre présence en ligne.',
        price: '1 500',
        priceSuffix: 'prix de départ',
        icon: 'ph:globe-simple',
        popular: false,
        features: [
            { text: 'Jusqu\'à 5 pages', included: true },
            { text: 'Design responsive', included: true },
            { text: 'SEO de base', included: true },
            { text: 'Formulaire de contact', included: true },
            { text: 'Hébergement 1 an inclus', included: true },
            { text: 'CMS administrable', included: false },
            { text: 'Animations avancées', included: false }
        ]
    },
    {
        id: 2,
        title: 'Professionnel',
        category: 'Populaire',
        description: 'Boutique en ligne complète pour vendre vos produits et services.',
        price: '3 500',
        priceSuffix: 'prix de départ',
        icon: 'ph:storefront',
        popular: true,
        features: [
            { text: 'Pages illimitées', included: true },
            { text: 'E-commerce complet', included: true },
            { text: 'Paiement Stripe / PayPal', included: true },
            { text: 'CMS administrable', included: true },
            { text: 'SEO avancé', included: true },
            { text: 'Animations & interactions', included: true },
            { text: 'Hébergement 1 an inclus', included: true },
            { text: 'Application mobile', included: false }
        ]
    },
    {
        id: 3,
        title: 'Application',
        category: 'Mobile',
        description: 'Application native ou cross-platform pour iOS et Android.',
        price: '5 000',
        priceSuffix: 'prix de départ',
        icon: 'ph:device-mobile',
        popular: false,
        features: [
            { text: 'iOS & Android', included: true },
            { text: 'UI/UX sur mesure', included: true },
            { text: 'Authentification utilisateur', included: true },
            { text: 'Push notifications', included: true },
            { text: 'API & Backend', included: true },
            { text: 'Publication stores', included: true },
            { text: 'Fonctionnalités IA', included: false }
        ]
    },
    {
        id: 4,
        title: 'Sur Mesure',
        category: 'Premium',
        description: 'Solution complète dédiée à vos ambitions les plus ambitieuses.',
        price: 'Sur',
        priceSuffix: 'devis personnalisé',
        icon: 'ph:diamond',
        popular: false,
        features: [
            { text: 'Tout de Professionnel', included: true },
            { text: 'Architecture dédiée', included: true },
            { text: 'Intégration IA & IoT', included: true },
            { text: 'Équipe dédiée', included: true },
            { text: 'Support prioritaire 24/7', included: true },
            { text: 'SLA garanti', included: true },
            { text: 'Évolutions illimitées', included: true }
        ]
    }
];

const addons = [
    {
        icon: 'ph:magnifying-glass',
        price: '+500€',
        title: 'SEO Avancé',
        description: 'Audit, optimisation technique, stratégie de contenu et suivi de positionnement.'
    },
    {
        icon: 'ph:paint-brush',
        price: '+800€',
        title: 'Identité Visuelle',
        description: 'Logo, charte graphique, palettes de couleurs et guidelines complète.'
    },
    {
        icon: 'ph:chat-circle-dots',
        price: '+400€',
        title: 'Chatbot IA',
        description: 'Assistant conversationnel intelligent pour le support et la qualification de leads.'
    },
    {
        icon: 'ph:chart-line-up',
        price: '+600€',
        title: 'Analytics Pro',
        description: 'Dashboard sur mesure, tracking avancé, KPIs et rapports automatisés.'
    },
    {
        icon: 'ph:shield-check',
        price: '+300€',
        title: 'Sécurité Renforcée',
        description: 'SSL, firewall, protection DDoS, audit de sécurité et conformité RGPD.'
    },
    {
        icon: 'ph:translate',
        price: '+350€',
        title: 'Multilingue',
        description: 'Interface traduite en 2 à 5 langues avec gestion de contenu localisé.'
    },
    {
        icon: 'ph:rocket-launch',
        price: '+200€',
        title: 'Hébergement Premium',
        description: 'CDN mondial, certificat SSL, sauvegardes quotidiennes et uptime 99.9%.'
    },
    {
        icon: 'ph:graduation-cap',
        price: '+400€',
        title: 'Formation',
        description: 'Sessions de formation pour utiliser et gérer votre projet en toute autonomie.'
    }
];

const faqs = [
    {
        question: 'Les prix affichés sont-ils des prix fixes ?',
        answer: 'Les prix indiqués sont des tarifs de départ. Chaque projet est unique, nous ajustons le devis en fonction de la complexité et des fonctionnalités spécifiques. Nous ne facturons jamais de frais cachés — le devis validé est le prix final.'
    },
    {
        question: 'Quels sont les délais de livraison ?',
        answer: 'Un site vitrine est livré en 2 à 3 semaines, un e-commerce en 4 à 6 semaines et une application mobile en 6 à 10 semaines. Ces délais peuvent varier selon la complexité, mais nous nous engageons sur un planning défini dès le départ.'
    },
    {
        question: 'Comment se passe le paiement ?',
        answer: 'Nous fonctionnons en 3 étapes : 30% à la signature du devis, 40% à mi-projet lors de la validation de la maquette, et 30% à la livraison. Pour les projets sur mesure, nous proposons des paiements mensuels adaptés à vos besoins.'
    },
    {
        question: 'Que se passe-t-il après la livraison ?',
        answer: 'Nous offrons 30 jours de support gratuit après la livraison pour corriger tout bug. Au-delà, nous proposons des contrats de maintenance mensuelle pour les mises à jour, la sécurité et l\'ajout de nouvelles fonctionnalités.'
    },
    {
        question: 'Puis-je modifier le périmètre en cours de projet ?',
        answer: 'Bien sûr. Nous travaillons en méthode agile, ce qui permet d\'ajuster le périmètre à chaque sprint. Les modifications mineures sont incluses. Pour les changements majeurs, nous établissons un avenant au devis avec une estimation transparente.'
    },
    {
        question: 'Proposez-vous de la maintenance ?',
        answer: 'Oui, nous proposons des forfaits de maintenance à partir de 79€/mois incluant les mises à jour de sécurité, les sauvegardes, le monitoring et des heures de développement pour les évolutions mineures.'
    }
];

export function Tarifs() {
    const [openFaq, setOpenFaq] = useState<number | null>(null);
    const [priceActive, setPriceActive] = useState(false);

    // FAQ toggle - CSS handles animation
    const toggleFaq = (index: number) => {
        if (openFaq === index) {
            setOpenFaq(null);
        } else {
            setOpenFaq(index);
        }
    };

    // Reveal on scroll effect
    useEffect(() => {
        const observer = new IntersectionObserver((entries) => {
            entries.forEach(entry => {
                if (entry.isIntersecting) {
                    entry.target.classList.add('active');
                    observer.unobserve(entry.target);
                }
            });
        }, { rootMargin: '0px 0px -60px 0px', threshold: 0.1 });

        const revealElements = document.querySelectorAll('.reveal, .reveal-left, .reveal-right, .reveal-scale');
        revealElements.forEach(el => observer.observe(el));

        return () => {
            revealElements.forEach(el => observer.unobserve(el));
        };
    }, []);

    // Price reveal effect
    useEffect(() => {
        const observer = new IntersectionObserver((entries) => {
            entries.forEach(entry => {
                if (entry.isIntersecting) {
                    setPriceActive(true);
                    observer.unobserve(entry.target);
                }
            });
        }, { threshold: 0.5 });

        const priceElements = document.querySelectorAll('.price-value');
        priceElements.forEach(el => observer.observe(el));

        return () => {
            priceElements.forEach(el => observer.unobserve(el));
        };
    }, []);

    return (
        <div className="tarifs-page">
            {/* HERO Section */}
            <section className="hero-section mesh-gradient">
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
                        <div className="hero-grid-bg" />

                        {/* Floating shapes */}
                        <div className="floating-shape-1" />
                        <div className="floating-shape-2" />

                        <div className="hero-content-wrapper">
                            {/* <div className="reveal">
                            <span className="tag">Tarifs — 2024</span>
                            </div> */}

                            <h1 className="reveal d1 tarif-title">
                                <span className="block">Des prix</span>
                                <span className="block text-outline-accent" data-hover>justes</span>
                                <span className="block">et clairs<span className="text-neutral-500">.</span></span>
                            </h1>

                            <div className="reveal d2 hero-description">
                                <p>
                                    Pas de surprise, pas de coûts cachés. Chaque projet est unique, mais notre transparence est constante.
                                </p>
                                <div className="hero-stats">
                                    <div>
                                        <div className="stat-number">4</div>
                                        <div className="stat-label">Formules</div>
                                    </div>
                                    <div>
                                        <div className="stat-number">0€</div>
                                        <div className="stat-label">Frais cachés</div>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <div className="scroll-indicator reveal d4">
                            <div className="scroll-line">
                                <div className="scroll-line-inner" />
                            </div>
                        </div>
                    </div>
                </div>
            </section>

            {/* PRICING CARDS Section */}
            <section className="pricing-section">
                <div className="section-wrapper">
                    <div className="section-header reveal">
                        <div className="header-line" />
                        <span className="header-tag">Nos formules</span>
                    </div>

                    <div className="pricing-grid">
                        {pricingPlans.map((plan, index) => (
                            <div
                                key={plan.id}
                                className={`pricing-card reveal ${plan.popular ? 'featured' : ''} d${index}`}
                                data-hover>
                                <div className="pricing-card-header">
                                    <div className="pricing-icon-wrapper">
                                        <div className="pricing-icon">
                                            <Icon icon={plan.icon} width={20} />
                                        </div>
                                        <span className="pricing-category">{plan.category}</span>
                                    </div>
                                    {plan.popular && (
                                        <span className="tag popular-tag">Populaire</span>
                                    )}
                                    <h3 className="pricing-title">{plan.title}</h3>
                                    <p className="pricing-description">{plan.description}</p>
                                </div>

                                <div className="pricing-price">
                                    <div className="price-wrapper">
                                        <span className={`price-value ${priceActive ? 'active' : ''}`}>
                                            {plan.price}
                                        </span>
                                        <span className="price-currency">€</span>
                                    </div>
                                    <span className="price-suffix">{plan.priceSuffix}</span>
                                </div>

                                <div className="pricing-features">
                                    {plan.features.map((feature, idx) => (
                                        <div key={idx} className="check-item">
                                            <Icon
                                                icon={feature.included ? 'ph:check' : 'ph:x'}
                                                width={16}
                                                className={feature.included ? 'text-neutral-500' : 'text-neutral-700'}
                                            />
                                            <span className={feature.included ? 'text-neutral-300' : 'text-neutral-600'}>
                                                {feature.text}
                                            </span>
                                        </div>
                                    ))}
                                </div>

                                <Link
                                    to="/contact"
                                    className={`magnetic-btn pricing-btn ${plan.popular ? 'pricing-btn-featured' : ''}`}
                                    data-hover
                                >
                                    {plan.id === 4 ? 'Nous contacter' : 'Choisir'}
                                </Link>
                            </div>
                        ))}
                    </div>
                </div>
            </section>

            {/* COMPARISON TABLE Section */}
            <section className="comparison-section mesh-gradient">
                <div className="section-wrapper">
                    <div className="comparison-header reveal">
                        <span className="section-tag">Détail</span>
                        <h2 className="section-title">
                            <span className="text-outline">Comparatif</span>
                        </h2>
                    </div>

                    <div className="comparison-table-wrapper reveal-scale">
                        <table className="comparison-table">
                            <thead>
                                <tr>
                                    <th className="compare-cell">Fonctionnalité</th>
                                    <th className="compare-cell">Essentiel</th>
                                    <th className="compare-cell featured-cell">Pro</th>
                                    <th className="compare-cell">Application</th>
                                    <th className="compare-cell">Sur Mesure</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr className="compare-row">
                                    <td className="compare-cell">Pages</td>
                                    <td className="compare-cell">5 max</td>
                                    <td className="compare-cell featured-cell">Illimitées</td>
                                    <td className="compare-cell">—</td>
                                    <td className="compare-cell">Illimitées</td>
                                </tr>
                                <tr className="compare-row">
                                    <td className="compare-cell">Design personnalisé</td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                    <td className="compare-cell featured-cell"><Icon icon="ph:check" width={16} className="text-neutral-300" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                </tr>
                                <tr className="compare-row">
                                    <td className="compare-cell">Responsive</td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                    <td className="compare-cell featured-cell"><Icon icon="ph:check" width={16} className="text-neutral-300" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                </tr>
                                <tr className="compare-row">
                                    <td className="compare-cell">E-commerce</td>
                                    <td className="compare-cell"><Icon icon="ph:minus" width={16} className="text-neutral-800" /></td>
                                    <td className="compare-cell featured-cell"><Icon icon="ph:check" width={16} className="text-neutral-300" /></td>
                                    <td className="compare-cell"><Icon icon="ph:minus" width={16} className="text-neutral-800" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                </tr>
                                <tr className="compare-row">
                                    <td className="compare-cell">CMS administrable</td>
                                    <td className="compare-cell"><Icon icon="ph:minus" width={16} className="text-neutral-800" /></td>
                                    <td className="compare-cell featured-cell"><Icon icon="ph:check" width={16} className="text-neutral-300" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                </tr>
                                <tr className="compare-row">
                                    <td className="compare-cell">Animations avancées</td>
                                    <td className="compare-cell"><Icon icon="ph:minus" width={16} className="text-neutral-800" /></td>
                                    <td className="compare-cell featured-cell"><Icon icon="ph:check" width={16} className="text-neutral-300" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                </tr>
                                <tr className="compare-row">
                                    <td className="compare-cell">Application mobile</td>
                                    <td className="compare-cell"><Icon icon="ph:minus" width={16} className="text-neutral-800" /></td>
                                    <td className="compare-cell featured-cell"><Icon icon="ph:minus" width={16} className="text-neutral-800" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                </tr>
                                <tr className="compare-row">
                                    <td className="compare-cell">Intégration IA</td>
                                    <td className="compare-cell"><Icon icon="ph:minus" width={16} className="text-neutral-800" /></td>
                                    <td className="compare-cell featured-cell"><Icon icon="ph:minus" width={16} className="text-neutral-800" /></td>
                                    <td className="compare-cell"><Icon icon="ph:minus" width={16} className="text-neutral-800" /></td>
                                    <td className="compare-cell"><Icon icon="ph:check" width={16} className="text-neutral-500" /></td>
                                </tr>
                                <tr className="compare-row">
                                    <td className="compare-cell">Support</td>
                                    <td className="compare-cell">Email</td>
                                    <td className="compare-cell featured-cell">Prioritaire</td>
                                    <td className="compare-cell">Prioritaire</td>
                                    <td className="compare-cell">24/7</td>
                                </tr>
                                <tr className="compare-row">
                                    <td className="compare-cell border-b-0">Livraison</td>
                                    <td className="compare-cell border-b-0">2-3 semaines</td>
                                    <td className="compare-cell featured-cell border-b-0 rounded-b-xl">4-6 semaines</td>
                                    <td className="compare-cell border-b-0">6-10 semaines</td>
                                    <td className="compare-cell border-b-0">Sur mesure</td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </div>
            </section>

            {/* ADD-ONS Section */}
            <section className="addons-section">
                <div className="section-wrapper">
                    <div className="section-header reveal">
                        <div className="header-line" />
                        <span className="header-tag">Options</span>
                    </div>

                    <div className="addons-header reveal">
                        <h2 className="addons-title">
                            Compléments<br /><span className="text-neutral-600 font-light">à la carte</span>
                        </h2>
                        <p className="addons-description">
                            Ajoutez ces modules à n'importe quelle formule pour étendre les capacités de votre projet.
                        </p>
                    </div>

                    <div className="addons-grid">
                        {addons.map((addon, index) => (
                            <div
                                key={index}
                                className={`addon-card reveal d${index % 7}`}
                                data-hover
                            >
                                <div className="addon-header">
                                    <Icon icon={addon.icon} width={24} className="text-neutral-500" />
                                    <span className="addon-price">{addon.price}</span>
                                </div>
                                <h3 className="addon-title">{addon.title}</h3>
                                <p className="addon-description">{addon.description}</p>
                            </div>
                        ))}
                    </div>
                </div>
            </section>

            {/* PROCESS Section */}
            <section className="process-section">
                <div className="process-gradient" />

                <div className="section-wrapper">
                    <div className="process-header reveal">
                        <span className="section-tag">Comment ça marche</span>
                        <h2 className="section-title">
                            <span className="text-outline">Processus</span>
                        </h2>
                    </div>

                    <div className="process-grid">
                        <div className="process-line" />

                        {[
                            { number: '01', title: 'Appel découverte', description: 'On discute de votre projet, vos objectifs et vos contraintes. C\'est gratuit et sans engagement.' },
                            { number: '02', title: 'Proposition détaillée', description: 'Vous recevez un devis clair avec périmètre, planning et prix fixe. Zéro surprise.' },
                            { number: '03', title: 'On construit ensemble', description: 'Sprints itératifs, démos hebdomadaires et livraison dans les temps.' }
                        ].map((step, index) => (
                            <div
                                key={index}
                                className={`process-step reveal ${index === 1 ? 'd2' : index === 2 ? 'd4' : ''}`}
                                data-hover
                            >
                                <div className="process-step-circle">
                                    <span className="process-step-number">{step.number}</span>
                                    <div className={`process-step-dot bg-neutral-${index === 2 ? '400' : '700'}`} />
                                </div>
                                <h3 className="process-step-title">{step.title}</h3>
                                <p className="process-step-description">{step.description}</p>
                            </div>
                        ))}
                    </div>
                </div>
            </section>

            {/* FAQ Section */}
            <section className="faq-section">
                <div className="section-wrapper faq-wrapper">
                    <div className="faq-header reveal">
                        <span className="section-tag">Questions</span>
                        <h2 className="section-title">
                            <span className="text-outline">FAQ</span>
                        </h2>
                    </div>

                    <div className="faq-list">
                        {faqs.map((faq, index) => (
                            <div
                                key={index}
                                className={`faq-item d${index} ${openFaq === index ? 'open' : ''}`}
                                data-hover
                            >
                                <button
                                    className="faq-toggle"
                                    onClick={() => toggleFaq(index)}
                                >
                                    <span className="faq-question">{faq.question}</span>
                                    <Icon
                                        icon="ph:plus"
                                        width={20}
                                        className="faq-icon text-neutral-500"
                                    />
                                </button>
                                <div
                                    className={`faq-answer ${openFaq === index ? 'open' : ''}`}
                                >
                                    <p className="faq-answer-text">{faq.answer}</p>
                                </div>
                            </div>
                        ))}
                    </div>
                </div>
            </section>

            {/* CTA Section */}
            <section className="cta-section">
                <div className="cta-gradient" />

                <div className="section-wrapper">
                    <div className="cta-content reveal">
                        <h2 className="cta-title">
                            <span className="text-outline-accent cursor-pointer" data-hover>On</span>
                            <span className="text-outline-accent cursor-pointer" data-hover>discute ?</span>
                        </h2>
                        <p className="cta-description">
                            Premier appel gratuit. Sans engagement. Juste une conversation sur votre projet.
                        </p>

                        <div className="cta-buttons">
                            <Link
                                to="/contact"
                                className="magnetic-btn cta-btn-primary"
                                data-hover
                            >
                                Réserver un appel
                                <Icon icon="ph:arrow-right-bold" width={16} />
                            </Link>
                            <a
                                href="mailto:hello@studio.dev"
                                className="magnetic-btn cta-btn-secondary"
                                data-hover
                            >
                                hello@studio.dev
                            </a>
                        </div>
                    </div>
                </div>
            </section>
        </div>
    );
}
