<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import PageIntro from '../components/PageIntro.vue'
import CallToAction from '../components/CallToAction.vue'
import { useReveal } from '../composables/useReveal'
import { downloadCatalogue, getFormations } from '../services/formations'
import type { PublicFormation } from '../services/formations'

useReveal()
const pedagogy = [
  ['La substance d’abord', 'Comprendre avant d’utiliser. Turing, Shannon, Dijkstra : pourquoi les choses sont comme elles sont.'],
  ['L’IA comme amplificateur', 'Savoir ce que l’IA fait et pourquoi. L’utiliser là où elle est pertinente, sans lui déléguer le raisonnement.'],
  ['Des problèmes africains réels', 'Des cas issus des réalités ivoiriennes et sous-régionales pour apprendre à formaliser les vrais besoins.'],
  ['Une sortie tangible', 'Un projet documenté, un portfolio et des compétences que l’on peut démontrer.'],
]
const formations = ref<PublicFormation[]>([])
const page = ref(1)
const totalPages = ref(1)
const pageSize = ref(12)
const loading = ref(true)
const error = ref('')
const downloading = ref<number | null>(null)
const downloadError = ref<{ id: number; message: string } | null>(null)
const heading = ref<HTMLElement | null>(null)
let controller: AbortController | undefined
let disposed = false
const priceFormat = new Intl.NumberFormat('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 })

async function load(number = page.value, scroll = false) {
  controller?.abort()
  const request = new AbortController()
  controller = request
  loading.value = true
  error.value = ''
  downloadError.value = null
  formations.value = []
  try {
    const result = await getFormations(number, request.signal)
    if (request.signal.aborted) return
    formations.value = result.items
    page.value = result.page
    pageSize.value = result.page_size
    totalPages.value = result.total_pages
  } catch (err) {
    if (!request.signal.aborted) {
      error.value = err instanceof Error && !(err instanceof TypeError)
        ? err.message : 'Le catalogue de formations est momentanément inaccessible. Veuillez réessayer.'
    }
  } finally {
    if (!request.signal.aborted) {
      loading.value = false
      if (scroll) {
        await nextTick()
        heading.value?.focus({ preventScroll: true })
        heading.value?.scrollIntoView({ block: 'start', behavior: 'auto' })
      }
    }
  }
}
async function download(formation: PublicFormation) {
  if (downloading.value !== null) return
  downloading.value = formation.id
  downloadError.value = null
  try { await downloadCatalogue(formation) }
  catch (err) {
    if (!disposed) downloadError.value = {
      id: formation.id,
      message: err instanceof Error && !(err instanceof TypeError)
        ? err.message : 'Le téléchargement a échoué. Veuillez réessayer.',
    }
  } finally { downloading.value = null }
}
onMounted(() => void load(1))
onBeforeUnmount(() => { disposed = true; controller?.abort() })
</script>

<template>
  <PageIntro number="04" eyebrow="Formation & accompagnement" title="Apprendre à construire."
    accent="D’abord, apprendre à penser."
    description="Former des ingénieurs capables de formaliser un problème avant de chercher une solution. Des fondements à un projet démontrable." />
  <section class="wrap section public-formations" aria-labelledby="formations-heading" :aria-busy="loading">
    <div class="heading-row">
      <div class="section-heading">
        <p class="eyebrow">Nos formations</p>
        <h2 id="formations-heading" ref="heading" tabindex="-1">Du savoir.<br><em>À la pratique.</em></h2>
      </div>
    </div>
    <div v-if="loading" class="training-state" role="status">Chargement des formations…</div>
    <div v-else-if="error" class="training-state training-error">
      <p role="alert">{{ error }}</p>
      <button type="button" class="button outline" @click="load()">Réessayer <span aria-hidden="true">↻</span></button>
    </div>
    <div v-else-if="!formations.length" class="training-state">
      <p>Nos prochaines formations seront bientôt présentées ici.</p>
      <RouterLink to="/contact" class="text-link">Parlons de vos besoins de formation <span aria-hidden="true">↗</span></RouterLink>
    </div>
    <template v-else>
      <div class="public-training-list">
        <article v-for="(formation, index) in formations" :key="formation.id" class="training-track public-training-card">
          <div class="training-number" aria-hidden="true">{{ String((page - 1) * pageSize + index + 1).padStart(2, '0') }}</div>
          <div class="public-training-copy">
            <h3>{{ formation.titre }}</h3>
            <p v-if="formation.description" class="public-training-description">{{ formation.description }}</p>
          </div>
          <div class="track-cta">
            <p class="public-training-price">{{ priceFormat.format(Number(formation.prix)) }} <span>FCFA</span></p>
            <button v-if="formation.catalogue" type="button" class="button outline"
              :disabled="downloading !== null" :aria-busy="downloading === formation.id"
              :aria-label="`Télécharger le catalogue de ${formation.titre}`" @click="download(formation)">
              {{ downloading === formation.id ? 'Téléchargement…' : 'Télécharger le catalogue' }}
              <span aria-hidden="true">↓</span>
            </button>
            <p v-else class="catalogue-unavailable">Catalogue bientôt disponible</p>
            <p v-if="downloadError?.id === formation.id" class="catalogue-error" role="alert">{{ downloadError.message }}</p>
          </div>
        </article>
      </div>
      <nav v-if="totalPages > 1" class="training-pagination" aria-label="Pages des formations">
        <button type="button" class="button outline" :disabled="page <= 1" @click="load(page - 1, true)">← Précédent</button>
        <span class="mono" aria-live="polite">Page {{ page }} / {{ totalPages }}</span>
        <button type="button" class="button outline" :disabled="page >= totalPages" @click="load(page + 1, true)">Suivant →</button>
      </nav>
    </template>
    <noscript><p>Activez JavaScript pour consulter les formations à jour, ou contactez CIACEMS pour obtenir le catalogue.</p></noscript>
  </section>
  <section class="section method-band">
    <div class="wrap">
      <p class="eyebrow">Notre différence pédagogique</p>
      <h2>Des outils, oui.<br><em>Du discernement, surtout.</em></h2>
      <div class="capability-grid">
        <article v-for="(entry, index) in pedagogy" :key="entry[0]" class="reveal">
          <span class="mono">0{{ index + 1 }} /</span><h3>{{ entry[0] }}</h3><p>{{ entry[1] }}</p>
        </article>
      </div>
    </div>
  </section>
  <CallToAction />
</template>

<style scoped>
.public-training-card { grid-template-columns: 80px minmax(0, 1fr) minmax(220px, 280px); gap: 36px; }
.public-training-copy { min-width: 0; }
.public-training-copy h3 { font-size: clamp(28px, 3vw, 39px); overflow-wrap: anywhere; margin-bottom: 22px; }
.public-training-description { white-space: pre-wrap; overflow-wrap: anywhere; }
.public-training-price { font-family: 'Oswald', sans-serif; font-size: 28px; color: var(--gold); margin-bottom: 24px; }
.public-training-price > span { font-family: 'Onest', sans-serif; font-size: 11px; letter-spacing: 1px; }
.training-state { padding: 36px; border: 1px solid var(--line); border-radius: 3px; color: var(--muted); display: grid; gap: 22px; justify-items: start; }
.training-error { border-color: #e8a82066; }
.catalogue-unavailable { font-size: 12px; }
.catalogue-error { margin-top: 16px; color: #efc467; font-size: 12px; }
.training-pagination { display: flex; align-items: center; justify-content: space-between; gap: 18px; padding-top: 36px; }
.public-formations button:disabled { cursor: default; opacity: .5; transform: none; }
@media (max-width: 900px) {
  .public-training-card { grid-template-columns: 55px minmax(0, 1fr); gap: 24px; }
  .public-training-card .track-cta { grid-column: 2; }
}
@media (max-width: 540px) {
  .public-training-card { grid-template-columns: 1fr; gap: 18px; }
  .public-training-card .training-number { font-size: 32px; }
  .public-training-card .track-cta { grid-column: 1; }
  .public-training-card .button { width: 100%; }
  .training-pagination { flex-wrap: wrap; }
  .training-pagination .mono { width: 100%; text-align: center; order: -1; }
  .training-pagination .button { flex: 1; padding-inline: 12px; }
  .training-state { padding: 24px; }
}
</style>
