<script setup lang="ts">
import SystemScene from '../components/SystemScene.vue'
import SectionHeading from '../components/SectionHeading.vue'
import CallToAction from '../components/CallToAction.vue'
import DocumentDemo from '../components/DocumentDemo.vue'
import StatsBand from '../components/StatsBand.vue'
import WorkCarousel from '../components/WorkCarousel.vue'
import FdfpBadge from '../components/FdfpBadge.vue'
import { aiUses, commitments, expertises, method, principles, tracks } from '../content'
import { catalogModules } from '../schoolCatalog'
import { useReveal } from '../composables/useReveal'
useReveal()
</script>

<template>
  <section class="hero wrap" aria-labelledby="hero-title">
    <div class="hero-topline">
      <p class="eyebrow"><span></span>Cabinet d’ingénierie informatique</p>
    </div>
    <div class="hero-grid">
      <div class="hero-copy">
        <h1 id="hero-title" class="reveal">Nous ne vendons<br>pas du <span class="blue">code.</span><br>Nous construisons<br><em>vos systèmes.</em></h1>
        <p class="hero-description reveal">Nous concevons, développons et intégrons des logiciels et des infrastructures adaptés à vos usages et à vos contraintes, de l’analyse du besoin jusqu’à la mise en service et la formation de vos équipes.</p>
        <div class="hero-actions reveal">
          <RouterLink to="/services" class="button gold">Explorer nos expertises <span aria-hidden="true">↗</span></RouterLink>
          <RouterLink :to="{ path: '/contact', query: { sujet: 'Demande de devis ou de consultation' } }" class="button outline">Demander un devis ou une consultation <span aria-hidden="true">↗</span></RouterLink>
        </div>
      </div>
      <SystemScene />
    </div>
  </section>

  <StatsBand />

  <section id="expertises" class="wrap section">
    <div class="heading-row">
      <SectionHeading eyebrow="01 / Expertises" title="Ce que nous faisons, du cadrage à l’autonomie." description="Quatre domaines complémentaires, mobilisés selon votre besoin : concevoir le système, le construire, l’automatiser et le transmettre." />
      <RouterLink class="text-link" to="/services">Toutes nos expertises <span aria-hidden="true">↗</span></RouterLink>
    </div>
    <div class="expertise-grid">
      <article v-for="item in expertises" :key="item.id" class="expertise reveal">
        <svg class="expertise-art" viewBox="0 0 160 96" fill="none" aria-hidden="true">
          <template v-if="item.id === 'architecture'">
            <rect x="8" y="10" width="40" height="24" /><rect x="60" y="10" width="40" height="24" /><rect x="112" y="10" width="40" height="24" />
            <rect class="accent" x="44" y="62" width="72" height="24" />
            <path d="M28 34v14h52v14M80 34v28M132 34v14H80" />
          </template>
          <template v-else-if="item.id === 'logiciels'">
            <rect x="6" y="12" width="70" height="52" /><path d="M6 24h70" /><path d="M18 36h30M18 46h44M18 56h22" />
            <rect x="96" y="30" width="58" height="52" /><path d="M96 42h58" />
            <path class="accent" d="M76 48h20M88 42l8 6-8 6" />
          </template>
          <template v-else-if="item.id === 'ia'">
            <path d="M10 10h34l10 10v54H10Z" /><path d="M18 32h26M18 42h26M18 52h18" />
            <circle cx="88" cy="26" r="6" /><circle cx="88" cy="56" r="6" /><circle cx="112" cy="41" r="6" />
            <path d="M54 41h28M94 28l12 10M94 54l12-10" />
            <rect class="accent" x="126" y="28" width="26" height="26" /><path class="accent" d="m132 41 5 5 9-10M118 41h8" />
          </template>
          <template v-else>
            <path d="M10 82h40V62h40V42h40V22h20" />
            <circle cx="30" cy="50" r="7" /><circle cx="70" cy="30" r="7" /><circle class="accent" cx="110" cy="12" r="7" />
            <path d="M30 57v8M70 37v8M110 19v8" />
          </template>
        </svg>
        <h3>{{ item.title }}</h3>
        <p class="expertise-benefit">{{ item.benefit }}</p>
        <p>{{ item.description }}</p>
        <ul class="expertise-services">
          <li v-for="service in item.services" :key="service">{{ service }}</li>
        </ul>
        <FdfpBadge v-if="item.id === 'formation'" class="expertise-fdfp" />
        <a v-if="item.link.to.startsWith('#')" :href="item.link.to" class="text-link">{{ item.link.label }} <span aria-hidden="true">↓</span></a>
        <RouterLink v-else :to="item.link.to" class="text-link">{{ item.link.label }} <span aria-hidden="true">↗</span></RouterLink>
      </article>
    </div>
  </section>

  <section id="realisations" class="work-section section" aria-labelledby="realisations-title">
    <div class="wrap">
      <div class="heading-row">
        <div class="section-heading reveal">
          <p class="eyebrow"><span></span>02 / Réalisations</p>
          <h2 id="realisations-title">Des plateformes livrées, accessibles en ligne.</h2>
          <p class="section-description">Plateformes métier, sites institutionnels et services en ligne. Chaque fiche détaille le besoin, notre intervention et ce qui a été livré.</p>
        </div>
        <RouterLink to="/realisations" class="text-link">Toutes les réalisations <span aria-hidden="true">↗</span></RouterLink>
      </div>
    </div>
    <WorkCarousel />
  </section>

  <section id="ia" class="wrap section ai-section" aria-labelledby="ia-title">
    <div class="ai-intro">
      <div class="section-heading reveal">
        <p class="eyebrow"><span></span>03 / IA & automatisation</p>
        <h2 id="ia-title">L’IA là où elle est utile, sous contrôle humain.</h2>
        <p class="section-description">Nous l’utilisons dans notre propre travail et l’intégrons aux outils de nos clients, avec la même règle : une personne habilitée valide ce qui compte.</p>
      </div>
      <div class="ai-uses">
        <article v-for="(use, i) in aiUses" :key="use.title" class="ai-use reveal">
          <span class="mono">{{ i === 0 ? 'A' : 'B' }}</span>
          <h3>{{ use.title }}</h3>
          <p>{{ use.description }}</p>
          <ul><li v-for="point in use.points" :key="point">{{ point }}</li></ul>
        </article>
      </div>
    </div>
    <div class="ai-demo reveal">
      <div class="ai-demo-copy">
        <h3>Exemple : traiter un document entrant</h3>
        <p>Les <strong>contrôles</strong> repèrent les incohérences, la <strong>validation humaine</strong> tranche, et les <strong>droits d’accès</strong> déterminent qui peut valider. Parcourez les cinq étapes.</p>
      </div>
      <DocumentDemo />
    </div>
  </section>

  <section id="approche" class="method-section section" aria-labelledby="approche-title">
    <div class="wrap">
      <div class="section-heading reveal">
        <p class="eyebrow"><span></span>04 / Méthode & engagements</p>
        <h2 id="approche-title">Une mission en quatre étapes, un livrable à chacune.</h2>
        <p class="section-description">Le cadrage est une prestation à part entière, documentée. <span class="signature">La pensée avant l’outil.</span></p>
      </div>
      <ol class="method-steps">
        <li v-for="(step, i) in method" :key="step.step" class="reveal">
          <span class="mono">0{{ i + 1 }}</span>
          <h3>{{ step.step }}</h3>
          <p>{{ step.summary }}</p>
          <p class="method-deliverable"><span>Livrable</span>{{ step.deliverable }}</p>
        </li>
      </ol>
      <div id="charte" class="commitments reveal">
        <div class="commitments-head">
          <h3>Des systèmes fiables, que vous maîtrisez.</h3>
          <p>Nos engagements s’appliquent à chaque mission et déterminent aussi avec qui nous travaillons.</p>
        </div>
        <ul class="commitments-list">
          <li v-for="item in commitments" :key="item[0]"><strong>{{ item[0] }}</strong><span>{{ item[1] }}</span></li>
        </ul>
        <details class="charter-details">
          <summary>Lire notre charte complète <span aria-hidden="true">+</span></summary>
          <div class="charter-body">
            <p>Nous refusons de concevoir des systèmes dont la fonction est de falsifier des données, de contourner des processus légaux ou de servir des intérêts contraires à l’intérêt général.</p>
            <ul><li v-for="p in principles" :key="p">{{ p }}</li></ul>
            <p>Nous défendons une ingénierie qui part des organisations, de leurs contraintes et de leurs données : une technologie comprise et maîtrisée, au service de problèmes concrets.</p>
          </div>
        </details>
      </div>
    </div>
  </section>

  <section id="formations" class="wrap section" aria-labelledby="formations-title">
    <div class="heading-row">
      <div class="section-heading reveal">
        <p class="eyebrow"><span></span>05 / Formations</p>
        <h2 id="formations-title">Concevoir, construire et maîtriser vos outils.</h2>
        <p class="section-description">Des parcours orientés vers des compétences démontrables, pour les étudiants, les jeunes diplômés et les entreprises.</p>
      </div>
      <RouterLink to="/formations" class="text-link">Tous les parcours <span aria-hidden="true">↗</span></RouterLink>
    </div>
    <div class="tracks-grid">
      <article v-for="item in tracks" :key="item.title" class="track reveal">
        <p class="eyebrow">{{ item.audience }}</p>
        <h3>{{ item.title }}</h3>
        <p class="track-duration">{{ item.duration }}</p>
        <p class="track-label">Compétences développées</p>
        <ul><li v-for="skill in item.skills" :key="skill">{{ skill }}</li></ul>
        <p class="track-label">Exemple</p>
        <p>{{ item.example }}</p>
        <p v-if="item.audience === 'Entreprises'" class="track-fdfp"><RouterLink to="/formations#fdfp-title">Éligible au financement FDFP</RouterLink>, CIACEMS étant opérateur de formation habilité.</p>
        <RouterLink :to="{ path: '/contact', query: { sujet: item.title } }" class="text-link">Échanger sur ce parcours <span aria-hidden="true">↗</span></RouterLink>
      </article>
    </div>
    <article class="ai-training reveal">
      <div>
        <p class="eyebrow">Formations IA · Établissements scolaires 2026-2027</p>
        <h3>L’intelligence artificielle au service de l’école.</h3>
        <p>{{ catalogModules.length }} modules pour les enseignants, les ateliers disciplinaires, l’administration et des parcours certifiants, avec un usage responsable des données. Chaque participant repart avec des productions utilisables, par exemple trois fiches de leçons de sa discipline.</p>
      </div>
      <RouterLink to="/formations#catalogue-ecoles" class="button outline">Voir le catalogue IA <span aria-hidden="true">↗</span></RouterLink>
    </article>
  </section>

  <CallToAction />
</template>
