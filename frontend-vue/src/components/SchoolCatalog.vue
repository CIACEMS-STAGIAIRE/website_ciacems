<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { money } from '../content'
import { catalogEngagements, catalogFamilies, catalogGains, catalogGroups, catalogModules, catalogPacks, cataloguePdf, plaquettePdf, type CatalogFamily } from '../schoolCatalog'
import { downloadCatalogue, listPublicFormations, type PublicFormation } from '../services/formations'

const catalogueFile = cataloguePdf.split('/').pop() ?? ''
const plaquetteFile = plaquettePdf.split('/').pop() ?? ''
const documents = ref<{ catalogue: PublicFormation | null; plaquette: PublicFormation | null }>({ catalogue: null, plaquette: null })
const loadingDocs = ref(true)
const docsError = ref('')
const downloading = ref<'catalogue' | 'plaquette' | null>(null)
const downloadError = ref('')
let catalogueRequest: AbortController | null = null

function matchDocument(items: PublicFormation[], fileName: string) {
  const target = fileName.toLowerCase()
  return items.find(item => item.catalogue?.nom.toLowerCase() === target) ?? null
}

onMounted(async () => {
  catalogueRequest = new AbortController()
  try {
    const items = await listPublicFormations(catalogueRequest.signal)
    documents.value = {
      catalogue: matchDocument(items, catalogueFile),
      plaquette: matchDocument(items, plaquetteFile),
    }
  } catch (err) {
    if (catalogueRequest.signal.aborted) return
    docsError.value = err instanceof Error ? err.message : 'Le catalogue est momentanément inaccessible.'
  } finally {
    if (!catalogueRequest.signal.aborted) loadingDocs.value = false
  }
})

onBeforeUnmount(() => catalogueRequest?.abort())

async function download(kind: 'catalogue' | 'plaquette') {
  const formation = documents.value[kind]
  if (!formation || downloading.value) return
  downloading.value = kind
  downloadError.value = ''
  try {
    await downloadCatalogue(formation)
  } catch (err) {
    downloadError.value = err instanceof Error ? err.message : 'Le téléchargement a échoué. Veuillez réessayer.'
  } finally {
    downloading.value = null
  }
}

const family = ref<CatalogFamily | 'tous'>('tous')
const query = ref('')
const visible = computed(() => {
  const q = query.value.trim().toLowerCase()
  return catalogModules.filter(module => {
    if (family.value !== 'tous' && module.family !== family.value) return false
    if (!q) return true
    return `${module.code} ${module.title} ${module.audience} ${module.objective} ${module.why}`.toLowerCase().includes(q)
  })
})
const grouped = computed(() => catalogGroups.map(group => ({ ...group, modules: visible.value.filter(module => module.family === group.id) })).filter(group => group.modules.length))
const subject = (title: string) => ({ path: '/contact', query: { sujet: title } })
</script>

<template>
  <div id="catalogue-ecoles" class="school-catalog">
    <div class="catalog-heading">
      <div>
        <p class="eyebrow">Parcours entreprise · Établissements privés · 2026-2027</p>
        <h2>L’intelligence artificielle<br><em>au service de l’école.</em></h2>
        <p>Vingt formations pour les enseignants et les personnels administratifs des établissements privés du secondaire général, technique et professionnel. Intra-établissement, sur le smartphone de chacun, adossées aux référentiels de la DPFC.</p>
      </div>
      <div class="catalog-downloads">
        <button v-if="documents.catalogue || loadingDocs || docsError" type="button" class="button gold" :disabled="!documents.catalogue || downloading !== null" :aria-busy="downloading === 'catalogue'" @click="download('catalogue')">{{ downloading === 'catalogue' ? 'Téléchargement…' : 'Télécharger le catalogue' }} <span>↓</span></button>
        <p v-else class="catalogue-unavailable">Catalogue bientôt disponible</p>
        <button v-if="documents.plaquette || loadingDocs || docsError" type="button" class="button outline" :disabled="!documents.plaquette || downloading !== null" :aria-busy="downloading === 'plaquette'" @click="download('plaquette')">{{ downloading === 'plaquette' ? 'Téléchargement…' : 'Télécharger la plaquette' }} <span>↓</span></button>
        <p v-else class="catalogue-unavailable">Plaquette bientôt disponible</p>
        <p v-if="downloadError || docsError" class="catalogue-error" role="alert">{{ downloadError || docsError }}</p>
        <p class="mono">PDF officiel · 20 modules · groupes de 20</p>
      </div>
    </div>

    <div class="catalog-stats" aria-label="Repères du catalogue">
      <p><strong>20</strong><span>formations</span></p>
      <p><strong>17 + 3</strong><span>modules et parcours certifiants</span></p>
      <p><strong>6 à 40 h</strong><span>selon la formation</span></p>
      <p><strong>1 750 F</strong><span>par heure et par participant, dès</span></p>
    </div>
    <p class="catalog-fdfp">Opérateur habilité par le FDFP · N/Réf. FDFP/SG-HAB/N°002-2026/NKP/AD/AEB · du 29 avril 2026 au 31 décembre 2027. Prix nets, sans TVA. Au-delà de 20 participants, un groupe supplémentaire est constitué.</p>

    <div class="catalog-engagements">
      <article v-for="(item, i) in catalogEngagements" :key="item[0]">
        <span class="mono">0{{ i + 1 }}</span>
        <h3>{{ item[0] }}</h3>
        <p>{{ item[1] }}</p>
      </article>
    </div>

    <div class="catalog-toolbar">
      <div class="filter-row" role="toolbar" aria-label="Filtrer le catalogue">
        <button v-for="item in catalogFamilies" :key="item.id" type="button" :class="{ selected: family === item.id }" :aria-pressed="family === item.id" @click="family = item.id">{{ item.label }}</button>
        <p class="mono">{{ visible.length }} formation{{ visible.length > 1 ? 's' : '' }}</p>
      </div>
      <label class="catalog-search">Rechercher
        <input v-model="query" type="search" placeholder="Code, métier, discipline…" autocomplete="off">
      </label>
    </div>

    <p v-if="!grouped.length" class="catalog-empty">Aucune formation ne correspond à cette recherche. Essayez un code, par exemple ENS-01, ou un métier : censeur, économat, mathématiques.</p>

    <section v-for="group in grouped" :key="group.id" class="catalog-group">
      <header>
        <p class="eyebrow">{{ group.kicker }}</p>
        <h3>{{ group.title }}</h3>
        <p>{{ group.intro }}</p>
      </header>
      <details v-for="module in group.modules" :key="module.code" class="catalog-module">
        <summary>
          <span class="catalog-code">{{ module.code }}</span>
          <span class="catalog-title"><strong>{{ module.title }}</strong><small>{{ module.audience }}</small></span>
          <span class="catalog-hours">{{ module.hours }} h</span>
          <span class="catalog-price">{{ money(module.perPerson) }} F<small>par participant</small></span>
          <span class="catalog-toggle" aria-hidden="true">+</span>
        </summary>
        <div class="catalog-body">
          <div>
            <p class="catalog-why">{{ module.why }}</p>
            <p><strong>Objectif.</strong> {{ module.objective }}</p>
            <p class="mono catalog-label">Programme</p>
            <ol>
              <li v-for="step in module.sequences" :key="step">{{ step }}</li>
            </ol>
          </div>
          <aside>
            <p class="mono catalog-label">À l’issue, le participant sait</p>
            <ul>
              <li v-for="skill in module.skills" :key="skill">{{ skill }}</li>
            </ul>
            <p class="mono catalog-label">Il repart avec</p>
            <ul>
              <li v-for="item in module.delivers" :key="item">{{ item }}</li>
            </ul>
            <p class="catalog-meta"><span>{{ money(module.groupPrice) }} FCFA</span> le groupe · {{ money(module.rate) }} FCFA / h</p>
            <p class="catalog-meta">{{ module.organization }}</p>
            <p class="catalog-meta">Prérequis : {{ module.prerequisite }}</p>
            <RouterLink class="text-link" :to="subject(`Formation ${module.code} — ${module.title}`)">Demander {{ module.code }} ↗</RouterLink>
          </aside>
        </div>
      </details>
    </section>

    <section class="catalog-packs">
      <header class="heading-row">
        <div>
          <p class="eyebrow">Packs et remises</p>
          <h2>Composer un parcours<br><em>pour tout l’établissement.</em></h2>
        </div>
      </header>
      <p class="catalog-note">Remise de 5 % pour 2 modules, 10 % pour 3 ou 4, 15 % à partir de 5. Le pack 360° est à 20 %. Un réseau d’établissements du même promoteur ajoute 5 %. Les autres remises ne se cumulent pas.</p>
      <div class="catalog-pack-grid">
        <article v-for="pack in catalogPacks" :key="pack.name" :class="{ highlight: pack.discount === '20 %' }">
          <p class="eyebrow">{{ pack.hours }} · remise {{ pack.discount }}</p>
          <h3>{{ pack.name }}</h3>
          <p>{{ pack.pitch }}</p>
          <p class="catalog-pack-content">{{ pack.content }}</p>
          <p class="price"><small>au lieu de {{ money(pack.instead) }} FCFA</small><strong>{{ money(pack.price) }} F</strong><span>pour un groupe de 20</span></p>
          <RouterLink class="button outline" :to="subject(pack.name)">Demander ce pack ↗</RouterLink>
        </article>
      </div>
    </section>

    <section class="catalog-gains">
      <div>
        <p class="eyebrow">Temps rendu aux équipes</p>
        <h2>Ce que la pratique change<br><em>dès la semaine suivante.</em></h2>
        <p>Estimations indicatives, pour un usage maîtrisé des outils du catalogue. Les productions de l’IA sont toujours relues par l’enseignant ou l’agent.</p>
        <p>Pour 20 enseignants et 3 heures gagnées par semaine sur 32 semaines, l’établissement libère près de 1 920 heures par an. Le Pack Enseignant augmenté représente alors environ 899 FCFA par heure libérée la première année.</p>
      </div>
      <div class="catalog-table-wrap">
        <table>
          <caption class="mono">Tâches courantes, avant et après formation</caption>
          <thead><tr><th scope="col">Tâche</th><th scope="col">Sans IA</th><th scope="col">Avec IA</th><th scope="col">Gain</th></tr></thead>
          <tbody>
            <tr v-for="row in catalogGains" :key="row[0]"><th scope="row">{{ row[0] }}</th><td>{{ row[1] }}</td><td>{{ row[2] }}</td><td>{{ row[3] }}</td></tr>
          </tbody>
        </table>
      </div>
    </section>

    <section class="catalog-after">
      <article>
        <p class="eyebrow">Inclus après chaque module</p>
        <h3>Le suivi fait partie de la formation.</h3>
        <ul>
          <li>Assistance WhatsApp pendant 3 mois</li>
          <li>Banque de prompts par discipline et par fonction, alignée sur 2026-2027</li>
          <li>Séance de suivi à distance à J+30</li>
          <li>Attestation individuelle et rapport remis à la direction</li>
        </ul>
      </article>
      <article>
        <p class="eyebrow">Financement</p>
        <h3>Éligible au plan de formation FDFP.</h3>
        <p>Les établissements à jour de leurs cotisations peuvent inscrire ces actions intra-entreprise à leur plan. Le dispositif Projet TPE peut concerner les modules de gestion. Les établissements non cotisants financent directement, avec les packs et les remises.</p>
        <p>Déplacements hors du District d’Abidjan : sur devis. Diagnostic des besoins : gratuit, une heure, sur site ou à distance.</p>
      </article>
    </section>

    <div class="catalog-end">
      <button v-if="documents.catalogue || loadingDocs || docsError" type="button" class="button outline" :disabled="!documents.catalogue || downloading !== null" :aria-busy="downloading === 'catalogue'" @click="download('catalogue')">{{ downloading === 'catalogue' ? 'Téléchargement…' : 'Catalogue complet en PDF' }} <span>↓</span></button>
      <p v-else class="catalogue-unavailable">Catalogue bientôt disponible</p>
      <button v-if="documents.plaquette || loadingDocs || docsError" type="button" class="button outline" :disabled="!documents.plaquette || downloading !== null" :aria-busy="downloading === 'plaquette'" @click="download('plaquette')">{{ downloading === 'plaquette' ? 'Téléchargement…' : 'Plaquette 4 pages' }} <span>↓</span></button>
      <p v-else class="catalogue-unavailable">Plaquette bientôt disponible</p>
      <RouterLink class="button gold" :to="subject('Catalogue formations IA — établissements scolaires')">Demander un diagnostic ↗</RouterLink>
      <p v-if="downloadError" class="catalogue-error" role="alert">{{ downloadError }}</p>
    </div>
  </div>
</template>
