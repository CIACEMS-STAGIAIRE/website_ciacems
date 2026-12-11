<script setup lang="ts">
// Soldes de congés (admin, direction) : soldes calculés, ajustements ; jours fériés pour l'administrateur.
import { computed, onMounted, ref, watch } from 'vue'
import { api, ApiError, roleLabels, type Role } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import { fmtDate, initials, longDay } from '../../labels'
import { currentUser } from '../../session'
import type { Holiday, LeaveBalance } from '../../types'
import '../app/workspace.css'
import './modules.css'

interface Row {
  user_id: string
  full_name: string
  email: string
  role: Role
  start_date: string | null
  can_adjust: boolean
  balance: LeaveBalance
}
interface Adjustment {
  id: string
  days: number
  reason: string
  created_by_name: string | null
  created_at: string
}

const isAdmin = computed(() => currentUser.value!.role === 'admin')
const error = ref('')
const notice = ref('')
const fail = (e: unknown) => (error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.')
const num = (n: number) => String(n).replace('.', ',')

const rows = ref<Row[]>([])
async function load() {
  try {
    rows.value = (await api<{ balances: Row[] }>('/leaves/balances')).balances
  } catch (e) {
    fail(e)
  }
}

// ——— Ajustement ———
const target = ref<Row | null>(null)
const history = ref<Adjustment[]>([])
const adj = ref({ days: '', reason: '' })
const adjError = ref('')
async function openAdjust(r: Row) {
  target.value = r
  adj.value = { days: '', reason: '' }
  adjError.value = ''
  history.value = []
  try {
    history.value = (await api<{ adjustments: Adjustment[] }>(`/leaves/adjustments?user_id=${r.user_id}`)).adjustments
  } catch (e) {
    adjError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  }
}
const adjDays = computed(() => Number(adj.value.days.replace(',', '.')))
async function saveAdjust() {
  adjError.value = ''
  try {
    await api('/leaves/adjustments', { body: { user_id: target.value!.user_id, days: adjDays.value, reason: adj.value.reason.trim() } })
    notice.value = `Solde de ${target.value!.full_name} ajusté de ${adjDays.value > 0 ? '+' : ''}${num(adjDays.value)} j.`
    target.value = null
    await load()
  } catch (e) {
    adjError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  }
}

// ——— Jours fériés (admin) ———
const year = ref(new Date().getFullYear())
const holidays = ref<Holiday[]>([])
const newHoliday = ref({ day: '', label: '' })
async function loadHolidays() {
  try {
    holidays.value = (await api<{ holidays: Holiday[] }>(`/holidays?year=${year.value}`)).holidays
  } catch (e) {
    fail(e)
  }
}
async function addHoliday() {
  error.value = ''
  try {
    await api('/holidays', { body: { day: newHoliday.value.day, label: newHoliday.value.label.trim() } })
    notice.value = 'Jour férié ajouté.'
    newHoliday.value = { day: '', label: '' }
    await Promise.all([loadHolidays(), load()])
  } catch (e) {
    fail(e)
  }
}
async function removeHoliday(h: Holiday) {
  if (!confirm(`Retirer « ${h.label} » (${fmtDate(h.day, true)}) ?`)) return
  try {
    await api(`/holidays/${h.day}`, { method: 'DELETE' })
    notice.value = 'Jour férié retiré.'
    await Promise.all([loadHolidays(), load()])
  } catch (e) {
    fail(e)
  }
}
watch(year, loadHolidays)

onMounted(() => {
  load()
  if (isAdmin.value) loadHolidays()
})
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Soldes de congés</h1>
        <p>2,2 jours ouvrés acquis par mois depuis l’embauche (ou la mise en service de l’ERP), moins les congés payés pris ou accordés. Un ajustement corrige un solde (report, rattrapage) ; il est tracé.</p>
      </div>
    </header>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <section class="card table-wrap rise d2">
      <div class="card-head"><div><h2>Équipe</h2><p>Les stagiaires n’acquièrent pas de congés payés et ne figurent pas ici.</p></div></div>
      <table class="data">
        <thead>
          <tr><th>Personne</th><th>Embauche</th><th class="num">Acquis</th><th class="num">Ajust.</th><th class="num">Pris</th><th class="num">En attente</th><th class="num">Solde</th><th><span class="sr">Actions</span></th></tr>
        </thead>
        <tbody>
          <tr v-for="r in rows" :key="r.user_id">
            <td><div class="person"><span class="av">{{ initials(r.full_name) }}</span><div><strong>{{ r.full_name }}</strong><small>{{ roleLabels[r.role] }}</small></div></div></td>
            <td>
              <span v-if="r.start_date">{{ fmtDate(r.start_date, true) }}</span>
              <span v-else class="status warn" title="Renseignez-la dans Personnel">À renseigner</span>
            </td>
            <td class="num">{{ num(r.balance.accrued) }}</td>
            <td class="num">{{ r.balance.adjustments ? (r.balance.adjustments > 0 ? '+' : '') + num(r.balance.adjustments) : '—' }}</td>
            <td class="num">{{ num(r.balance.taken) }}</td>
            <td class="num">{{ r.balance.pending ? num(r.balance.pending) : '—' }}</td>
            <td class="num"><b :class="{ neg: r.balance.balance < 0 }">{{ num(r.balance.balance) }} j</b></td>
            <td><div class="row-actions"><button v-if="r.can_adjust" class="btn ghost small" type="button" @click="openAdjust(r)">Ajuster</button></div></td>
          </tr>
        </tbody>
      </table>
    </section>

    <section v-if="isAdmin" class="card rise d3 hol">
      <div class="card-head">
        <div><h2>Jours fériés {{ year }}</h2><p>Ils ne sont pas décomptés des congés. Les fêtes religieuses à date variable sont à vérifier chaque année.</p></div>
        <div class="yearnav">
          <button class="icon-btn" type="button" aria-label="Année précédente" @click="year--"><Icon name="left" /></button>
          <button class="icon-btn" type="button" aria-label="Année suivante" @click="year++"><Icon name="right" /></button>
        </div>
      </div>
      <ul class="hlist">
        <li v-for="h in holidays" :key="h.day">
          <span><b>{{ longDay(h.day, 'short') }}</b> · {{ h.label }}</span>
          <button class="icon-btn danger" type="button" :aria-label="`Retirer ${h.label}`" @click="removeHoliday(h)"><Icon name="close" :size="18" /></button>
        </li>
        <li v-if="!holidays.length" class="muted">Aucun jour férié saisi pour {{ year }}.</li>
      </ul>
      <form class="addhol" @submit.prevent="addHoliday">
        <label class="field"><span>Date</span><input v-model="newHoliday.day" type="date" required /></label>
        <label class="field grow"><span>Libellé</span><input v-model="newHoliday.label" maxlength="80" placeholder="Tabaski, Maouloud, Lendemain de l’Aïd…" required /></label>
        <button class="btn" type="submit" :disabled="!newHoliday.day || !newHoliday.label.trim()"><Icon name="plus" :size="18" /> Ajouter</button>
      </form>
    </section>

    <Modal :open="!!target" :title="target ? `Ajuster le solde de ${target.full_name}` : ''" @close="target = null">
      <template v-if="target">
        <p class="muted">Solde actuel : <b>{{ num(target.balance.balance) }} j</b>. Saisissez un nombre positif pour ajouter des jours, négatif pour en retirer (par demi-journée).</p>
        <p v-if="adjError" class="notice error" role="alert">{{ adjError }}</p>
        <form class="adj" @submit.prevent="saveAdjust">
          <label class="field"><span>Jours</span><input v-model="adj.days" inputmode="decimal" placeholder="ex. 5 ou -1,5" required /></label>
          <label class="field"><span>Motif</span><input v-model="adj.reason" maxlength="300" placeholder="Report de congés 2026…" required /></label>
          <div class="form-actions">
            <button class="btn ghost" type="button" @click="target = null">Annuler</button>
            <button class="btn" type="submit" :disabled="!adjDays || !adj.reason.trim()">Enregistrer</button>
          </div>
        </form>
        <div v-if="history.length">
          <h3 class="sub">Ajustements précédents</h3>
          <ul class="hist">
            <li v-for="a in history" :key="a.id"><b>{{ a.days > 0 ? '+' : '' }}{{ num(a.days) }} j</b> · {{ a.reason }} <small class="muted">— {{ a.created_by_name ?? '—' }}, {{ fmtDate(a.created_at, true) }}</small></li>
          </ul>
        </div>
      </template>
    </Modal>
  </section>
</template>

<style scoped>
.neg { color: var(--red); }
.hol { margin-top: 20px; }
.yearnav { display: flex; gap: 6px; }
.yearnav .icon-btn { background: var(--tile); }
.hlist { list-style: none; margin: 0 0 18px; padding: 0; display: grid; gap: 2px; }
.hlist li { display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 6px 4px; border-bottom: 1px solid var(--line); font-size: 14px; }
.hlist b { font-weight: 600; }
.addhol { display: flex; gap: 12px; align-items: flex-end; flex-wrap: wrap; }
.addhol .grow { flex: 1; min-width: 220px; }
.adj { display: grid; gap: 14px; }
.sub { font-size: 14px; color: var(--muted); font-weight: 500; margin-bottom: 8px; }
.hist { margin: 0; padding-left: 18px; display: grid; gap: 6px; font-size: 14px; }
</style>
