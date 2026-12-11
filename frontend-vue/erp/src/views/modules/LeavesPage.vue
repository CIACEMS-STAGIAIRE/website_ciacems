<script setup lang="ts">
// Mes congés : solde, mes demandes, nouvelle demande (ou déclaration pour la direction).
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import LeaveDetail from '../../components/LeaveDetail.vue'
import Modal from '../../components/Modal.vue'
import { countLeaveDays, fmtDate, fmtDays, leaveKind, leavePeriod, leaveStatus, leaveStatusKey, todayIso } from '../../labels'
import { currentUser } from '../../session'
import type { Holiday, LeaveBalance, LeaveRequest } from '../../types'
import { uploadForm } from '../../upload'
import '../app/workspace.css'
import './modules.css'

const route = useRoute()
const router = useRouter()
const role = computed(() => currentUser.value!.role)
const isDirection = computed(() => role.value === 'direction')
const isTrainee = computed(() => role.value === 'stagiaire')

const error = ref('')
const notice = ref('')
const fail = (e: unknown) => (error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.')

const balance = ref<LeaveBalance | null>(null)
const requests = ref<LeaveRequest[]>([])
const loaded = ref(false)

async function load() {
  try {
    const [b, list] = await Promise.all([
      api<LeaveBalance>('/leaves/balance'),
      api<{ requests: LeaveRequest[] }>('/leaves?vue=mes_demandes'),
    ])
    balance.value = b
    requests.value = list.requests
  } catch (e) {
    fail(e)
  } finally {
    loaded.value = true
  }
}
onMounted(load)

// ——— Fiche ———
const openedId = computed(() => (typeof route.query.demande === 'string' ? route.query.demande : null))
const openRequest = (id: string) => router.replace({ query: { ...route.query, demande: id } })
const closeRequest = () => {
  const { demande: _, ...rest } = route.query
  router.replace({ query: rest })
}
async function onChanged(message: string) {
  notice.value = message
  closeRequest()
  await load()
}

// ——— Nouvelle demande ———
const kinds = computed(() => Object.entries(leaveKind).filter(([k]) => !(isTrainee.value && k === 'conge_paye')))
const blank = () => ({ kind: isTrainee.value ? 'permission' : 'conge_paye', start_date: '', start_pm: false, end_date: '', end_am: false, reason: '' })
const form = ref(blank())
const file = ref<File | null>(null)
const formOpen = ref(false)
const formError = ref('')
const saving = ref(false)
const progress = ref(0)
const holidays = ref<Record<number, string[]>>({})

function startForm() {
  form.value = blank()
  file.value = null
  formError.value = ''
  formOpen.value = true
}

async function holidaysOf(year: number) {
  if (holidays.value[year] || !year) return
  try {
    const res = await api<{ holidays: Holiday[] }>(`/holidays?year=${year}`)
    holidays.value = { ...holidays.value, [year]: res.holidays.map((h) => h.day) }
  } catch {
    holidays.value = { ...holidays.value, [year]: [] }
  }
}
watch(
  () => [form.value.start_date, form.value.end_date],
  ([s, e]) => {
    if (s && (!e || e < s)) form.value.end_date = s
    for (const d of [s, e]) if (d) holidaysOf(Number(d.slice(0, 4)))
  },
)

const sameDay = computed(() => !!form.value.start_date && form.value.start_date === form.value.end_date)
/** One day cannot be both « afternoon only » and « morning only ». */
const endAm = computed(() => form.value.end_am && !(sameDay.value && form.value.start_pm))
const preview = computed(() => {
  const f = form.value
  const all = Object.values(holidays.value).flat()
  return countLeaveDays(f.start_date, f.start_pm, f.end_date, endAm.value, all)
})
const overBalance = computed(() =>
  form.value.kind === 'conge_paye' && balance.value && !balance.value.missing_start_date ? Math.max(0, preview.value - balance.value.balance) : 0,
)
const needsReason = computed(() => form.value.kind === 'permission')
const takesProof = computed(() => ['maladie', 'permission'].includes(form.value.kind))
const canSend = computed(() => !!form.value.start_date && !!form.value.end_date && preview.value > 0 && (!needsReason.value || !!form.value.reason.trim()))

function pickFile(e: Event) {
  file.value = (e.target as HTMLInputElement).files?.[0] ?? null
}

async function send() {
  saving.value = true
  formError.value = ''
  try {
    const f = form.value
    const body = { ...f, end_am: endAm.value, reason: f.reason.trim() || null }
    const { request } = await api<{ request: LeaveRequest }>('/leaves', { body })
    let msg = isDirection.value
      ? 'Absence enregistrée. L’administrateur en est informé.'
      : 'Demande envoyée. Vous recevrez un e-mail dès qu’elle sera traitée.'
    if (file.value && takesProof.value) {
      const fd = new FormData()
      fd.append('file', file.value)
      try {
        await uploadForm(`/leaves/${request.id}/attachment`, fd, (p) => (progress.value = p))
      } catch (e) {
        msg += ` Le justificatif n’a pas pu être joint (${e instanceof ApiError ? e.message : 'erreur'}) : ouvrez la demande pour réessayer.`
      }
    }
    formOpen.value = false
    notice.value = msg
    await load()
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    saving.value = false
    progress.value = 0
  }
}

/** Joint un justificatif à une demande existante (depuis la liste). */
const proofFor = ref<LeaveRequest | null>(null)
async function attachTo(e: Event) {
  const f = (e.target as HTMLInputElement).files?.[0]
  if (!f || !proofFor.value) return
  const fd = new FormData()
  fd.append('file', f)
  try {
    await uploadForm(`/leaves/${proofFor.value.id}/attachment`, fd)
    notice.value = 'Justificatif ajouté.'
    await load()
  } catch (err) {
    fail(err)
  } finally {
    proofFor.value = null
  }
}
const proofInput = ref<HTMLInputElement>()
function askProof(r: LeaveRequest) {
  proofFor.value = r
  proofInput.value!.value = ''
  proofInput.value!.click()
}

const upcoming = computed(() => requests.value.filter((r) => ['en_attente', 'acceptee'].includes(r.status) && r.end_date >= todayIso()))
const statusOf = leaveStatusKey
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Mes congés</h1>
        <p v-if="isDirection">Déclarez vos absences : elles sont enregistrées directement et l’administrateur en est informé.</p>
        <p v-else>Demandez un congé ou une permission. Une réponse de la direction suffit ; vous êtes prévenu(e) par e-mail.</p>
      </div>
      <button class="btn" type="button" @click="startForm"><Icon name="plus" :size="18" /> {{ isDirection ? 'Déclarer une absence' : 'Nouvelle demande' }}</button>
    </header>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <div class="ws-layout">
      <div class="ws-main">
        <section class="card table-wrap rise d2">
          <div class="card-head">
            <div><h2>Mes demandes</h2><p>{{ upcoming.length ? `${upcoming.length} à venir ou en cours` : 'Rien de prévu pour l’instant' }}</p></div>
          </div>
          <p v-if="loaded && !requests.length" class="empty">Aucune demande pour l’instant.</p>
          <ul v-if="requests.length" class="cards">
            <li v-for="r in requests" :key="r.id">
              <button type="button" @click="openRequest(r.id)">
                <span><strong>{{ leaveKind[r.kind] }}</strong><small>{{ leavePeriod(r) }} · {{ fmtDays(r.days) }}</small></span>
                <span class="status" :class="leaveStatus[statusOf(r)]?.[1]">{{ leaveStatus[statusOf(r)]?.[0] }}</span>
              </button>
            </li>
          </ul>
          <table v-if="requests.length" class="data wide-only">
            <thead><tr><th>Type</th><th>Période</th><th class="num">Jours</th><th>État</th><th><span class="sr">Actions</span></th></tr></thead>
            <tbody>
              <tr v-for="r in requests" :key="r.id" class="clickable" @click="openRequest(r.id)">
                <td><strong>{{ leaveKind[r.kind] }}</strong><small v-if="r.attachment_name">Justificatif joint</small></td>
                <td>{{ leavePeriod(r) }}</td>
                <td class="num">{{ fmtDays(r.days) }}</td>
                <td>
                  <span class="status" :class="leaveStatus[statusOf(r)]?.[1]">{{ leaveStatus[statusOf(r)]?.[0] }}</span>
                  <small v-if="r.decided_by_name" class="by">par {{ r.decided_by_name }}</small>
                </td>
                <td>
                  <div class="row-actions">
                    <button v-if="['maladie', 'permission'].includes(r.kind) && !r.attachment_name && r.status !== 'annulee' && r.status !== 'refusee'" class="btn ghost small" type="button" @click.stop="askProof(r)">
                      <Icon name="clip" :size="16" /> Justificatif
                    </button>
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
          <input ref="proofInput" type="file" accept="application/pdf,image/png,image/jpeg,image/webp" hidden @change="attachTo" />
        </section>
      </div>

      <aside class="ws-aside">
        <section class="dark rise d3">
          <div><h2>Mon solde</h2><p>Congés payés, en jours ouvrés</p></div>
          <template v-if="isTrainee">
            <p>Les stagiaires n’acquièrent pas de congés payés. Vous pouvez demander une permission ou signaler une absence pour maladie.</p>
          </template>
          <template v-else-if="balance">
            <div class="big">{{ String(balance.balance).replace('.', ',') }}<span v-if="balance.balance >= 0">jour{{ balance.balance > 1 ? 's' : '' }} disponible{{ balance.balance > 1 ? 's' : '' }}</span>
              <span v-else>jour{{ balance.balance < -1 ? 's' : '' }} pris par avance sur les droits à venir</span></div>
            <p v-if="balance.missing_start_date" class="hint">Votre date d’embauche n’est pas renseignée : le solde ne peut pas être calculé. Prévenez l’administrateur.</p>
            <dl class="lines">
              <div><dt>Acquis</dt><dd>{{ fmtDays(balance.accrued) }}</dd></div>
              <div v-if="balance.adjustments"><dt>Ajustements</dt><dd>{{ balance.adjustments > 0 ? '+' : '' }}{{ String(balance.adjustments).replace('.', ',') }} j</dd></div>
              <div><dt>Pris ou accordés</dt><dd>{{ fmtDays(balance.taken) }}</dd></div>
              <div v-if="balance.pending"><dt>En attente</dt><dd>{{ fmtDays(balance.pending) }}</dd></div>
            </dl>
            <p class="hint">2,2 jours acquis par mois travaillé. Les jours fériés et les week-ends ne sont pas décomptés.</p>
          </template>
        </section>
      </aside>
    </div>

    <Modal :open="formOpen" :title="isDirection ? 'Déclarer une absence' : 'Nouvelle demande'" @close="formOpen = false">
      <form class="leave-form" novalidate @submit.prevent="send">
        <p v-if="formError" class="notice error" role="alert">{{ formError }}</p>
        <label class="field">
          <span>Type</span>
          <select v-model="form.kind">
            <option v-for="[k, label] in kinds" :key="k" :value="k">{{ label }}</option>
          </select>
        </label>
        <div class="two">
          <label class="field"><span>Du</span><input v-model="form.start_date" type="date" required /></label>
          <label class="field"><span>Au</span><input v-model="form.end_date" type="date" :min="form.start_date" required /></label>
        </div>
        <div class="halves">
          <label class="check"><input v-model="form.start_pm" type="checkbox" /> {{ sameDay ? 'L’après-midi seulement' : 'À partir de l’après-midi' }}</label>
          <label v-if="!sameDay || !form.start_pm" class="check"><input v-model="form.end_am" type="checkbox" /> {{ sameDay ? 'Le matin seulement' : 'Jusqu’au midi (dernier jour)' }}</label>
        </div>

        <p v-if="form.start_date && form.end_date" class="count" :class="{ zero: !preview }">
          <template v-if="preview">{{ fmtDays(preview) }} ouvré{{ preview > 1 ? 's' : '' }}</template>
          <template v-else>Aucun jour ouvré dans cette période (week-end ou jour férié).</template>
        </p>
        <p v-if="overBalance" class="notice warn">
          Cette demande dépasse votre solde de {{ fmtDays(overBalance) }}. Vous pouvez l’envoyer : la direction décidera.
        </p>

        <label class="field">
          <span>Motif <small class="muted">{{ needsReason ? '(obligatoire)' : '(facultatif)' }}</small></span>
          <textarea v-model="form.reason" maxlength="1000" rows="3" :placeholder="needsReason ? 'Mariage, naissance, décès, démarche administrative…' : ''" />
        </label>
        <label v-if="takesProof" class="field">
          <span>Justificatif <small class="muted">(facultatif : PDF ou photo, vous pourrez l’ajouter plus tard)</small></span>
          <input type="file" accept="application/pdf,image/png,image/jpeg,image/webp" @change="pickFile" />
        </label>
        <div v-if="progress" class="progress"><span :style="{ width: `${progress}%` }" /></div>
        <div class="form-actions">
          <button class="btn ghost" type="button" @click="formOpen = false">Annuler</button>
          <button class="btn" type="submit" :disabled="saving || !canSend">{{ isDirection ? 'Enregistrer' : 'Envoyer la demande' }}</button>
        </div>
      </form>
    </Modal>

    <LeaveDetail :id="openedId" @close="closeRequest" @changed="onChanged" />
    <p class="sr">Aujourd’hui : {{ fmtDate(todayIso(), true) }}</p>
  </section>
</template>

<style scoped>
.leave-form { display: grid; gap: 16px; }
.two { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
.halves { display: grid; gap: 8px; }
.check { display: flex; gap: 10px; align-items: center; font-size: 15px; cursor: pointer; }
.check input { width: 18px; height: 18px; accent-color: var(--blue); }
.count { font-size: 18px; font-weight: 650; background: var(--tile); border-radius: 16px; padding: 12px 16px; }
.count.zero { font-size: 14px; font-weight: 500; color: var(--muted); }
.notice.warn { background: #fdf1d4; color: #8a5a00; margin: 0; }
.by { display: block; margin-top: 4px; }
.big { font-size: 52px; font-weight: 700; letter-spacing: -.04em; line-height: 1; display: grid; gap: 6px; }
.big span { font-size: 14px; font-weight: 500; color: #a9bdd0; letter-spacing: 0; }
.lines { display: grid; gap: 8px; margin: 0; }
.lines div { display: flex; justify-content: space-between; gap: 12px; font-size: 14px; border-top: 1px solid rgba(255, 255, 255, .1); padding-top: 8px; }
.lines dt { color: #a9bdd0; }
.lines dd { margin: 0; font-weight: 600; }
.hint { font-size: 13px; color: #a9bdd0; line-height: 1.5; }
.cards { display: none; list-style: none; margin: 0; padding: 0; }
.cards button { width: 100%; display: flex; justify-content: space-between; align-items: center; gap: 12px; border: 0; border-top: 1px solid var(--line); background: none; padding: 14px 2px; font: inherit; color: var(--ink); text-align: left; cursor: pointer; }
.cards strong { display: block; font-weight: 600; }
.cards small { color: var(--muted); font-size: 13px; }
@media (max-width: 700px) { .cards { display: block; } .wide-only { display: none; } }
@media (max-width: 560px) { .two { grid-template-columns: 1fr; } }
</style>
