<script setup lang="ts">
// Dépenses : les ordres de dépense, du brouillon à la signature du DG.
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import { etatLabel, fcfa, type Etat, type Order } from '../../depenses'
import { fmtDate } from '../../labels'
import { currentUser } from '../../session'
import '../app/workspace.css'
import './modules.css'

const route = useRoute()
const router = useRouter()
const tabs: [string, string][] = [
  ['', 'Tous'],
  ['brouillon', 'Brouillons'],
  ['au_parapheur', 'Au parapheur'],
  ['refuse', 'Refusés'],
  ['a_payer', 'À payer'],
  ['annule', 'Annulés'],
]
const etat = computed(() => (typeof route.query.etat === 'string' ? route.query.etat : ''))
const year = computed(() => (typeof route.query.annee === 'string' ? route.query.annee : ''))
const search = ref(typeof route.query.q === 'string' ? route.query.q : '')
const setQuery = (q: Record<string, string | undefined>) => router.replace({ query: { ...route.query, ...q } })

const canWrite = computed(() => currentUser.value?.role === 'assistante')
const rows = ref<Order[]>([])
const loaded = ref(false)
const error = ref('')

async function load() {
  error.value = ''
  try {
    const q = new URLSearchParams()
    if (etat.value) q.set('etat', etat.value)
    if (year.value) q.set('year', year.value)
    if (search.value.trim()) q.set('q', search.value.trim())
    rows.value = (await api<{ orders: Order[] }>(`/depenses?${q}`)).orders
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    loaded.value = true
  }
}
onMounted(load)
watch(() => [etat.value, year.value], load)
let timer: ReturnType<typeof setTimeout> | undefined
watch(search, () => {
  clearTimeout(timer)
  timer = setTimeout(() => {
    setQuery({ q: search.value.trim() || undefined })
    void load()
  }, 300)
})

const years = computed(() => {
  const now = new Date().getFullYear()
  return Array.from({ length: now - 2026 + 2 }, (_, i) => String(now + 1 - i))
})
const tone: Record<Etat, string> = { brouillon: 'off', au_parapheur: 'next', refuse: 'danger', a_payer: 'warn', paye: 'ok', annule: 'off' }
const total = computed(() => rows.value.filter((o) => o.etat !== 'annule' && o.etat !== 'brouillon').reduce((s, o) => s + o.total, 0))
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Dépenses</h1>
        <p>Ordres de dépense : préparés ici, signés par le DG au parapheur.</p>
      </div>
      <RouterLink v-if="canWrite" to="/depenses/nouveau" class="btn"><Icon name="plus" :size="18" /> Nouvel ordre de dépense</RouterLink>
    </header>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>

    <section class="card table-wrap rise d2">
      <div class="card-head wrap">
        <div class="pills" role="group" aria-label="État">
          <button v-for="[k, l] in tabs" :key="k" type="button" :aria-pressed="etat === k" @click="setQuery({ etat: k || undefined })">{{ l }}</button>
        </div>
        <div class="filters">
          <label class="field search"><span class="sr">Rechercher</span><input v-model="search" type="search" placeholder="Numéro, objet, bénéficiaire…" /></label>
          <select class="inline-select off" :value="year" aria-label="Année" @change="setQuery({ annee: ($event.target as HTMLSelectElement).value || undefined })">
            <option value="">Toutes les années</option>
            <option v-for="y in years" :key="y" :value="y">{{ y }}</option>
          </select>
        </div>
      </div>

      <p v-if="loaded && !rows.length" class="empty">
        {{ etat || search || year ? 'Aucun ordre de dépense ne correspond.' : 'Aucun ordre de dépense pour l’instant.' }}
      </p>
      <table v-else-if="rows.length" class="data">
        <thead>
          <tr>
            <th>Numéro</th>
            <th>Objet</th>
            <th>Structures</th>
            <th>Date</th>
            <th class="num">Montant</th>
            <th>État</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="o in rows" :key="o.id" class="clickable" @click="router.push(`/depenses/${o.id}`)">
            <td>
              <RouterLink :to="`/depenses/${o.id}`" class="num-link" @click.stop>{{ o.number ?? 'Brouillon' }}</RouterLink>
              <small v-if="o.urgent" class="tag">Urgent</small>
            </td>
            <td><strong>{{ o.subject }}</strong><small>{{ o.beneficiary }}</small></td>
            <td><small>{{ o.structures.join(', ') }}</small></td>
            <td class="date">{{ fmtDate(o.numbered_on ?? o.created_at.slice(0, 10), true) }}</td>
            <td class="num">{{ fcfa(o.total) }}</td>
            <td><span class="status" :class="tone[o.etat]">{{ etatLabel[o.etat] }}</span></td>
          </tr>
        </tbody>
        <tfoot v-if="total">
          <tr>
            <td colspan="4">Total des ordres numérotés affichés (hors annulés)</td>
            <td class="num"><strong>{{ fcfa(total) }}</strong></td>
            <td />
          </tr>
        </tfoot>
      </table>
    </section>
  </section>
</template>

<style scoped>
.page-head .btn { text-decoration: none; }
.card-head.wrap { flex-wrap: wrap; align-items: center; }
.filters { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
.filters .search input { min-height: 40px; padding: 0 14px; font-size: 14px; width: 240px; }
.num-link { font-weight: 600; color: var(--ink); text-decoration: none; font-variant-numeric: tabular-nums; white-space: nowrap; }
.num-link:hover { text-decoration: underline; }
.tag { display: block; color: #b42318 !important; font-size: 12px; margin-top: 3px; font-weight: 600; }
.date { white-space: nowrap; }
tfoot td { padding: 14px 12px; border-top: 2px solid var(--line); color: var(--muted); font-size: 13px; }
</style>
