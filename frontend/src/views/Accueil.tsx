import { HeroSection } from '../components/HeroSection';
import '@/assets/styles/Accueil.css';

export function Accueil() {
    return (
        <div>
            <HeroSection />

            <div>
                <section className='offres' id="offres">
                    <div className="section-tag">Ce que nous proposons</div>
                    <h2 className="section-title text-white">Trois offres. Une philosophie.</h2>
                    <p className="section-sub">Toute mission commence par un cadrage. Nous refusons de coder ce que nous n'avons pas d'abord compris.</p>

                    <div className="offres-grid">

                        <div className="offre-card">
                            <div className="offre-num">01</div>
                            <div className="offre-icon">
                                <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3" /><path d="M12 1v4M12 19v4M4.22 4.22l2.83 2.83M16.95 16.95l2.83 2.83M1 12h4M19 12h4M4.22 19.78l2.83-2.83M16.95 7.05l2.83-2.83" /></svg>
                            </div>
                            <div className="offre-title">Audit & Architecture SI</div>
                            <div className="offre-desc">Nous analysons votre organisation, cartographions vos flux d'information, identifions les dysfonctionnements structurels et concevons une architecture cible adaptée à vos réalités — avant toute ligne de code.</div>
                            <div className="offre-tags">
                                <span className="offre-tag">Diagnostic</span>
                                <span className="offre-tag">Modélisation</span>
                                <span className="offre-tag">Architecture</span>
                                <span className="offre-tag">Recommandation</span>
                            </div>
                        </div>

                        <div className="offre-card featured">
                            <div className="offre-num">02</div>
                            <div className="offre-icon">
                                <svg viewBox="0 0 24 24"><rect x="2" y="3" width="20" height="14" rx="2" /><path d="M8 21h8M12 17v4" /></svg>
                            </div>
                            <div className="offre-title">Ingénierie & Intégration</div>
                            <div className="offre-desc">Conception et développement de systèmes sur mesure. Intégration de systèmes existants en silos. APIs, interopérabilité, déploiement sécurisé. Nous construisons ce que nous avons pensé — pas ce qu'un cahier des charges IA a généré.</div>
                            <div className="offre-tags">
                                <span className="offre-tag">Développement</span>
                                <span className="offre-tag">API</span>
                                <span className="offre-tag">DevOps</span>
                                <span className="offre-tag">Sécurité</span>
                            </div>
                        </div>

                        <div className="offre-card">
                            <div className="offre-num">03</div>
                            <div className="offre-icon">
                                <svg viewBox="0 0 24 24"><path d="M12 2L2 7l10 5 10-5-10-5zM2 17l10 5 10-5M2 12l10 5 10-5" /></svg>
                            </div>
                            <div className="offre-title">Formation & Accompagnement</div>
                            <div className="offre-desc">Transfert de compétences. Montée en charge de vos équipes. Coaching technique. Nous ne vendons pas la dépendance — nous visons l'autonomie.</div>
                            <div className="offre-tags">
                                <span className="offre-tag">Coaching</span>
                                <span className="offre-tag">Formation</span>
                                <span className="offre-tag">Mentorat</span>
                                <span className="offre-tag">Support</span>
                            </div>
                        </div>

                    </div>
                </section>
            </div>
        </div>
    );
}
