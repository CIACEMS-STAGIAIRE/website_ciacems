<script setup lang="ts">
// Un ordre de dépense : saisie (brouillon ou refusé), pièces jointes, envoi au DG, annulation.
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import {
  cancellable,
  editable,
  etatLabel,
  fcfa,
  modeLabel,
  parseAmount,
  totalOf,
  type ExpenseSettings,
  type Order,
  type PaymentMode,
} from '../../depenses'
import { fmtDate } from '../../labels'
import { openPrint } from '../../printer'
import { group } from '../../sales'
import { currentUser } from '../../session'
import { uploadForm } from '../../upload'
import '../app/workspace.css'
import './modules.css'

const props = defineProps<{ id?: string }>()
const router = useRouter()

interface EditLine {
  key: number
  label: string
  structure_id: string
  category_id: string
  amount: string
}
interface Person {
  id: string
  full_name: string
  is_active: boolean
}

const settings = ref<ExpenseSettings | null>(null)
const people = ref<Person[]>([])
const order = ref<Order | null>(null)
const error = ref('')
const notice = ref('')
const saving = ref(false)
const busy = ref(false)

const subject = ref('')
const beneficiary = ref('')
const mode = ref<PaymentMode>('especes')
const advancedBy = ref('')
const urgent = ref(false)
let seq = 0
const lines = ref<EditLine[]>([])

const isAssistant = computed(() => currentUser.value?.role === 'assistante')
const canEdit = computed(() => isAssistant.value && (!order.value || editable(order.value.etat)))
const structures = computed(() => settings.value?.structures.filter((s) => s.active) ?? [])
const categories = computed(() => settings.value?.categories.filter((c) => c.active) ?? [])
const total = computed(() => totalOf(lines.value.map((l) => ({ amount: parseAmount(l.amount) }))))

function newLine(): EditLine {
  return { key: ++seq, label: '', structure_id: structures.value[0]?.id ?? '', category_id: '', amount: '' }
}

function fill(o: Order) {
  order.value = o
  subject.value = o.subject
  beneficiary.value = o.beneficiary
  mode.value = o.payment_mode
  advancedBy.value = o.advanced_by ?? ''
  urgent.value = o.urgent
  lines.value = (o.lines ?? []).map((l) => ({ key: ++seq, label: l.label, structure_id: l.structure_id, category_id: l.category_id, amount: group(l.amount) }))
}

const why = (e: unknown) => (e instanceof ApiError ? e.message : 'Une erreur est survenue.')

onMounted(async () => {
  try {
    settings.value = await api<ExpenseSettings>('/depenses/parametres')
    if (isAssistant.value) people.value = (await api<{ staff: Person[] }>('/staff')).staff.filter((p) => p.is_active)
    if (props.id) fill((await api<{ order: Order }>(`/depenses/${props.id}`)).order)
    else lines.value = [newLine()]
  } catch (e) {
    error.value = why(e)
  }
})

function body() {
  return {
    subject: subject.value,
    beneficiary: beneficiary.value,
    payment_mode: mode.value,
    advanced_by: advancedBy.value || null,
    urgent: urgent.value,
    lines: lines.value.map((l) => ({ label: l.label, structure_id: l.structure_id, category_id: l.category_id, amount: parseAmount(l.amount) })),
  }
}

function badLine(): string {
  for (const [i, l] of lines.value.entries()) {
    if (!l.label.trim()) return `Ligne ${i + 1} : indiquez le libellé.`
    if (!l.structure_id || !l.category_id) return `Ligne ${i + 1} : choisissez la structure et la catégorie.`
    const a = parseAmount(l.amount)
    if (!Number.isFinite(a) || a <= 0) return `Ligne ${i + 1} : montant invalide.`
  }
  return ''
}

/** Enregistre ; renvoie l'ordre à jour, ou null si la saisie est refusée. */
async function save(): Promise<Order | null> {
  error.value = badLine()
  if (error.value) return null
  saving.value = true
  try {
    const o = order.value
      ? (await api<{ order: Order }>(`/depenses/${order.value.id}`, { method: 'PUT', body: body() })).order
      : (await api<{ order: Order }>('/depenses', { body: body() })).order
    if (!order.value) {
      fill(o)
      await router.replace(`/depenses/${o.id}`)
    } else fill(o)
    notice.value = 'Enregistré.'
    return o
  } catch (e) {
    error.value = why(e)
    return null
  } finally {
    saving.value = false
  }
}

const formatAmount = (l: EditLine) => {
  const v = parseAmount(l.amount)
  if (Number.isFinite(v) && v > 0) l.amount = group(v)
}
const move = (i: number, d: number) => {
  const [l] = lines.value.splice(i, 1)
  lines.value.splice(i + d, 0, l!)
}

// Pièces jointes.
const uploading = ref<number | null>(null)
async function attach(e: Event) {
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  if (!order.value && !(await save())) return
  error.value = ''
  uploading.value = 0
  try {
    const data = new FormData()
    data.append('file', file)
    await uploadForm(`/depenses/${order.value!.id}/pieces`, data, (p) => (uploading.value = p))
    fill((await api<{ order: Order }>(`/depenses/${order.value!.id}`)).order)
  } catch (err) {
    error.value = why(err)
  } finally {
    uploading.value = null
  }
}
async function detach(pid: string) {
  if (!confirm('Retirer cette pièce ?')) return
  try {
    await api(`/depenses/${order.value!.id}/pieces/${pid}`, { method: 'DELETE' })
    fill((await api<{ order: Order }>(`/depenses/${order.value!.id}`)).order)
  } catch (e) {
    error.value = why(e)
  }
}

// Envoi au DG, renvoi après refus, annulation.
const sendOpen = ref(false)
const sendNote = ref('')
async function send() {
  const saved = await save()
  if (!saved) return (sendOpen.value = false)
  busy.value = true
  try {
    const refused = saved.etat === 'refuse'
    const path = refused ? 'renvoyer' : 'envoyer'
    const o = (await api<{ order: Order }>(`/depenses/${saved.id}/${path}`, { body: { note: sendNote.value || null, urgent: urgent.value } })).order
    fill(o)
    notice.value = refused ? 'Renvoyé au DG.' : `Envoyé au parapheur sous le n° ${o.number}.`
    sendOpen.value = false
    sendNote.value = ''
  } catch (e) {
    error.value = why(e)
    sendOpen.value = false
  } finally {
    busy.value = false
  }
}

const cancelOpen = ref(false)
const reason = ref('')
async function cancel() {
  busy.value = true
  try {
    fill((await api<{ order: Order }>(`/depenses/${order.value!.id}/annuler`, { body: { reason: reason.value } })).order)
    notice.value = 'Ordre de dépense annulé.'
    cancelOpen.value = false
  } catch (e) {
    error.value = why(e)
  } finally {
    busy.value = false
  }
}

async function remove() {
  if (!confirm('Supprimer ce brouillon ?')) return
  try {
    await api(`/depenses/${order.value!.id}`, { method: 'DELETE' })
    await router.push('/depenses')
  } catch (e) {
    error.value = why(e)
  }
}

const pdfUrl = computed(() => (order.value ? `/api/depenses/${order.value.id}/pdf` : ''))
const tone: Record<string, string> = { brouillon: 'off', au_parapheur: 'next', refuse: 'danger', a_payer: 'warn', paye: 'ok', annule: 'off' }
const title = computed(() => (order.value?.number ? `Ordre de dépense ${order.value.number}` : props.id ? 'Brouillon d’ordre de dépense' : 'Nouvel ordre de dépense'))
</script>

<template>
  <section class="editor">
    <header class="page-head rise d1">
      <div>
        <RouterLink to="/depenses" class="back"><Icon name="left" :size="16" /> Dépenses</RouterLink>
        <h1>{{ title }}</h1>
        <p v-if="order">
          <span class="status" :class="tone[order.etat]">{{ etatLabel[order.etat] }}</span>
          <span v-if="order.urgent" class="status danger">Urgent</span>
          <span class="muted"> · préparé par {{ order.created_by_name ?? '—' }}<template v-if="order.numbered_on">, envoyé le {{ fmtDate(order.numbered_on, true) }}</template></span>
        </p>
      </div>
      <div v-if="order" class="head-actions">
        <a :href="pdfUrl" target="_blank" rel="noopener" class="btn ghost small"><Icon name="eye" :size="16" /> Aperçu PDF</a>
        <button type="button" class="btn ghost small" @click="openPrint({ title: title, url: pdfUrl })"><Icon name="printer" :size="16" /> Imprimer</button>
      </div>
    </header>

    <p v-if="order?.etat === 'refuse'" class="notice error rise d1">
      <strong>Refusé par le DG :</strong> « {{ order.decision_comment ?? 'sans commentaire' }} »<br />Corrigez l’ordre puis renvoyez-le au DG.
    </p>
    <p v-if="order?.etat === 'annule'" class="notice info rise d1"><strong>Annulé :</strong> {{ order.cancel_reason }}</p>
    <p v-if="order?.etat === 'a_payer'" class="notice ok rise d1">Signé par le DG : la dépense peut être payée.</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <form class="editor" @submit.prevent="save">
      <section class="card rise d2">
        <div class="grid">
          <label class="field full"><span>Objet</span><input v-model.trim="subject" :disabled="!canEdit" maxlength="200" required placeholder="Dépenses de fonctionnement de mars" /></label>
          <label class="field full"><span>Bénéficiaire</span><input v-model.trim="beneficiary" :disabled="!canEdit" maxlength="200" required placeholder="CIE, propriétaire, Personnel CPDK…" /></label>
          <div class="field">
            <span>Mode de paiement prévu</span>
            <div class="pills" role="group" aria-label="Mode de paiement">
              <button v-for="(l, k) in modeLabel" :key="k" type="button" :disabled="!canEdit" :aria-pressed="mode === k" @click="mode = k">{{ l }}</button>
            </div>
          </div>
          <label class="field">
            <span>Avancé par <em>(si quelqu’un a payé de sa poche)</em></span>
            <select v-if="canEdit" v-model="advancedBy">
              <option value="">Personne : payé par l’entreprise</option>
              <option v-for="p in people" :key="p.id" :value="p.id">{{ p.full_name }}</option>
            </select>
            <input v-else :value="order?.advanced_by_name ?? 'Personne'" disabled />
          </label>
          <label class="check full"><input v-model="urgent" type="checkbox" :disabled="!canEdit" /> Urgent : en tête du parapheur du DG</label>
        </div>
      </section>

      <section class="card rise d3">
        <div class="card-head"><div><h2>Lignes</h2><p>Une ligne par dépense, avec la structure concernée.</p></div></div>
        <div class="lines-wrap">
          <table class="lines">
            <thead>
              <tr>
                <th>Libellé</th>
                <th>Structure</th>
                <th>Catégorie</th>
                <th class="n">Montant (FCFA)</th>
                <th v-if="canEdit"><span class="sr">Actions</span></th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(l, i) in lines" :key="l.key">
                <td><input v-model="l.label" :disabled="!canEdit" maxlength="200" :aria-label="`Libellé, ligne ${i + 1}`" placeholder="Recharge électricité CIE" /></td>
                <td>
                  <select v-model="l.structure_id" :disabled="!canEdit" :aria-label="`Structure, ligne ${i + 1}`">
                    <option v-for="s in structures" :key="s.id" :value="s.id">{{ s.name }}</option>
                    <option v-if="!structures.some((s) => s.id === l.structure_id)" :value="l.structure_id">{{ order?.lines?.[i]?.structure }}</option>
                  </select>
                </td>
                <td>
                  <select v-model="l.category_id" :disabled="!canEdit" :aria-label="`Catégorie, ligne ${i + 1}`">
                    <option value="" disabled>Choisir…</option>
                    <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.name }}</option>
                    <option v-if="l.category_id && !categories.some((c) => c.id === l.category_id)" :value="l.category_id">{{ order?.lines?.[i]?.category }}</option>
                  </select>
                </td>
                <td class="n"><input v-model="l.amount" class="amount" :disabled="!canEdit" inputmode="numeric" placeholder="0" :aria-label="`Montant, ligne ${i + 1}`" @blur="formatAmount(l)" /></td>
                <td v-if="canEdit">
                  <div class="tools">
                    <button type="button" class="icon-btn" :disabled="i === 0" aria-label="Monter" @click="move(i, -1)"><Icon name="up" :size="16" /></button>
                    <button type="button" class="icon-btn" :disabled="i === lines.length - 1" aria-label="Descendre" @click="move(i, 1)"><Icon name="down" :size="16" /></button>
                    <button type="button" class="icon-btn danger" :disabled="lines.length === 1" aria-label="Retirer la ligne" @click="lines.splice(i, 1)"><Icon name="close" :size="16" /></button>
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
        <button v-if="canEdit && lines.length < 30" type="button" class="btn ghost small add-line" @click="lines.push(newLine())"><Icon name="plus" :size="16" /> Ajouter une ligne</button>
        <div class="total"><span>Total</span><strong>{{ fcfa(total) }}</strong></div>
      </section>

      <section class="card rise d4">
        <div class="card-head">
          <div><h2>Pièces jointes</h2><p>Factures, reçus, état des salaires : PDF, JPEG ou PNG. Visibles par le DG et l’assistante seulement.</p></div>
          <label v-if="canEdit" class="btn ghost small upload">
            <Icon name="clip" :size="16" /> {{ uploading === null ? 'Joindre une pièce' : `Envoi… ${uploading} %` }}
            <input type="file" accept="application/pdf,image/jpeg,image/png" :disabled="uploading !== null" @change="attach" />
          </label>
        </div>
        <p v-if="!order?.attachments?.length" class="empty">Aucune pièce jointe.</p>
        <ul v-else class="files">
          <li v-for="a in order.attachments" :key="a.id">
            <a :href="`/api/depenses/${order.id}/pieces/${a.id}`" target="_blank" rel="noopener"><Icon name="file" :size="16" /> {{ a.file_name }}</a>
            <small>{{ Math.max(1, Math.round(a.size_bytes / 1024)) }} Ko</small>
            <button v-if="canEdit" type="button" class="icon-btn danger" :aria-label="`Retirer ${a.file_name}`" @click="detach(a.id)"><Icon name="close" :size="16" /></button>
          </li>
        </ul>
      </section>

      <p v-if="error" class="notice error" role="alert">{{ error }}</p>
      <div v-if="isAssistant" class="form-actions sticky">
        <button v-if="order?.etat === 'brouillon'" type="button" class="btn ghost danger-text" @click="remove">Supprimer le brouillon</button>
        <button v-if="order && cancellable(order.etat)" type="button" class="btn ghost danger-text" @click="cancelOpen = true">Annuler l’ordre</button>
        <span class="spacer" />
        <button v-if="canEdit" class="btn ghost" type="submit" :disabled="saving">{{ saving ? 'Enregistrement…' : 'Enregistrer' }}</button>
        <button v-if="canEdit" type="button" class="btn" :disabled="saving || busy" @click="sendOpen = true">
          <Icon name="pen" :size="16" /> {{ order?.etat === 'refuse' ? 'Renvoyer au DG' : 'Envoyer au parapheur' }}
        </button>
      </div>
    </form>

    <Modal :open="sendOpen" :title="order?.etat === 'refuse' ? 'Renvoyer au DG' : 'Envoyer au parapheur'" @close="sendOpen = false">
      <form class="modal-form" @submit.prevent="send">
        <p v-if="order?.etat !== 'refuse'">L’ordre reçoit son numéro définitif et part à la signature du DG. Il ne pourra plus être supprimé, seulement annulé.</p>
        <p>Total : <strong>{{ fcfa(total) }}</strong></p>
        <label class="field"><span>Note pour le DG <em>(facultatif)</em></span><textarea v-model="sendNote" rows="2" maxlength="2000" /></label>
        <div class="form-actions">
          <button type="button" class="btn ghost" @click="sendOpen = false">Retour</button>
          <button class="btn" type="submit" :disabled="busy">{{ busy ? 'Envoi…' : 'Envoyer' }}</button>
        </div>
      </form>
    </Modal>

    <Modal :open="cancelOpen" title="Annuler l’ordre de dépense" @close="cancelOpen = false">
      <form class="modal-form" @submit.prevent="cancel">
        <p>L’ordre garde son numéro, marqué « Annulé ».<template v-if="order?.etat === 'a_payer'"> La copie signée dans Documents sera marquée « ANNULÉ ».</template></p>
        <label class="field"><span>Motif</span><textarea v-model.trim="reason" rows="2" maxlength="500" required /></label>
        <div class="form-actions">
          <button type="button" class="btn ghost" @click="cancelOpen = false">Retour</button>
          <button class="btn" type="submit" :disabled="busy || !reason">Annuler l’ordre</button>
        </div>
      </form>
    </Modal>
  </section>
</template>

<style scoped>
.editor { display: grid; gap: 18px; }
.back { display: inline-flex; align-items: center; gap: 4px; color: var(--muted); text-decoration: none; font-size: 14px; margin-bottom: 6px; }
.page-head p { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
.muted { color: var(--muted); font-size: 14px; }
.head-actions { display: flex; gap: 8px; flex-wrap: wrap; }
.head-actions .btn { text-decoration: none; }
.grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
.grid .full { grid-column: 1 / -1; }
.field em { font-style: normal; color: var(--muted); font-weight: 400; }
.check { display: flex; gap: 8px; align-items: center; font-size: 14.5px; }
.lines-wrap { overflow-x: auto; }
table.lines { width: 100%; border-collapse: collapse; min-width: 720px; }
.lines th { text-align: left; font-weight: 500; font-size: 13px; color: var(--muted); padding: 8px 6px; white-space: nowrap; }
.lines td { padding: 8px 6px; border-top: 1px solid var(--line); vertical-align: top; }
.lines .n { text-align: right; }
.lines input, .lines select {
  width: 100%; font: inherit; font-size: 14px; border: 1.5px solid transparent; border-radius: 12px; background: var(--frame); padding: 9px 10px; color: var(--ink);
}
.lines input:focus, .lines select:focus { outline: none; background: var(--surface); border-color: var(--night); }
.lines input:disabled, .lines select:disabled { background: transparent; padding-left: 0; color: var(--ink); opacity: 1; appearance: none; }
.lines .amount { width: 140px; text-align: right; font-variant-numeric: tabular-nums; }
.tools { display: flex; gap: 2px; }
.tools .icon-btn { width: 32px; height: 32px; border-radius: 10px; }
.tools .icon-btn:disabled { opacity: .3; cursor: default; }
.add-line { margin-top: 12px; gap: 6px; }
.total { margin: 18px 0 0 auto; max-width: 320px; display: flex; justify-content: space-between; background: var(--night); color: #fff; border-radius: 14px; padding: 12px 14px; font-weight: 600; font-variant-numeric: tabular-nums; }
.upload { position: relative; overflow: hidden; cursor: pointer; gap: 6px; }
.upload input { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
.files { list-style: none; display: grid; gap: 8px; padding: 0; }
.files li { display: flex; align-items: center; gap: 10px; }
.files a { display: inline-flex; gap: 6px; align-items: center; color: var(--ink); font-weight: 500; text-decoration: none; }
.files a:hover { text-decoration: underline; }
.files small { color: var(--muted); }
.sticky { position: sticky; bottom: 12px; background: var(--frame); padding: 12px; border-radius: 18px; display: flex; gap: 10px; flex-wrap: wrap; align-items: center; }
.spacer { flex: 1; }
.danger-text { color: #b42318; }
.modal-form { display: grid; gap: 14px; }
@media (max-width: 760px) {
  .grid { grid-template-columns: 1fr; }
}
</style>
