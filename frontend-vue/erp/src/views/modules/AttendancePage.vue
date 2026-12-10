<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { api, ApiError, roleLabels, type Role } from '../../api'
import Icon from '../../components/Icon.vue'
import { fmtDate, fmtDuration, fmtTime, initials, todayIso } from '../../labels'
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
}

const canSeeTeam = computed(() => ['admin', 'direction', 'assistante'].includes(currentUser.value!.role))
const mine = ref<{ today: Record | null; history: Record[]; workday_start: string; office_only: boolean } | null>(null)
const error = ref('')
const notice = ref('')
const busy = ref(false)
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
  try {
    notice.value = (await api<{ message: string }>(`/attendance/${kind}`, { method: 'POST' })).message
    await Promise.all([loadMine(), canSeeTeam.value ? loadDay() : null])
  } catch (e) {
    fail(e)
  } finally {
    busy.value = false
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
const lateRows = computed(() => rows.value.filter((r) => r.late).length)

onMounted(() => {
  tick()
  timer = window.setInterval(tick, 15000)
  loadMine()
  if (canSeeTeam.value) loadDay()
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
          <template v-if="mine?.office_only">Le pointage se fait depuis le réseau du bureau.</template>
        </p>
      </div>
    </header>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <div class="ws-layout">
      <div class="ws-main">
        <section v-if="canSeeTeam" class="card table-wrap rise d2">
          <div class="card-head">
            <div><h2>L’équipe le {{ fmtDate(day, true) }}</h2><p>{{ presentCount }} présent(s) sur {{ rows.length }} · {{ lateRows }} retard(s)</p></div>
            <label class="field day-pick"><span class="sr">Jour</span><input v-model="day" type="date" :max="todayIso()" /></label>
          </div>
          <table class="data">
            <thead><tr><th>Personne</th><th>Arrivée</th><th>Départ</th><th class="num">Durée</th><th>État</th></tr></thead>
            <tbody>
              <tr v-for="r in rows" :key="r.user_id">
                <td><div class="person"><span class="av">{{ initials(r.full_name) }}</span><div><strong>{{ r.full_name }}</strong><small>{{ r.job_title ?? roleLabels[r.role] }}</small></div></div></td>
                <td :class="{ late: r.late }">{{ fmtTime(r.check_in) }}</td>
                <td>{{ fmtTime(r.check_out) }}</td>
                <td class="num">{{ fmtDuration(r.minutes) }}</td>
                <td>
                  <span v-if="!r.check_in" class="status off">Absent</span>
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
            <button class="btn light" type="button" :disabled="busy || !mine" @click="punch('check-in')"><Icon name="check" :size="18" /> Je suis arrivé(e)</button>
          </template>
          <template v-else-if="state === 'present'">
            <p>Arrivée à <b>{{ fmtTime(mine!.today!.check_in) }}</b><template v-if="mine!.today!.late"> · en retard</template>.</p>
            <button class="btn light" type="button" :disabled="busy" @click="punch('check-out')"><Icon name="logout" :size="18" /> Je pars</button>
          </template>
          <template v-else>
            <p>Journée terminée : {{ fmtTime(mine!.today!.check_in) }} – {{ fmtTime(mine!.today!.check_out) }}, soit <b>{{ fmtDuration(mine!.today!.minutes) }}</b>.</p>
          </template>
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
.data { min-width: 520px; }
.data td, .data th { padding-left: 8px; padding-right: 8px; }
</style>
