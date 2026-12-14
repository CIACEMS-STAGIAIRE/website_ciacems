<script setup lang="ts">
// Ventes : devis, factures et avoirs, avec ce qui est facturé, encaissé et en retard.
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import { fmtDate } from '../../labels'
import { fcfa, kindLabel, saleState, type SaleKind, type SaleSummary } from '../../sales'
import { currentUser } from '../../session'
import '../app/workspace.css'
import './modules.css'

interface Summary {
  billed_month: number
  billed_year: number
  collected_month: number
  collected_year: number
  outstanding: number
  overdue_count: number
  overdue_amount: number
  quotes_open: number
  to_certify: number
}

const route = useRoute()
const router = useRouter()
const tabs: { key: string; kind: SaleKind; label: string }[] = [
  { key: 'factures', kind: 'facture', label: 'Factures' },
  { key: 'devis', kind: 'devis', label: 'Devis' },
  { key: 'avoirs', kind: 'avoir', label: 'Avoirs' },
]
const tab = computed(() => tabs.find((t) => t.key === route.query.vue) ?? tabs[0]!)
const filter = computed(() => (typeof route.query.etat === 'string' ? route.query.etat : ''))
const year = computed(() => (typeof route.query.annee === 'string' ? route.query.annee : ''))
const search = ref(typeof route.query.q === 'string' ? route.query.q : '')
const setQuery = (q: Record<string, string | undefined>) => router.replace({ query: { ...route.query, ...q } })

const isManager = computed(() => ['admin', 'direction'].includes(currentUser.value!.role))
const rows = ref<SaleSummary[]>([])
const summary = ref<Summary | null>(null)
const loaded = ref(false)
const error = ref('')

async function load() {
  error.value = ''
  try {
    const q = new URLSearchParams({ kind: tab.value.kind })
    if (year.value) q.set('year', year.value)
    if (search.value.trim()) q.set('q', search.value.trim())
    rows.value = (await api<{ documents: SaleSummary[] }>(`/sales?${q}`)).documents
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    loaded.value = true
  }
}
onMounted(async () => {
  await load()
  summary.value = await api<Summary>('/sales/summary').catch(() => null)
})
watch(() => [tab.value.key, year.value], load)
let timer: ReturnType<typeof setTimeout> | undefined
watch(search, () => {
  clearTimeout(timer)
  timer = setTimeout(() => {
    setQuery({ q: search.value.trim() || undefined })
    void load()
  }, 300)
})

// Filtres d'état lus sur la liste (les états « en retard », « expiré » dépendent de la date du jour).
const filters = computed<[string, string][]>(() => {
  if (tab.value.kind === 'devis') return [['brouillon', 'Brouillons'], ['attente', 'En attente'], ['accepte', 'Acceptés'], ['refuse', 'Refusés'], ['expire', 'Expirés']]
  if (tab.value.kind === 'facture')
    return [['brouillon', 'Brouillons'], ['encaisser', 'À encaisser'], ['retard', 'En retard'], ['payee', 'Payées'], ['fne', 'À certifier (FNE)']]
  return [['brouillon', 'Brouillons'], ['fne', 'À certifier (FNE)']]
})
function keep(d: SaleSummary): boolean {
  switch (filter.value) {
    case '':
      return true
    case 'brouillon':
      return d.status === 'brouillon'
    case 'attente':
      return d.status === 'emis' && !d.expired
    case 'expire':
      return d.expired
    case 'accepte':
    case 'refuse':
      return d.status === filter.value
    case 'encaisser':
      return (d.remaining ?? 0) > 0
    case 'retard':
      return d.overdue
    case 'payee':
      return d.payment_status === 'payee'
    case 'fne':
      return d.fne_status === 'a_certifier'
    default:
      return true
  }
}
const shown = computed(() => rows.value.filter(keep))
const years = computed(() => {
  const now = new Date().getFullYear()
  return Array.from({ length: now - 2024 + 2 }, (_, i) => String(now + 1 - i))
})
const total = computed(() => shown.value.filter((d) => d.status !== 'brouillon').reduce((s, d) => s + d.total_ttc, 0))

const kpis = computed(() => {
  const s = summary.value
  const v = (n?: number) => (s ? fcfa(n) : '…')
  return [
    { label: 'Facturé ce mois-ci', value: v(s?.billed_month), sub: s ? `${fcfa(s.billed_year)} depuis janvier` : '', to: { query: { vue: 'factures' } } },
    { label: 'Encaissé ce mois-ci', value: v(s?.collected_month), sub: s ? `${fcfa(s.collected_year)} depuis janvier` : '', to: { query: { vue: 'factures', etat: 'payee' } } },
    { label: 'Reste à encaisser', value: v(s?.outstanding), sub: s ? `${s.quotes_open} devis en attente` : '', to: { query: { vue: 'factures', etat: 'encaisser' } } },
    {
      label: 'En retard',
      value: v(s?.overdue_amount),
      sub: s ? (s.overdue_count ? `${s.overdue_count} facture(s) échue(s)` : 'Aucune facture échue') : '',
      to: { query: { vue: 'factures', etat: 'retard' } },
      warn: !!s?.overdue_count,
    },
  ]
})
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Ventes</h1>
        <p>Devis, factures et avoirs : préparez-les, imprimez-les, suivez les paiements.</p>
      </div>
      <div class="head-actions">
        <RouterLink v-if="isManager" to="/ventes/parametres" class="btn ghost small"><Icon name="key" :size="16" /> Paramètres</RouterLink>
        <RouterLink to="/ventes/nouveau?type=devis" class="btn ghost"><Icon name="plus" :size="18" /> Nouveau devis</RouterLink>
        <RouterLink to="/ventes/nouveau?type=facture" class="btn"><Icon name="plus" :size="18" /> Nouvelle facture</RouterLink>
      </div>
    </header>

    <div class="sales-kpis rise d2">
      <RouterLink v-for="k in kpis" :key="k.label" :to="k.to" class="s-kpi" :class="{ warn: k.warn }">
        <span>{{ k.label }}</span>
        <strong>{{ k.value }}</strong>
        <small>{{ k.sub }}</small>
      </RouterLink>
    </div>
    <p v-if="summary?.to_certify" class="notice info rise d2">
      {{ summary.to_certify }} facture(s) ou avoir(s) émis sans référence FNE.
      <RouterLink :to="{ query: { vue: 'factures', etat: 'fne' } }">Les voir</RouterLink>
    </p>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>

    <section class="card table-wrap rise d3">
      <div class="card-head wrap">
        <div class="pills" role="group" aria-label="Pièces affichées">
          <button v-for="t in tabs" :key="t.key" type="button" :aria-pressed="tab.key === t.key" @click="setQuery({ vue: t.key, etat: undefined })">{{ t.label }}</button>
        </div>
        <div class="filters">
          <label class="field search"><span class="sr">Rechercher</span><input v-model="search" type="search" placeholder="Numéro, client, objet…" /></label>
          <select class="inline-select off" :value="filter" aria-label="Filtrer par état" @change="setQuery({ etat: ($event.target as HTMLSelectElement).value || undefined })">
            <option value="">Tous les états</option>
            <option v-for="[k, l] in filters" :key="k" :value="k">{{ l }}</option>
          </select>
          <select class="inline-select off" :value="year" aria-label="Année" @change="setQuery({ annee: ($event.target as HTMLSelectElement).value || undefined })">
            <option value="">Toutes les années</option>
            <option v-for="y in years" :key="y" :value="y">{{ y }}</option>
          </select>
        </div>
      </div>

      <p v-if="loaded && !shown.length" class="empty">
        {{ rows.length ? 'Aucune pièce ne correspond à ce filtre.' : `Aucun ${tab.kind === 'facture' ? 'facture' : kindLabel[tab.kind].toLowerCase()} pour l’instant.` }}
      </p>
      <table v-else-if="shown.length" class="data">
        <thead>
          <tr>
            <th>Numéro</th>
            <th>Client</th>
            <th>Date</th>
            <th>{{ tab.kind === 'devis' ? 'Validité' : tab.kind === 'facture' ? 'Échéance' : 'Facture' }}</th>
            <th class="num">Montant TTC</th>
            <th v-if="tab.kind === 'facture'" class="num">Reste</th>
            <th>État</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="d in shown" :key="d.id" class="clickable" @click="router.push(`/ventes/${d.id}`)">
            <td>
              <RouterLink :to="`/ventes/${d.id}`" class="num-link" @click.stop>{{ d.number ?? 'Brouillon' }}</RouterLink>
              <small v-if="d.fne_status === 'a_certifier'" class="tag">FNE à faire</small>
            </td>
            <td><strong>{{ d.client_name }}</strong><small>{{ d.subject ?? '' }}</small></td>
            <td class="date">{{ fmtDate(d.issue_date, true) }}</td>
            <td v-if="tab.kind === 'avoir'">{{ d.source_number ?? '—' }}</td>
            <td v-else class="date" :class="{ late: d.overdue }">{{ fmtDate(d.due_date, true) }}</td>
            <td class="num">{{ fcfa(d.total_ttc) }}</td>
            <td v-if="tab.kind === 'facture'" class="num">{{ d.remaining === null ? '—' : fcfa(d.remaining) }}</td>
            <td><span class="status" :class="saleState(d)[1]">{{ saleState(d)[0] }}</span></td>
          </tr>
        </tbody>
        <tfoot v-if="total">
          <tr>
            <td colspan="4">Total des pièces émises affichées</td>
            <td class="num"><strong>{{ fcfa(total) }}</strong></td>
            <td v-if="tab.kind === 'facture'" class="num">{{ fcfa(shown.reduce((s, d) => s + Math.max(d.remaining ?? 0, 0), 0)) }}</td>
            <td />
          </tr>
        </tfoot>
      </table>
    </section>
  </section>
</template>

<style scoped>
.head-actions { display: flex; gap: 10px; flex-wrap: wrap; align-items: center; }
.head-actions .btn { text-decoration: none; }
.sales-kpis { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 14px; margin-bottom: 20px; }
.date { white-space: nowrap; }
.s-kpi { background: var(--surface); border-radius: 22px; padding: 20px 22px; display: grid; gap: 6px; text-decoration: none; color: var(--ink); transition: transform .25s var(--ease), box-shadow .25s var(--ease); }
.s-kpi:hover { transform: translateY(-2px); box-shadow: 0 14px 30px rgba(2, 31, 53, .07); }
.s-kpi span { color: var(--muted); font-size: 14px; }
.s-kpi strong { font-size: 24px; font-weight: 700; letter-spacing: -.03em; font-variant-numeric: tabular-nums; }
.s-kpi small { color: var(--muted); font-size: 13px; }
.s-kpi.warn strong { color: var(--red); }
.card-head.wrap { flex-wrap: wrap; align-items: center; }
.filters { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
.filters .search input { min-height: 40px; padding: 0 14px; font-size: 14px; width: 240px; }
.num-link { font-weight: 600; color: var(--ink); text-decoration: none; font-variant-numeric: tabular-nums; white-space: nowrap; }
.num-link:hover { text-decoration: underline; }
.tag { display: block; color: #8a5a00 !important; font-size: 12px; margin-top: 3px; }
tfoot td { padding: 14px 12px; border-top: 2px solid var(--line); color: var(--muted); font-size: 13px; }
.notice a { color: inherit; font-weight: 600; }
@media (max-width: 600px) {
  .sales-kpis { grid-template-columns: 1fr 1fr; gap: 10px; }
  .s-kpi { padding: 14px 16px; border-radius: 18px; }
  .s-kpi strong { font-size: 18px; }
}
</style>
