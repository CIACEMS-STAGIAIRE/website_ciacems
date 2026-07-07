import { useState } from 'react';
import { HeroSection } from '../../components/HeroSection';
import '@/assets/styles/public/Accueil.css';
import { api } from '@/api';

export function Accueil() {
    const [nom, setNom] = useState('');
    const [email, setEmail] = useState('');
    const [nature, setNature] = useState('');
    const [message, setMessage] = useState('');
    const [status, setStatus] = useState<'idle' | 'sending' | 'sent' | 'error'>('idle');

    const handleSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        setStatus('sending');
        try {
            await api.contactMessages.create({ nom, email, sujet: nature, message });
            setStatus('sent');
            setNom(''); setEmail(''); setNature(''); setMessage('');
        } catch (err) {
            console.error(err);
            setStatus('error');
        }
    };
    return (
        <div className="accueil-wrapper">
            <HeroSection />
            <div className="accueil-wrapper">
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

                <section id="manifeste">
                    <div className="manifeste-inner">
                        <div className="accueil-wrapper">
                            <div className="section-tag">Notre manifeste</div>
                            <blockquote className="manifeste-quote">
                                L'informatique n'a pas été inventée pour numériser une comptabilité. Elle est née d'une <em>question philosophique</em> sur la nature même du calcul.
                            </blockquote>
                        </div>
                        <div className="manifeste-body">
                            <p>Turing n'a pas conçu sa machine pour automatiser des tâches. Il répondait à un problème de <strong>décidabilité</strong> — une question mathématique d'une profondeur vertigineuse. De cette question est née une civilisation entière.</p>
                            <p>En Afrique, et particulièrement en Côte d'Ivoire, l'informatique a été reçue comme un produit fini à consommer. Des outils pensés ailleurs, pour des réalités qui ne sont pas les nôtres. Le résultat : des systèmes inadaptés, des données souveraines perdues, des problèmes africains profonds qui n'ont jamais trouvé leur formalisation computationnelle.</p>
                            <p><strong>CIACEMS existe pour combler cet écart.</strong> Nous ne déployons pas des solutions importées. Nous analysons, modélisons, concevons — puis nous construisons. L'ingénierie avant le code. La pensée avant l'outil.</p>
                        </div>
                    </div>
                </section>

                {/* APPROCHE */}
                <section id="approche">
                    <div className="section-tag">Notre méthode</div>
                    <h2 className="section-title text-white">Nous pensons d'abord. Nous codons ensuite.</h2>
                    <p className="section-sub">Chaque mission suit un protocole rigoureux. Le cadrage est une prestation à part entière — payante, documentée, essentielle.</p>

                    <div className="approche-steps">
                        <div className="step">
                            <div className="step-num">01</div>
                            <div className="step-title">Cadrage</div>
                            <div className="step-body">Session d'immersion dans votre organisation. Nous posons les vraies questions. Nous produisons le cahier des charges — pas vous, pas une IA.</div>
                        </div>
                        <div className="step">
                            <div className="step-num">02</div>
                            <div className="step-title">Modélisation</div>
                            <div className="step-body">Formalisation des flux, des données, des contraintes. Architecture logique avant architecture technique. Le système existe sur papier avant d'exister en code.</div>
                        </div>
                        <div className="step">
                            <div className="step-num">03</div>
                            <div className="step-title">Construction</div>
                            <div className="step-body">Développement itératif, documenté, testé. Stack moderne et adapté. L'IA est utilisée comme amplificateur — jamais comme substitut au jugement d'ingénierie.</div>
                        </div>
                        <div className="step">
                            <div className="step-num">04</div>
                            <div className="step-title">Transfert</div>
                            <div className="step-body">Formation de vos équipes. Documentation exhaustive. Nous ne créons pas de dépendance. Votre système doit pouvoir vous appartenir pleinement.</div>
                        </div>
                    </div>
                </section>

                {/* FORMATION */}
                <section id="formation">
                    <div className="section-tag">Bras formation</div>
                    <h2 className="section-title text-white">Former des ingénieurs qui pensent.</h2>
                    <p className="section-sub">Pas des développeurs qui exécutent. Des esprits capables de formaliser un problème avant de chercher une solution.</p>

                    <div className="formation-inner">
                        <div className="formation-tracks">

                            <div className="track active">
                                <div className="track-label">Parcours A · Étudiants en cursus</div>
                                <div className="track-title">Fondements & Pensée Algorithmique</div>
                                <div className="track-desc">Un parcours long qui s'intègre à côté des études. Histoire et philosophie de l'informatique. Algorithmique fondamentale. Modélisation de problèmes réels ivoiriens. L'IA comme outil de vérification — pas de délégation de la pensée.</div>
                            </div>

                            <div className="track">
                                <div className="track-label">Parcours B · Jeunes diplômés</div>
                                <div className="track-title">Bootcamp Compétences Démontrables</div>
                                <div className="track-desc">6 à 12 semaines intensives. Diagnostic individuel des lacunes. Projet réel porté de bout en bout. Portfolio vérifiable. Mise en relation directe avec des entreprises partenaires qui recrutent sur les compétences démontrées, pas sur le diplôme.</div>
                            </div>

                            <div className="track">
                                <div className="track-label">Pour les entreprises</div>
                                <div className="track-title">Recrutement par Compétences</div>
                                <div className="track-desc">Vous définissez vos besoins réels. Nous formons les profils qui y correspondent. Vous cofinancez la formation, vous accédez en priorité aux meilleurs apprenants. Un pont structuré entre le marché de l'emploi et vos besoins réels.</div>
                            </div>

                        </div>

                        <div className="formation-aside">
                            <div className="aside-card">
                                <h3>Notre différence pédagogique</h3>

                                <div className="aside-item">
                                    <div className="aside-dot"></div>
                                    <p><strong>Substance d'abord</strong> — On comprend avant d'utiliser. Turing, Shannon, Dijkstra : pourquoi les choses sont comme elles sont.</p>
                                </div>

                                <div className="aside-item">
                                    <div className="aside-dot"></div>
                                    <p><strong>L'IA comme amplificateur</strong> — Nos apprenants savent ce que l'IA fait et pourquoi. Ils l'utilisent là où elle est pertinente, pas là où elle les dispense de penser.</p>
                                </div>

                                <div className="aside-item">
                                    <div className="aside-dot"></div>
                                    <p><strong>Problèmes africains réels</strong> — Pas des exercices abstraits. Des cas tirés des réalités ivoiriennes et sous-régionales.</p>
                                </div>

                                <div className="aside-item">
                                    <div className="aside-dot"></div>
                                    <p><strong>Sortie tangible</strong> — Un projet documenté, un portfolio, une certification vérifiable. Pas un diplôme de plus.</p>
                                </div>
                            </div>
                        </div>
                    </div>
                </section>

                {/* ÉTHIQUE */}
                <section id="ethique">
                    <div className="ethique-inner">
                        <div className="section-tag" style={{ justifyContent: 'center' }}>Notre charte</div>
                        <h2 className="ethique-statement">
                            Nous construisons des systèmes qui <em>révèlent</em> la vérité — jamais qui la dissimulent.
                        </h2>
                        <p className="ethique-body">
                            Dans un contexte où la technologie peut être instrumentalisée pour opacifier, falsifier ou contourner, CIACEMS pose une ligne claire : nous ne concevons pas de systèmes dont la fonction est de falsifier des données, de contourner des processus légaux ou de servir des intérêts contraires à l'intérêt général. Ce n'est pas une posture. C'est un filtre qui détermine avec qui nous travaillons.
                        </p>
                        <div className="ethique-pills">
                            <span className="ethique-pill">Transparence par conception</span>
                            <span className="ethique-pill">Refus de la complicité technique</span>
                            <span className="ethique-pill">Souveraineté des données</span>
                            <span className="ethique-pill">Responsabilité assumée</span>
                            <span className="ethique-pill">Indépendance de jugement</span>
                        </div>
                    </div>
                </section>

                {/* CONTACT */}
                <section id="contact">
                    <div className="section-tag">Nous saisir</div>
                    <h2 className="section-title text-white">Une mission commence par une conversation.</h2>
                    <p className="section-sub">Toute demande sérieuse mérite un cadrage sérieux. Décrivez votre contexte — nous vous répondons avec précision.</p>

                    <div className="contact-inner">
                        <div className="contact-form">
                            {status === 'sent' && (
                                <div style={{ padding: '12px 16px', borderRadius: '8px', background: 'rgba(0,200,100,0.1)', border: '1px solid rgba(0,200,100,0.3)', color: '#00c864', marginBottom: '16px' }}>
                                    Message envoyé avec succès ! Nous vous répondrons rapidement.
                                </div>
                            )}
                            {status === 'error' && (
                                <div style={{ padding: '12px 16px', borderRadius: '8px', background: 'rgba(200,0,0,0.1)', border: '1px solid rgba(200,0,0,0.3)', color: '#ff4444', marginBottom: '16px' }}>
                                    Une erreur est survenue. Veuillez réessayer.
                                </div>
                            )}
                            <form onSubmit={handleSubmit} style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
                            <div className="form-group">
                                <label>Nom &amp; Organisation</label>
                                <input type="text" placeholder="Votre nom — votre structure" value={nom} onChange={e => setNom(e.target.value)} required />
                            </div>
                            <div className="form-group">
                                <label>Email professionnel</label>
                                <input type="email" placeholder="contact@votre-organisation.ci" value={email} onChange={e => setEmail(e.target.value)} required />
                            </div>
                            <div className="form-group">
                                <label>Nature de la demande</label>
                                <select value={nature} onChange={e => setNature(e.target.value)} required>
                                    <option value="">Sélectionner...</option>
                                    <option>Audit &amp; Architecture SI</option>
                                    <option>Ingénierie &amp; Intégration</option>
                                    <option>Gouvernance des données</option>
                                    <option>Formation — Étudiants</option>
                                    <option>Formation — Entreprise</option>
                                    <option>Autre / Conseil préalable</option>
                                </select>
                            </div>
                            <div className="form-group">
                                <label>Décrivez votre contexte</label>
                                <textarea rows={5} placeholder="Quel est le problème que vous cherchez à résoudre ?" value={message} onChange={e => setMessage(e.target.value)} required></textarea>
                            </div>
                            <button type="submit" className="btn-primary"
                                disabled={status === 'sending'}
                                style={{ alignSelf: 'flex-start', border: 'none', cursor: status === 'sending' ? 'wait' : 'pointer', background:'#E8A820',
                                    padding: '10px 15px', borderRadius: '12px', fontSize: '18px'
                                 }}>
                                {status === 'sending' ? 'Envoi...' : 'Soumettre la demande'}
                            </button>
                            </form>
                        </div>

                        <div className="contact-info">
                            <p>Nous ne répondons pas aux demandes sans contexte. <strong>Décrivez votre problème réel</strong> — c'est la seule façon pour nous d'évaluer si nous pouvons vous apporter une valeur genuine.</p>

                            <div className="contact-detail">
                                <div className="detail-item">
                                    <div className="detail-icon">
                                        <svg viewBox="0 0 24 24"><path d="M21 10c0 7-9 13-9 13s-9-6-9-13a9 9 0 0 1 18 0z" /><circle cx="12" cy="10" r="3" /></svg>
                                    </div>
                                    <div className="detail-text">
                                        <strong>Localisation</strong>
                                        Abidjan, Côte d'Ivoire
                                    </div>
                                </div>
                                <div className="detail-item">
                                    <div className="detail-icon">
                                        <svg viewBox="0 0 24 24"><path d="M4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2z" /><polyline points="22,6 12,13 2,6" /></svg>
                                    </div>
                                    <div className="detail-text">
                                        <strong>Email</strong>
                                        contact@ciacems.ci
                                    </div>
                                </div>
                                <div className="detail-item">
                                    <div className="detail-icon">
                                        <svg viewBox="0 0 24 24"><path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm-2 14.5v-9l6 4.5-6 4.5z" /></svg>
                                    </div>
                                    <div className="detail-text">
                                        <strong>Interventions</strong>
                                        Côte d'Ivoire · Afrique de l'Ouest · Régional
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </section>
            </div>
        </div>
    );
}
