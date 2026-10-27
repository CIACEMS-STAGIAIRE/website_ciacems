<script setup lang="ts">
import { computed, ref } from 'vue'
import PageIntro from '../components/PageIntro.vue'
import CallToAction from '../components/CallToAction.vue'
import SchoolCatalog from '../components/SchoolCatalog.vue'
import FdfpBadge from '../components/FdfpBadge.vue'
import { fdfp, tracks } from '../content'
import { useReveal } from '../composables/useReveal'

useReveal()

const parcours = [
  { id: 'entreprise', label: 'Entreprises' },
  { id: 'etudiants', label: 'Étudiants' },
  { id: 'diplomes', label: 'Jeunes diplômés' }
] as const
const active = ref<(typeof parcours)[number]['id']>('entreprise')
const cible = ref<'ecoles' | 'autres'>('ecoles')
const current = computed(() => active.value === 'etudiants' ? tracks[0] : active.value === 'diplomes' ? tracks[1] : tracks[2])
const pedagogy = [
  ['La substance d’abord', 'Comprendre avant d’utiliser. Turing, Shannon, Dijkstra : pourquoi les choses sont comme elles sont.'],
  ['L’IA comme amplificateur', 'Savoir ce que l’IA fait et pourquoi. L’utiliser là où elle est pertinente, sans lui déléguer le raisonnement.'],
  ['Des problèmes africains réels', 'Des cas issus des réalités ivoiriennes et sous-régionales pour apprendre à formaliser les vrais besoins.'],
  ['Une sortie tangible', 'Un projet documenté, un portfolio et des compétences que l’on peut démontrer.']
]

function selectParcours(id: (typeof parcours)[number]['id']) {
  active.value = id
}
function onParcoursKey(event: KeyboardEvent, index: number) {
  const next = event.key === 'ArrowRight' ? (index + 1) % parcours.length : event.key === 'ArrowLeft' ? (index + parcours.length - 1) % parcours.length : -1
  if (next < 0) return
  event.preventDefault()
  active.value = parcours[next].id
  const buttons = (event.currentTarget as HTMLElement).parentElement?.querySelectorAll<HTMLButtonElement>('button')
  buttons?.[next]?.focus()
}
</script>

<template>
  <PageIntro number="04" eyebrow="Formation & accompagnement" title="Apprendre à construire." accent="D’abord, apprendre à penser." description="Trois parcours : entreprises, étudiants et jeunes diplômés. Pour les établissements privés, le catalogue 2026-2027 forme les équipes à l’intelligence artificielle, dans leurs murs." />

  <section class="wrap fdfp-section" aria-labelledby="fdfp-title">
    <div class="fdfp-copy reveal">
      <FdfpBadge />
      <h2 id="fdfp-title">Des formations éligibles au financement du FDFP.</h2>
      <p>CIACEMS est un opérateur de formation habilité par le Fonds de Développement de la Formation Professionnelle. Les formations destinées à vos équipes peuvent ainsi être présentées au financement du FDFP, selon les dispositifs auxquels votre entreprise a accès, par exemple le plan de formation.</p>
      <RouterLink :to="{ path: '/contact', query: { sujet: 'Formation éligible au financement FDFP' } }" class="text-link">Monter un projet de formation avec nous <span aria-hidden="true">↗</span></RouterLink>
    </div>
    <div class="fdfp-domains reveal">
      <p class="track-label">Domaines d’habilitation</p>
      <ul><li v-for="d in fdfp.domains" :key="d">{{ d }}</li></ul>
      <a :href="fdfp.url" class="text-link" target="_blank" rel="noopener">Consulter la liste officielle du FDFP <span aria-hidden="true">↗</span><span class="sr-only">(nouvel onglet)</span></a>
    </div>
  </section>

  <section class="wrap section catalog-page">
    <div class="track-tabs parcours-tabs" role="tablist" aria-label="Parcours de formation">
      <button v-for="(item, i) in parcours" :id="`parcours-${item.id}`" :key="item.id" type="button" role="tab" :aria-selected="active === item.id" :tabindex="active === item.id ? 0 : -1" :aria-controls="`panel-${item.id}`" @click="selectParcours(item.id)" @keydown.right="onParcoursKey($event, i)" @keydown.left="onParcoursKey($event, i)">{{ item.label }}</button>
    </div>

    <div v-if="active === 'entreprise'" id="panel-entreprise" role="tabpanel" aria-labelledby="parcours-entreprise">
      <div class="cible-switch" role="tablist" aria-label="Cibles du parcours entreprise">
        <button type="button" role="tab" :aria-selected="cible === 'ecoles'" @click="cible = 'ecoles'">Écoles</button>
        <button type="button" role="tab" :aria-selected="cible === 'autres'" @click="cible = 'autres'">Autres entreprises</button>
      </div>
      <SchoolCatalog v-if="cible === 'ecoles'" />
      <article v-else class="training-track company-track">
        <div class="training-number">01<small>ENTREPRISES</small></div>
        <div>
          <p class="eyebrow">{{ current.label }}</p>
          <h2>{{ current.title }}</h2>
          <p>{{ current.description }}</p>
          <p>Vous définissez le métier, le niveau attendu et le calendrier. Nous construisons le parcours avec vos équipes, puis nous transférons la maîtrise.</p>
          <div class="tags"><span v-for="tag in current.tags" :key="tag">{{ tag }}</span></div>
        </div>
        <div class="track-cta">
          <p class="mono">{{ current.duration }}</p>
          <RouterLink :to="{ path: '/contact', query: { sujet: current.title } }" class="button outline">Parlons de ce parcours ↗</RouterLink>
        </div>
      </article>
    </div>

    <article v-else :id="`panel-${active}`" class="training-track company-track" role="tabpanel" :aria-labelledby="`parcours-${active}`">
      <div class="training-number">0{{ active === 'etudiants' ? 2 : 3 }}<small>{{ active === 'etudiants' ? 'ÉTUDIANTS' : 'DIPLÔMÉS' }}</small></div>
      <div>
        <p class="eyebrow">{{ current.label }}</p>
        <h2>{{ current.title }}</h2>
        <p>{{ current.description }}</p>
        <div class="tags"><span v-for="tag in current.tags" :key="tag">{{ tag }}</span></div>
      </div>
      <div class="track-cta">
        <p class="mono">{{ current.duration }}</p>
        <RouterLink :to="{ path: '/contact', query: { sujet: current.title } }" class="button outline">Parlons de ce parcours ↗</RouterLink>
      </div>
    </article>
  </section>

  <section class="section method-band">
    <div class="wrap">
      <p class="eyebrow">Notre différence pédagogique</p>
      <h2>Des outils, oui.<br><em>Du discernement, surtout.</em></h2>
      <div class="capability-grid">
        <article v-for="(item, i) in pedagogy" :key="item[0]" class="reveal">
          <span class="mono">0{{ i + 1 }} /</span>
          <h3>{{ item[0] }}</h3>
          <p>{{ item[1] }}</p>
        </article>
      </div>
    </div>
  </section>
  <CallToAction />
</template>
