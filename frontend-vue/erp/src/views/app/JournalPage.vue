<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { api, ApiError } from '../../api'
import { deviceLabel, eventLabel, groupLabels } from '../../journal'
import './workspace.css'

interface JournalEvent {
  id: number
  created_at: string
  user_id: string | null
  person: string | null
  kind: string
  group: string
  detail: string | null
  ip: string
}

const people = ref<{ id: string; full_name: string }[]>([])
const events = ref<JournalEvent[]>([])
const hasMore = ref(false)
const page = ref(1)
const loading = ref(true)
const error = ref('')
const filters = ref({ user_id: '', group: '', from: '', to: '', q: '' })

async function load(p = 1) {
  loading.value = true
  error.value = ''
  const params = new URLSearchParams()
  for (const [k, v] of Object.entries(filters.value)) if (v.trim()) params.set(k, v.trim())
  if (p > 1) params.set('page', String(p))
  try {
    const r = await api<{ events: JournalEvent[]; has_more: boolean }>(`/admin/journal?${params}`)
    events.value = r.events
    hasMore.value = r.has_more
    page.value = p
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    loading.value = false
  }
}

function reset() {
  filters.value = { user_id: '', group: '', from: '', to: '', q: '' }
  void load()
}

/** « 1.2.3.4 — Mozilla/5.0 … » devient « 1.2.3.4 — Safari sur iPhone ». */
function detailOf(e: JournalEvent): string {
  if (e.detail === null) return e.group === 'coffre' ? 'Détail masqué' : '—'
  if (e.kind !== 'session_revoked') return e.detail
  const [ip, ...ua] = e.detail.split(' — ')
  return ua.length ? `${ip} — ${deviceLabel(ua.join(' — '))}` : e.detail
}

const when = (d: string) =>
  new Date(d).toLocaleString('fr-FR', { day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit', second: '2-digit' })

onMounted(async () => {
  try {
    people.value = (await api<{ people: { id: string; full_name: string }[] }>('/admin/journal/people')).people
  } catch {
    // Le filtre par personne reste vide ; le journal se charge quand même.
  }
  await load()
})
</script>

<template>
  <section>
    <header class="ws-head rise d1">
      <h1>Journal</h1>
      <p>Qui a fait quoi, quand et d’où. Les lignes sont conservées 400 jours et ne peuvent être ni modifiées ni effacées.</p>
    </header>

    <form class="filters rise d2" @submit.prevent="load()">
      <label class="field">
        <span>Personne</span>
        <select v-model="filters.user_id">
          <option value="">Tout le monde</option>
          <option v-for="p in people" :key="p.id" :value="p.id">{{ p.full_name }}</option>
        </select>
      </label>
      <label class="field">
        <span>Type</span>
        <select v-model="filters.group">
          <option value="">Tous</option>
          <option v-for="(label, g) in groupLabels" :key="g" :value="g">{{ label }}</option>
        </select>
      </label>
      <label class="field"><span>Du</span><input v-model="filters.from" type="date" /></label>
      <label class="field"><span>Au</span><input v-model="filters.to" type="date" /></label>
      <label class="field"><span>Recherche</span><input v-model="filters.q" type="search" placeholder="Nom, titre, numéro…" /></label>
      <div class="filter-actions">
        <button class="btn" type="submit" :disabled="loading">Filtrer</button>
        <button class="btn ghost" type="button" :disabled="loading" @click="reset">Effacer</button>
      </div>
    </form>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>

    <div class="card table-wrap rise d3">
      <p v-if="loading" class="empty">Chargement…</p>
      <p v-else-if="!events.length" class="empty">Aucune action pour ces critères.</p>
      <table v-else>
        <thead>
          <tr><th>Date</th><th>Personne</th><th>Action</th><th>Détail</th><th>IP</th></tr>
        </thead>
        <tbody>
          <tr v-for="e in events" :key="e.id">
            <td class="nowrap">{{ when(e.created_at) }}</td>
            <td>{{ e.person ?? '—' }}</td>
            <td><strong>{{ eventLabel(e.kind) }}</strong><small>{{ groupLabels[e.group] ?? e.group }}</small></td>
            <td class="detail">{{ detailOf(e) }}</td>
            <td class="nowrap mono">{{ e.ip }}</td>
          </tr>
        </tbody>
      </table>
      <div v-if="page > 1 || hasMore" class="pager">
        <button class="btn ghost small" type="button" :disabled="loading || page === 1" @click="load(page - 1)">Plus récents</button>
        <span class="muted">Page {{ page }}</span>
        <button class="btn ghost small" type="button" :disabled="loading || !hasMore" @click="load(page + 1)">Plus anciens</button>
      </div>
    </div>
  </section>
</template>

<style scoped>
.filters {
  background: var(--tile); border-radius: 26px; padding: 22px; margin-bottom: 20px;
  display: grid; grid-template-columns: minmax(170px, 1.2fr) minmax(150px, 1fr) .9fr .9fr 1.2fr auto; gap: 16px; align-items: end;
}
.filters .field input, .filters .field select { background: var(--surface); }
.filter-actions { display: flex; gap: 8px; }
.notice { margin-bottom: 20px; }
.table-wrap { overflow-x: auto; }
table { width: 100%; border-collapse: collapse; font-size: 14px; min-width: 860px; }
th { text-align: left; font-weight: 500; font-size: 13px; color: var(--muted); padding: 10px 12px; }
td { padding: 12px; border-top: 1px solid var(--line); vertical-align: top; }
tbody tr:hover { background: var(--frame); }
td strong { display: block; font-weight: 600; }
td small { color: var(--muted); font-size: 12px; }
.detail { max-width: 420px; overflow-wrap: anywhere; line-height: 1.5; }
.nowrap { white-space: nowrap; }
.mono { font-variant-numeric: tabular-nums; color: var(--muted); }
.empty { padding: 24px; color: var(--muted); }
.pager { display: flex; justify-content: center; align-items: center; gap: 16px; padding-top: 18px; }
@media (max-width: 1280px) { .filters { grid-template-columns: 1fr 1fr 1fr; } }
@media (max-width: 600px) { .filters { grid-template-columns: 1fr; } }
</style>
