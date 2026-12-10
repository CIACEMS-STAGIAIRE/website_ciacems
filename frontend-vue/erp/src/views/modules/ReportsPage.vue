<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError, roleLabels, type Role } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import { addDays, fmtDate, fmtDuration, initials, reportStatus, weekLabel } from '../../labels'
import { currentUser } from '../../session'
import type { DoneTask, Report } from '../../types'
import '../app/workspace.css'
import './modules.css'

const route = useRoute()
const router = useRouter()
const isManager = computed(() => ['admin', 'direction'].includes(currentUser.value!.role))
// La direction arrive sur l'équipe ; chacun peut ouvrir son propre rapport.
const tab = computed<'mien' | 'equipe'>(() => (isManager.value && route.query.vue !== 'mien' ? 'equipe' : 'mien'))
const setTab = (t: 'mien' | 'equipe') => router.replace({ query: { ...route.query, vue: t } })
const week = computed(() => (typeof route.query.semaine === 'string' ? route.query.semaine : undefined))
const goWeek = (w: string) => router.replace({ query: { ...route.query, semaine: w } })

const error = ref('')
const notice = ref('')
function fail(e: unknown) {
  error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
}

// ——— Mon rapport ———
interface Mine {
  week_start: string
  current_week: string
  report: Report | null
  tasks_done: DoneTask[]
  hours: number
  days: number
  history: { week_start: string; status: string }[]
}
const mine = ref<Mine | null>(null)
const form = ref({ summary: '', next_steps: '', blockers: '' })
const saving = ref(false)
const editable = computed(() => !mine.value?.report || ['brouillon', 'a_revoir'].includes(mine.value.report.status))

async function loadMine() {
  try {
    mine.value = await api<Mine>(`/reports/mine${week.value ? `?week=${week.value}` : ''}`)
    const r = mine.value.report
    form.value = { summary: r?.summary ?? '', next_steps: r?.next_steps ?? '', blockers: r?.blockers ?? '' }
  } catch (e) {
    fail(e)
  }
}

/** Pre-fills the summary with the tasks finished this week. */
function prefill() {
  const lines = mine.value!.tasks_done.map((t) => `- ${t.title} (${t.project_name})`)
  form.value.summary = [form.value.summary.trim(), ...lines].filter(Boolean).join('\n')
}

async function save(submit: boolean) {
  if (submit && !confirm('Remettre le rapport ? Il ne pourra plus être modifié, sauf si la direction vous le renvoie.')) return
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    await api('/reports/mine', { method: 'PUT', body: { week_start: mine.value!.week_start, ...form.value, submit } })
    notice.value = submit ? 'Rapport remis à la direction. Merci !' : 'Brouillon enregistré.'
    await loadMine()
  } catch (e) {
    fail(e)
  } finally {
    saving.value = false
  }
}

// ——— Équipe (direction) ———
interface TeamRow {
  user_id: string
  full_name: string
  role: Role
  job_title: string | null
  report_id: string | null
  status: string | null
  submitted_at: string | null
}
const team = ref<{ week_start: string; current_week: string; rows: TeamRow[] } | null>(null)
async function loadTeam() {
  try {
    team.value = await api(`/reports${week.value ? `?week=${week.value}` : ''}`)
  } catch (e) {
    fail(e)
  }
}
const handedIn = computed(() => (team.value?.rows ?? []).filter((r) => r.status && r.status !== 'brouillon').length)
const toReview = computed(() => (team.value?.rows ?? []).filter((r) => r.status === 'soumis').length)

const opened = ref<{ report: Report; tasks_done: DoneTask[]; hours: number; days: number } | null>(null)
const comment = ref('')
async function open(id: string) {
  comment.value = ''
  try {
    opened.value = await api(`/reports/${id}`)
  } catch (e) {
    fail(e)
  }
}
async function review(decision: 'valide' | 'a_revoir') {
  const r = opened.value!.report
  try {
    await api(`/reports/${r.id}/review`, { body: { decision, comment: comment.value } })
    notice.value = decision === 'valide' ? `Rapport de ${r.full_name} validé.` : `Rapport renvoyé à ${r.full_name} avec votre commentaire.`
    opened.value = null
    await loadTeam()
  } catch (e) {
    fail(e)
  }
}

function load() {
  error.value = ''
  if (tab.value === 'equipe') loadTeam()
  else loadMine()
}
onMounted(load)
watch(() => [tab.value, week.value], load)

const shown = computed(() => (tab.value === 'equipe' ? team.value : mine.value))
const isCurrent = computed(() => shown.value && shown.value.week_start === shown.value.current_week)
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Rapports d’activité</h1>
        <p v-if="tab === 'equipe'">Les rapports de la semaine : lisez-les, validez-les ou renvoyez-les avec un commentaire.</p>
        <p v-else>Chaque semaine, ce que vous avez fait, ce qui vient et ce qui vous bloque. Votre rapport est lu par la direction.</p>
      </div>
      <div v-if="isManager" class="pills" role="group" aria-label="Rapports affichés">
        <button type="button" :aria-pressed="tab === 'equipe'" @click="setTab('equipe')">Équipe</button>
        <button type="button" :aria-pressed="tab === 'mien'" @click="setTab('mien')">Mon rapport</button>
      </div>
    </header>

    <div v-if="shown" class="weekbar rise d2">
      <button class="icon-btn" type="button" aria-label="Semaine précédente" @click="goWeek(addDays(shown.week_start, -7))"><Icon name="left" /></button>
      <div>
        <b>Semaine {{ weekLabel(shown.week_start) }}</b>
        <small>{{ isCurrent ? 'Semaine en cours' : 'Semaine passée' }}</small>
      </div>
      <button class="icon-btn" type="button" aria-label="Semaine suivante" :disabled="isCurrent!" @click="goWeek(addDays(shown.week_start, 7))"><Icon name="right" /></button>
      <button v-if="!isCurrent" class="btn ghost small" type="button" @click="goWeek(shown.current_week)">Revenir à cette semaine</button>
    </div>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <!-- Mon rapport -->
    <div v-if="tab === 'mien' && mine" class="ws-layout">
      <div class="ws-main">
        <section class="card rise d3">
          <div class="card-head">
            <div>
              <h2>Mon rapport</h2>
              <p v-if="mine.report?.submitted_at">Remis le {{ fmtDate(mine.report.submitted_at) }}</p>
              <p v-else>Pas encore remis</p>
            </div>
            <span class="status" :class="reportStatus[mine.report?.status ?? 'brouillon']?.[1]">{{ mine.report ? reportStatus[mine.report.status]?.[0] : 'À rédiger' }}</span>
          </div>

          <p v-if="mine.report?.status === 'a_revoir'" class="notice warn">
            <b>À revoir</b> — {{ mine.report.reviewer_name }} : « {{ mine.report.review_comment }} »
          </p>
          <p v-if="mine.report?.status === 'valide'" class="notice ok">
            Validé par {{ mine.report.reviewer_name }}<template v-if="mine.report.review_comment"> : « {{ mine.report.review_comment }} »</template>
          </p>

          <form v-if="editable" class="report-form" novalidate @submit.prevent="save(true)">
            <label class="field">
              <span>Ce que j’ai fait cette semaine</span>
              <textarea v-model="form.summary" maxlength="8000" rows="7" placeholder="Réalisations, livrables, réunions, clients rencontrés…" />
              <small v-if="mine.tasks_done.length">
                {{ mine.tasks_done.length }} tâche(s) terminée(s) cette semaine.
                <button type="button" class="linkish" @click="prefill">Les ajouter au texte</button>
              </small>
            </label>
            <label class="field">
              <span>Ce que je prévois la semaine prochaine</span>
              <textarea v-model="form.next_steps" maxlength="4000" rows="4" />
            </label>
            <label class="field">
              <span>Difficultés, besoins <small class="muted">(facultatif)</small></span>
              <textarea v-model="form.blockers" maxlength="4000" rows="3" placeholder="Un accès, du matériel, une décision attendue…" />
            </label>
            <div class="form-actions">
              <button class="btn ghost" type="button" :disabled="saving" @click="save(false)">Enregistrer le brouillon</button>
              <button class="btn" type="submit" :disabled="saving || !form.summary.trim()"><Icon name="check" :size="18" /> Remettre le rapport</button>
            </div>
          </form>
          <div v-else class="report-read">
            <h3>Ce que j’ai fait</h3><p>{{ mine.report!.summary }}</p>
            <template v-if="mine.report!.next_steps"><h3>La semaine prochaine</h3><p>{{ mine.report!.next_steps }}</p></template>
            <template v-if="mine.report!.blockers"><h3>Difficultés, besoins</h3><p>{{ mine.report!.blockers }}</p></template>
          </div>
        </section>
      </div>

      <aside class="ws-aside">
        <section class="dark rise d3">
          <div><h2>Ma semaine</h2><p>D’après les pointages et les tâches</p></div>
          <div class="facts">
            <div><strong>{{ fmtDuration(Math.round(mine.hours * 60)) }}</strong><span>pointées</span></div>
            <div><strong>{{ mine.days }}</strong><span>jour(s) au bureau</span></div>
          </div>
          <ul v-if="mine.tasks_done.length" class="done">
            <li v-for="t in mine.tasks_done" :key="t.title + t.completed_at"><Icon name="check" :size="16" /><span>{{ t.title }}<small>{{ t.project_name }}</small></span></li>
          </ul>
          <p v-else>Aucune tâche terminée cette semaine.</p>
        </section>
        <section v-if="mine.history.length" class="rise d4" style="display: grid; gap: 12px">
          <div class="aside-title"><h2>Mes derniers rapports</h2></div>
          <div class="history">
            <button v-for="h in mine.history" :key="h.week_start" type="button" class="hist" :class="{ cur: h.week_start === mine.week_start }" @click="goWeek(h.week_start)">
              <span>Semaine {{ weekLabel(h.week_start) }}</span>
              <span class="status" :class="reportStatus[h.status]?.[1]">{{ reportStatus[h.status]?.[0] }}</span>
            </button>
          </div>
        </section>
      </aside>
    </div>

    <!-- Équipe -->
    <section v-if="tab === 'equipe' && team" class="card table-wrap rise d3">
      <div class="card-head">
        <div><h2>{{ handedIn }} rapport(s) remis sur {{ team.rows.length }}</h2><p>{{ toReview }} en attente de votre lecture</p></div>
      </div>
      <table class="data">
        <thead><tr><th>Personne</th><th>État</th><th>Remis le</th><th><span class="sr">Actions</span></th></tr></thead>
        <tbody>
          <tr v-for="r in team.rows" :key="r.user_id" :class="{ clickable: r.report_id && r.status !== 'brouillon' }" @click="r.report_id && r.status !== 'brouillon' && open(r.report_id)">
            <td><div class="person"><span class="av">{{ initials(r.full_name) }}</span><div><strong>{{ r.full_name }}</strong><small>{{ r.job_title ?? roleLabels[r.role] }}</small></div></div></td>
            <td>
              <span v-if="!r.status" class="status danger">Non remis</span>
              <span v-else-if="r.status === 'brouillon'" class="status off">En cours de rédaction</span>
              <span v-else class="status" :class="reportStatus[r.status]?.[1]">{{ reportStatus[r.status]?.[0] }}</span>
            </td>
            <td>{{ fmtDate(r.submitted_at) }}</td>
            <td><div class="row-actions"><button v-if="r.report_id && r.status !== 'brouillon'" class="btn ghost small" type="button" @click.stop="open(r.report_id)">{{ r.status === 'soumis' ? 'Lire et valider' : 'Lire' }}</button></div></td>
          </tr>
        </tbody>
      </table>
    </section>

    <Modal :open="!!opened" :title="opened ? `Rapport de ${opened.report.full_name}` : ''" wide @close="opened = null">
      <template v-if="opened">
        <p class="muted">Semaine {{ weekLabel(opened.report.week_start) }} · {{ fmtDuration(Math.round(opened.hours * 60)) }} pointées sur {{ opened.days }} jour(s) · {{ opened.tasks_done.length }} tâche(s) terminée(s)</p>
        <div class="report-read boxed">
          <h3>Réalisations</h3><p>{{ opened.report.summary }}</p>
          <template v-if="opened.report.next_steps"><h3>La semaine prochaine</h3><p>{{ opened.report.next_steps }}</p></template>
          <template v-if="opened.report.blockers"><h3>Difficultés, besoins</h3><p class="blk">{{ opened.report.blockers }}</p></template>
          <template v-if="opened.tasks_done.length">
            <h3>Tâches terminées (ERP)</h3>
            <ul class="plain"><li v-for="t in opened.tasks_done" :key="t.title + t.completed_at">{{ t.title }} <small class="muted">· {{ t.project_name }}</small></li></ul>
          </template>
        </div>
        <template v-if="opened.report.status === 'soumis'">
          <label class="field"><span>Commentaire <small class="muted">(obligatoire pour renvoyer)</small></span><textarea v-model="comment" maxlength="2000" rows="3" /></label>
          <div class="form-actions">
            <button class="btn ghost" type="button" :disabled="!comment.trim()" @click="review('a_revoir')">Renvoyer pour correction</button>
            <button class="btn" type="button" @click="review('valide')"><Icon name="check" :size="18" /> Valider</button>
          </div>
        </template>
        <p v-else class="notice" :class="opened.report.status === 'valide' ? 'ok' : 'warn'">
          {{ reportStatus[opened.report.status]?.[0] }} par {{ opened.report.reviewer_name }}
          <template v-if="opened.report.review_comment"> : « {{ opened.report.review_comment }} »</template>
        </p>
      </template>
    </Modal>
  </section>
</template>

<style scoped>
.weekbar { display: flex; align-items: center; gap: 12px; margin-bottom: 20px; background: var(--tile); border-radius: 22px; padding: 10px 14px; flex-wrap: wrap; }
.weekbar > div { display: grid; min-width: 220px; }
.weekbar b { font-size: 16px; font-weight: 650; }
.weekbar small { color: var(--muted); font-size: 13px; }
.weekbar .icon-btn { background: var(--surface); }
.weekbar .icon-btn:disabled { opacity: .35; cursor: default; }
.report-form { display: grid; gap: 18px; }
.linkish { border: 0; background: none; color: var(--blue); font: inherit; cursor: pointer; padding: 0; text-decoration: underline; }
.report-read { display: grid; gap: 6px; }
.report-read.boxed { background: var(--tile); border-radius: 20px; padding: 18px 20px; }
.report-read h3 { font-size: 14px; color: var(--muted); font-weight: 500; margin-top: 10px; }
.report-read h3:first-child { margin-top: 0; }
.report-read p { white-space: pre-line; line-height: 1.6; font-size: 15px; }
.report-read .blk { color: #8a5a00; }
.plain { margin: 0; padding-left: 18px; line-height: 1.7; font-size: 14px; }
.notice.warn { background: #fdf1d4; color: #8a5a00; }
.facts { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
.facts div { background: rgba(255, 255, 255, .07); border-radius: 18px; padding: 14px; display: grid; gap: 2px; }
.facts strong { font-size: 24px; font-weight: 700; letter-spacing: -.02em; }
.facts span { color: #a9bdd0; font-size: 13px; }
.done { list-style: none; margin: 0; padding: 0; display: grid; gap: 10px; }
.done li { display: flex; gap: 10px; align-items: flex-start; font-size: 14px; }
.done li svg { color: var(--gold); margin-top: 2px; flex: none; }
.done small { display: block; color: #a9bdd0; font-size: 12px; }
.history { display: grid; gap: 6px; }
.hist { display: flex; justify-content: space-between; align-items: center; gap: 8px; border: 0; background: var(--surface); border-radius: 14px; padding: 12px 14px; font: inherit; font-size: 14px; cursor: pointer; color: var(--ink); text-align: left; }
.hist:hover, .hist.cur { background: var(--tile); }
</style>
