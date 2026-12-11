<script setup lang="ts">
// Calendrier des absences (admin, direction) : une ligne par personne, une colonne par jour du mois.
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError, roleLabels, type Role } from '../../api'
import Icon from '../../components/Icon.vue'
import LeaveDetail from '../../components/LeaveDetail.vue'
import { addDays, fmtDays, initials, leaveKind, leavePeriod, longDay, todayIso } from '../../labels'
import type { Holiday } from '../../types'
import '../app/workspace.css'
import './modules.css'

interface Item {
  id: string
  kind: string
  status: string
  start_date: string
  start_pm: boolean
  end_date: string
  end_am: boolean
  days: number
}
interface Person {
  user_id: string
  user_name: string
  role: string
  items: Item[]
}

const route = useRoute()
const router = useRouter()
const month = computed(() => (typeof route.query.mois === 'string' && /^\d{4}-\d{2}$/.test(route.query.mois) ? route.query.mois : todayIso().slice(0, 7)))
const setQuery = (q: Record<string, string | undefined>) => router.replace({ query: { ...route.query, ...q } })

const error = ref('')
const notice = ref('')
const data = ref<{ month: string; people: Person[]; holidays: Holiday[] } | null>(null)

async function load() {
  error.value = ''
  try {
    data.value = await api(`/leaves/calendar?month=${month.value}`)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  }
}
onMounted(load)
watch(month, load)

function shift(delta: number) {
  const [y, m] = month.value.split('-').map(Number) as [number, number]
  const d = new Date(Date.UTC(y, m - 1 + delta, 1))
  setQuery({ mois: d.toISOString().slice(0, 7) })
}
const title = computed(() => new Date(`${month.value}-01T12:00:00Z`).toLocaleDateString('fr-FR', { timeZone: 'UTC', month: 'long', year: 'numeric' }))
const isCurrent = computed(() => month.value === todayIso().slice(0, 7))

const days = computed(() => {
  const first = `${month.value}-01`
  const out: { iso: string; n: number; wd: string; weekend: boolean; holiday?: string; today: boolean }[] = []
  for (let d = first; d.startsWith(month.value); d = addDays(d, 1)) {
    const date = new Date(`${d}T12:00:00Z`)
    const wd = date.getUTCDay()
    out.push({
      iso: d,
      n: date.getUTCDate(),
      wd: date.toLocaleDateString('fr-FR', { timeZone: 'UTC', weekday: 'narrow' }),
      weekend: wd === 0 || wd === 6,
      holiday: data.value?.holidays.find((h) => h.day === d)?.label,
      today: d === todayIso(),
    })
  }
  return out
})

/** The item covering `iso`, and which half of the day it takes. */
function cell(p: Person, iso: string): { item: Item; half: '' | 'pm' | 'am' } | null {
  const item = p.items.find((i) => i.start_date <= iso && iso <= i.end_date)
  if (!item) return null
  const half = iso === item.start_date && item.start_pm ? 'pm' : iso === item.end_date && item.end_am ? 'am' : ''
  return { item, half }
}

const openedId = computed(() => (typeof route.query.demande === 'string' ? route.query.demande : null))
async function onChanged(message: string) {
  notice.value = message
  setQuery({ demande: undefined })
  await load()
}

const absentToday = computed(() => (data.value?.people ?? []).filter((p) => p.items.some((i) => i.status === 'acceptee' && i.start_date <= todayIso() && todayIso() <= i.end_date)))
const allItems = computed(() =>
  (data.value?.people ?? []).flatMap((p) => p.items.map((i) => ({ ...i, user_name: p.user_name }))).sort((a, b) => a.start_date.localeCompare(b.start_date)),
)
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Calendrier des absences</h1>
        <p>Congés acceptés et demandes en attente, jours fériés compris. Cliquez sur une absence pour l’ouvrir.</p>
      </div>
    </header>

    <div class="monthbar rise d2">
      <button class="icon-btn" type="button" aria-label="Mois précédent" @click="shift(-1)"><Icon name="left" /></button>
      <b>{{ title }}</b>
      <button class="icon-btn" type="button" aria-label="Mois suivant" @click="shift(1)"><Icon name="right" /></button>
      <button v-if="!isCurrent" class="btn ghost small" type="button" @click="setQuery({ mois: undefined })">Ce mois-ci</button>
      <span v-if="isCurrent" class="today-note">{{ absentToday.length ? `${absentToday.length} absent(s) aujourd’hui` : 'Personne d’absent aujourd’hui' }}</span>
    </div>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <section v-if="data" class="card rise d3">
      <p v-if="!data.people.length" class="empty">Aucune absence ce mois-ci.</p>
      <div v-else class="grid-wrap">
        <table class="cal">
          <thead>
            <tr>
              <th class="who"><span class="sr">Personne</span></th>
              <th v-for="d in days" :key="d.iso" :class="{ we: d.weekend, ho: d.holiday, td: d.today }" :title="d.holiday">
                <small>{{ d.wd }}</small>{{ d.n }}
              </th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="p in data.people" :key="p.user_id">
              <th class="who"><div class="person"><span class="av">{{ initials(p.user_name) }}</span><div><strong>{{ p.user_name }}</strong><small>{{ roleLabels[p.role as Role] ?? p.role }}</small></div></div></th>
              <td v-for="d in days" :key="d.iso" :class="{ we: d.weekend, ho: d.holiday, td: d.today }">
                <template v-for="c in [cell(p, d.iso)]" :key="d.iso">
                  <button
                    v-if="c && !d.weekend && !d.holiday"
                    type="button"
                    class="blk"
                    :class="[c.item.kind, c.half, { pending: c.item.status === 'en_attente' }]"
                    :title="`${p.user_name} · ${leaveKind[c.item.kind]} ${leavePeriod(c.item)}${c.item.status === 'en_attente' ? ' (en attente)' : ''}`"
                    @click="setQuery({ demande: c.item.id })"
                  ><span class="sr">{{ leaveKind[c.item.kind] }}</span></button>
                </template>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <ul class="legend">
        <li><i class="conge_paye" /> Congé payé</li>
        <li><i class="permission" /> Permission</li>
        <li><i class="maladie" /> Maladie</li>
        <li><i class="sans_solde" /> Sans solde</li>
        <li><i class="conge_paye pending" /> En attente</li>
        <li><i class="ho" /> Jour férié</li>
      </ul>
    </section>

    <section v-if="data && allItems.length" class="card rise d4 list">
      <div class="card-head"><div><h2>Absences du mois</h2><p>{{ allItems.length }} absence(s)</p></div></div>
      <button v-for="i in allItems" :key="i.id" type="button" class="row" @click="setQuery({ demande: i.id })">
        <i class="dot" :class="[i.kind, { pending: i.status === 'en_attente' }]" />
        <span><strong>{{ i.user_name }}</strong> · {{ leaveKind[i.kind] }}<small>{{ leavePeriod(i) }} · {{ fmtDays(i.days) }}{{ i.status === 'en_attente' ? ' · en attente' : '' }}</small></span>
      </button>
    </section>

    <section v-if="data?.holidays.length" class="card rise d4 list">
      <div class="card-head"><div><h2>Jours fériés</h2></div></div>
      <p v-for="h in data.holidays" :key="h.day" class="hol"><b>{{ longDay(h.day) }}</b> · {{ h.label }}</p>
    </section>

    <LeaveDetail :id="openedId" @close="setQuery({ demande: undefined })" @changed="onChanged" />
  </section>
</template>

<style scoped>
.monthbar { display: flex; align-items: center; gap: 12px; margin-bottom: 20px; background: var(--tile); border-radius: 22px; padding: 10px 14px; flex-wrap: wrap; }
.monthbar b { font-size: 17px; font-weight: 650; min-width: 150px; text-align: center; text-transform: capitalize; }
.monthbar .icon-btn { background: var(--surface); }
.today-note { color: var(--muted); font-size: 14px; margin-left: auto; }
.card { margin-bottom: 20px; }
.grid-wrap { overflow-x: auto; }
.cal { border-collapse: separate; border-spacing: 0; font-size: 12px; width: 100%; }
.cal th, .cal td { padding: 0; text-align: center; min-width: 24px; height: 46px; border-bottom: 1px solid var(--line); }
.cal thead th { height: 44px; font-weight: 600; color: var(--ink); font-size: 13px; }
.cal thead small { display: block; color: var(--muted); font-weight: 500; font-size: 11px; text-transform: uppercase; }
.cal .who { text-align: left; min-width: 190px; padding-right: 12px; position: sticky; left: 0; background: var(--surface); z-index: 1; font-weight: 400; }
.cal .who strong { font-size: 14px; }
.cal .who small { color: var(--muted); font-size: 12px; display: block; }
.cal .we { background: var(--frame); }
.cal .ho { background: repeating-linear-gradient(135deg, var(--frame) 0 5px, #f3e5c4 5px 7px); }
.cal thead .td { color: var(--blue); }
.cal td.td { box-shadow: inset 1px 0 var(--blue), inset -1px 0 var(--blue); }
.blk { display: block; width: 100%; height: 26px; border: 0; padding: 0; cursor: pointer; }
.blk.pm { margin-left: 50%; width: 50%; }
.blk.am { width: 50%; }
.conge_paye { background: #2f80c3; }
.permission { background: #e3a92b; }
.maladie { background: #d9534f; }
.sans_solde { background: #7d8b99; }
.pending { opacity: .45; background-image: repeating-linear-gradient(135deg, transparent 0 4px, rgba(255, 255, 255, .55) 4px 7px); }
.legend { list-style: none; display: flex; flex-wrap: wrap; gap: 8px 18px; padding: 16px 0 0; margin: 0; font-size: 13px; color: var(--muted); }
.legend li { display: flex; align-items: center; gap: 8px; }
.legend i { width: 18px; height: 12px; border-radius: 3px; display: inline-block; }
.legend i.ho { background: repeating-linear-gradient(135deg, var(--frame) 0 4px, #e7cf91 4px 6px); }
.list { display: grid; gap: 4px; }
.row { display: flex; gap: 12px; align-items: flex-start; border: 0; background: none; padding: 10px 6px; text-align: left; font: inherit; font-size: 14px; color: var(--ink); cursor: pointer; border-radius: 12px; }
.row:hover { background: var(--frame); }
.row small { display: block; color: var(--muted); margin-top: 2px; }
.dot { width: 10px; height: 10px; border-radius: 50%; margin-top: 6px; flex: none; }
.hol { font-size: 14px; padding: 4px 6px; }
.hol b { font-weight: 600; }
</style>
