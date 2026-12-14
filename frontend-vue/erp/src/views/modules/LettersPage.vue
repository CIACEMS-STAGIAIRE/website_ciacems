<script setup lang="ts">
// Nouveau document : choix du modèle et registre des documents produits (courrier départ).
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import { fmtDate, signatureStatus } from '../../labels'
import { openPrint } from '../../printer'
import { desktopInvoke } from '../../scanner'
import { letterStatus, templates, type Letter, type Template } from '../../letters'
import '../app/workspace.css'
import './modules.css'

const route = useRoute()
const router = useRouter()
const q = (k: string) => (typeof route.query[k] === 'string' ? (route.query[k] as string) : '')
const setQuery = (patch: Record<string, string | undefined>) => router.replace({ query: { ...route.query, ...patch } })

const letters = ref<Letter[]>([])
const loading = ref(true)
const error = ref('')
const search = ref(q('q'))
const thisYear = new Date().getFullYear()
const years = Array.from({ length: 4 }, (_, i) => String(thisYear - i))

async function load() {
  error.value = ''
  const params = new URLSearchParams()
  for (const k of ['modele', 'annee', 'q']) if (q(k)) params.set({ modele: 'template', annee: 'year', q: 'q' }[k]!, q(k))
  try {
    letters.value = (await api<{ letters: Letter[] }>(`/letters?${params}`)).letters
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    loading.value = false
  }
}
onMounted(load)
watch(() => [route.query.modele, route.query.annee, route.query.q], load)
let timer: number | undefined
watch(search, (v) => {
  clearTimeout(timer)
  timer = window.setTimeout(() => setQuery({ q: v.trim() || undefined }), 300)
})

const drafts = computed(() => letters.value.filter((l) => l.status === 'brouillon').length)
const entries = Object.entries(templates) as [Template, (typeof templates)[Template]][]
const canPrint = desktopInvoke() !== null
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Nouveau document</h1>
        <p>Lettres, attestations et ordres de mission sur papier à en-tête CIACEMS. Le brouillon reste modifiable ; validé, il reçoit son numéro et peut partir au parapheur.</p>
      </div>
    </header>

    <div class="models rise d2">
      <RouterLink v-for="[key, t] in entries" :key="key" :to="`/modeles/nouveau?modele=${key}`" class="model">
        <span class="m-icon"><Icon :name="t.icon" :size="22" /></span>
        <b>{{ t.label }}</b>
        <small>{{ t.text }}</small>
      </RouterLink>
    </div>

    <section class="card rise d3">
      <div class="card-head">
        <h2>Registre <small v-if="drafts" class="muted">· {{ drafts }} brouillon{{ drafts > 1 ? 's' : '' }}</small></h2>
        <div class="filters">
          <input v-model="search" type="search" placeholder="Nom, objet, numéro…" aria-label="Rechercher" />
          <select class="inline-select" :value="q('modele')" aria-label="Modèle" @change="setQuery({ modele: ($event.target as HTMLSelectElement).value || undefined })">
            <option value="">Tous les modèles</option>
            <option v-for="[key, t] in entries" :key="key" :value="key">{{ t.label }}</option>
          </select>
          <select class="inline-select" :value="q('annee')" aria-label="Année" @change="setQuery({ annee: ($event.target as HTMLSelectElement).value || undefined })">
            <option value="">Toutes les années</option>
            <option v-for="y in years" :key="y" :value="y">{{ y }}</option>
          </select>
        </div>
      </div>
      <p v-if="error" class="notice error" role="alert">{{ error }}</p>
      <p v-else-if="!loading && !letters.length" class="empty">{{ q('q') || q('modele') || q('annee') ? 'Aucun document ne correspond.' : 'Aucun document pour l’instant : choisissez un modèle ci-dessus.' }}</p>
      <div v-else class="table-wrap">
        <table class="data">
          <thead>
            <tr><th>Numéro</th><th>Document</th><th>Date</th><th>État</th><th>Parapheur</th><th><span class="sr">Actions</span></th></tr>
          </thead>
          <tbody>
            <tr v-for="l in letters" :key="l.id" class="clickable" @click="router.push(`/modeles/${l.id}`)">
              <td class="ref-no">{{ l.number ?? '—' }}</td>
              <td><b>{{ l.title }}</b><small class="by">{{ templates[l.template].label }}<template v-if="l.created_by_name"> · {{ l.created_by_name }}</template></small></td>
              <td class="when">{{ fmtDate(l.issue_date ?? l.created_at, true) }}</td>
              <td><span class="status" :class="letterStatus[l.status]![1]">{{ letterStatus[l.status]![0] }}</span></td>
              <td>
                <span v-if="l.signature_status" class="status" :class="signatureStatus[l.signature_status]?.[1]">{{ signatureStatus[l.signature_status]?.[0] ?? l.signature_status }}</span>
                <span v-else class="muted">—</span>
              </td>
              <td class="actions" @click.stop>
                <button v-if="canPrint" class="icon-btn" type="button" :aria-label="`Imprimer ${l.title}`" title="Imprimer" @click="openPrint({ title: l.title, url: `/api/letters/${l.id}/pdf` })"><Icon name="printer" :size="18" /></button>
                <a class="icon-btn" :href="`/api/letters/${l.id}/pdf`" target="_blank" rel="noopener" :aria-label="`PDF de ${l.title}`" :title="canPrint ? 'Ouvrir le PDF' : 'Ouvrir le PDF (imprimer)'"><Icon :name="canPrint ? 'eye' : 'printer'" :size="18" /></a>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  </section>
</template>

<style scoped>
.models { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 14px; margin-bottom: 22px; }
.model { background: var(--surface); border-radius: 22px; padding: 18px; display: grid; gap: 6px; align-content: start; text-decoration: none; color: inherit; border: 1px solid transparent; transition: border-color .15s, transform .15s var(--ease); }
.model:hover { border-color: var(--night); transform: translateY(-2px); }
.m-icon { width: 42px; height: 42px; border-radius: 14px; background: var(--tile); display: grid; place-items: center; color: var(--night); margin-bottom: 6px; }
.model b { font-size: 16px; }
.model small { color: var(--muted); font-size: 13px; line-height: 1.5; }
.card-head { flex-wrap: wrap; gap: 12px; }
.card-head h2 small { font-size: 14px; font-weight: 500; }
.muted { color: var(--muted); }
.filters { display: flex; gap: 8px; flex-wrap: wrap; }
.filters input { width: 220px; max-width: 100%; font: inherit; font-size: 14px; color: var(--ink); background: var(--tile); border: 1px solid transparent; border-radius: 12px; padding: 8px 12px; }
.filters input:focus { outline: none; background: var(--surface); border-color: var(--night); }
.table-wrap { overflow-x: auto; }
.ref-no { font-family: var(--mono); font-size: 13px; white-space: nowrap; }
.when { white-space: nowrap; }
.by { display: block; color: var(--muted); font-size: 13px; }
.clickable { cursor: pointer; }
.clickable:hover td { background: var(--frame); }
.actions { text-align: right; }
.empty { margin: 0; }
@media (max-width: 1000px) { .models { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
@media (max-width: 520px) { .models { grid-template-columns: 1fr; } }
</style>
