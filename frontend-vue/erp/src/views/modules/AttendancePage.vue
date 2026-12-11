<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { api, ApiError, roleLabels, type Role } from '../../api'
import Icon from '../../components/Icon.vue'
import { fmtDate, fmtDuration, fmtTime, initials, todayIso } from '../../labels'
import { currentPosition, positionHelp } from '../../geo'
import { currentUser } from '../../session'
import '../app/workspace.css'
import './modules.css'

interface Record {
  day: string
  check_in: string
  check_out: string | null
  late: boolean
  minutes: number | null
}
interface DayRow {
  user_id: string
  full_name: string
  role: Role
  job_title: string | null
  check_in: string | null
  check_out: string | null
  late: boolean | null
  minutes: number | null
  method_in: 'reseau' | 'position' | 'libre' | null
  distance_in: number | null
  accuracy_in: number | null
  leave_kind: string | null
}

const canSeeTeam = computed(() => ['admin', 'direction', 'assistante'].includes(currentUser.value!.role))
const mine = ref<{
  today: Record | null
  history: Record[]
  workday_start: string
  office_only: boolean
  geo_required: boolean
  office_network: boolean
} | null>(null)
const error = ref('')
const notice = ref('')
const busy = ref(false)
const locating = ref(false)
const help = ref('')
const clock = ref('')
let timer: number | undefined

function tick() {
  clock.value = new Date().toLocaleTimeString('fr-FR', { timeZone: 'Africa/Abidjan', hour: '2-digit', minute: '2-digit' })
}
function fail(e: unknown) {
  error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
}
async function loadMine() {
  try {
    mine.value = await api('/attendance/me')
  } catch (e) {
    fail(e)
  }
}

async function punch(kind: 'check-in' | 'check-out') {
  busy.value = true
  error.value = ''
  notice.value = ''
  help.value = ''
  try {
    // Hors du réseau du cabinet, la position de l'appareil est demandée puis vérifiée par le serveur.
    let body: object = {}
    if (mine.value?.geo_required && !mine.value.office_network) {
      locating.value = true
      const pos = await currentPosition()
      locating.value = false
      if ('error' in pos) {
        help.value = positionHelp[pos.error]
        return
      }
      body = pos.ok
    }
    notice.value = (await api<{ message: string }>(`/attendance/${kind}`, { method: 'POST', body })).message
    await Promise.all([loadMine(), canSeeTeam.value ? loadDay() : null])
  } catch (e) {
    fail(e)
  } finally {
    busy.value = false
    locating.value = false
  }
}

const state = computed(() => {
  const t = mine.value?.today
  if (!t) return 'avant'
  return t.check_out ? 'fini' : 'present'
})
const totalMonth = computed(() => (mine.value?.history ?? []).reduce((n, r) => n + (r.minutes ?? 0), 0))
const lateCount = computed(() => (mine.value?.history ?? []).filter((r) => r.late).length)

// Vue de l'équipe (direction, assistante).
const day = ref(todayIso())
const rows = ref<DayRow[]>([])
async function loadDay() {
  try {
    rows.value = (await api<{ rows: DayRow[] }>(`/attendance?day=${day.value}`)).rows
  } catch (e) {
    fail(e)
  }
}
watch(day, loadDay)
const presentCount = computed(() => rows.value.filter((r) => r.check_in).length)
const onLeave = computed(() => rows.value.filter((r) => !r.check_in && r.leave_kind).length)
const leaveWord: { [k: string]: string } = { conge_paye: 'En congé', permission: 'Permission', maladie: 'Maladie', sans_solde: 'Absence sans solde' }
function where(r: DayRow) {
  if (r.method_in === 'reseau') return 'Réseau du bureau'
  if (r.method_in === 'position' && r.distance_in != null) return `À ${Math.round(r.distance_in)} m (± ${Math.round(r.accuracy_in ?? 0)} m)`
  return ''
}

// Administrateur : l'adresse IP publique vue par le serveur, pour remplir OFFICE_IPS depuis le cabinet.
const isAdmin = computed(() => currentUser.value!.role === 'admin')
const myIp = ref('')
async function loadIp() {
  try {
    myIp.value = (await api<{ ip: string }>('/attendance/my-ip')).ip
  } catch {
    myIp.value = ''
  }
}
const lateRows = computed(() => rows.value.filter((r) => r.late).length)

onMounted(() => {
  tick()
  timer = window.setInterval(tick, 15000)
  loadMine()
  if (canSeeTeam.value) loadDay()
  if (isAdmin.value) loadIp()
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Pointages</h1>
        <p>
          Arrivée attendue à <strong>{{ mine?.workday_start ?? '…' }}</strong>.
          <template v-if="mine?.geo_required">Le pointage se fait au cabinet : sur son réseau, ou avec la localisation de votre téléphone.</template>
          <template v-else-if="mine?.office_only">Le pointage se fait depuis le réseau du bureau.</template>
        </p>
      </div>
    </header>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>
    <p v-if="help" class="notice error" role="alert">{{ help }}</p>

    <div class="ws-layout">
      <div class="ws-main">
        <section v-if="canSeeTeam" class="card table-wrap rise d2">
          <div class="card-head">
            <div><h2>L’équipe le {{ fmtDate(day, true) }}</h2><p>{{ presentCount }} présent(s) sur {{ rows.length }} · {{ lateRows }} retard(s)<template v-if="onLeave"> · {{ onLeave }} en congé</template></p></div>
            <label class="field day-pick"><span class="sr">Jour</span><input v-model="day" type="date" :max="todayIso()" /></label>
          </div>
          <table class="data">
            <thead><tr><th>Personne</th><th>Arrivée</th><th>Départ</th><th class="num">Durée</th><th>État</th></tr></thead>
            <tbody>
              <tr v-for="r in rows" :key="r.user_id">
                <td><div class="person"><span class="av">{{ initials(r.full_name) }}</span><div><strong>{{ r.full_name }}</strong><small>{{ r.job_title ?? roleLabels[r.role] }}</small></div></div></td>
                <td :class="{ late: r.late }">{{ fmtTime(r.check_in) }}<small v-if="where(r)" class="where">{{ where(r) }}</small></td>
                <td>{{ fmtTime(r.check_out) }}</td>
                <td class="num">{{ fmtDuration(r.minutes) }}</td>
                <td>
                  <span v-if="!r.check_in && r.leave_kind" class="status next">{{ leaveWord[r.leave_kind] ?? 'En congé' }}</span>
                  <span v-else-if="!r.check_in" class="status off">Absent</span>
                  <span v-else-if="r.late" class="status danger">En retard</span>
                  <span v-else class="status ok">À l’heure</span>
                </td>
              </tr>
            </tbody>
          </table>
        </section>

        <section class="card table-wrap rise d3">
          <div class="card-head"><div><h2>Mon historique</h2><p>30 derniers jours · {{ fmtDuration(totalMonth) }} au total · {{ lateCount }} retard(s)</p></div></div>
          <p v-if="mine && !mine.history.length" class="empty">Aucun pointage sur les 30 derniers jours.</p>
          <table v-else class="data">
            <thead><tr><th>Jour</th><th>Arrivée</th><th>Départ</th><th class="num">Durée</th></tr></thead>
            <tbody>
              <tr v-for="r in mine?.history ?? []" :key="r.day">
                <td>{{ new Date(`${r.day}T12:00:00Z`).toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long', timeZone: 'Africa/Abidjan' }) }}</td>
                <td :class="{ late: r.late }">{{ fmtTime(r.check_in) }}<small v-if="r.late" class="late-tag"> · retard</small></td>
                <td>{{ fmtTime(r.check_out) }}</td>
                <td class="num">{{ fmtDuration(r.minutes) }}</td>
              </tr>
            </tbody>
          </table>
        </section>
      </div>

      <aside class="ws-aside">
        <section class="dark punch rise d2">
          <div><h2>Mon pointage</h2><p>{{ new Date().toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long', timeZone: 'Africa/Abidjan' }) }}</p></div>
          <strong class="clock">{{ clock }}</strong>
          <template v-if="state === 'avant'">
            <p>Vous n’avez pas encore pointé aujourd’hui.</p>
            <button class="btn light" type="button" :disabled="busy || !mine" @click="punch('check-in')"><Icon name="check" :size="18" /> {{ locating ? 'Localisation en cours…' : 'Je suis arrivé(e)' }}</button>
          </template>
          <template v-else-if="state === 'present'">
            <p>Arrivée à <b>{{ fmtTime(mine!.today!.check_in) }}</b><template v-if="mine!.today!.late"> · en retard</template>.</p>
            <button class="btn light" type="button" :disabled="busy" @click="punch('check-out')"><Icon name="logout" :size="18" /> {{ locating ? 'Localisation en cours…' : 'Je pars' }}</button>
          </template>
          <p v-if="mine?.geo_required && state !== 'fini'" class="geo-hint">
            {{ mine.office_network ? 'Vous êtes sur le réseau du cabinet.' : 'Votre position sera demandée : elle doit être à moins de 50 m du cabinet.' }}
          </p>
          <template v-if="state === 'fini'">
            <p>Journée terminée : {{ fmtTime(mine!.today!.check_in) }} – {{ fmtTime(mine!.today!.check_out) }}, soit <b>{{ fmtDuration(mine!.today!.minutes) }}</b>.</p>
          </template>
        </section>
        <section v-if="isAdmin && myIp" class="card ip-card rise d3">
          <h2>Réseau du cabinet</h2>
          <p>Adresse IP vue par le serveur : <code>{{ myIp }}</code></p>
          <small>Depuis un poste du cabinet, reportez-la dans <code>OFFICE_IPS</code> (Dokploy) : les postes du bureau pointeront sans localisation.</small>
        </section>
      </aside>
    </div>
  </section>
</template>

<style scoped>
.day-pick input { min-height: 42px; padding: 0 14px; }
.punch .clock { font-size: 56px; font-weight: 700; letter-spacing: -.04em; line-height: 1; font-variant-numeric: tabular-nums; }
.punch p b { color: #fff; }
.punch .btn { gap: 8px; }
.late-tag { color: var(--red); }
.where { display: block; color: var(--muted); font-size: 12px; margin-top: 2px; }
.geo-hint { font-size: 13px; opacity: .8; }
.ip-card { padding: 22px; display: grid; gap: 8px; margin-top: 18px; }
.ip-card h2 { font-size: 17px; }
.ip-card code { font-weight: 650; }
.ip-card small { color: var(--muted); line-height: 1.5; }
.data { min-width: 520px; }
.data td, .data th { padding-left: 8px; padding-right: 8px; }
</style>
