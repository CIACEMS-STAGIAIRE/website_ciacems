<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import SignDialog from '../../components/SignDialog.vue'
import { docCategories, fmtDate, fmtSize, signatureStatus } from '../../labels'
import { currentUser } from '../../session'
import type { SignatureEvent, SignatureRequest } from '../../types'
import { uploadForm } from '../../upload'
import '../app/workspace.css'
import './modules.css'

// Parapheur : l'assistante (ou la direction) soumet un PDF, le signataire désigné le
// signe ou le refuse avec un motif.

const route = useRoute()
const router = useRouter()
const me = computed(() => currentUser.value!)
const canSign = computed(() => me.value.role === 'direction' || me.value.role === 'admin')

type View = 'a_signer' | 'mes_demandes' | 'tout'
const view = computed<View>(() => {
  const v = route.query.vue
  if (v === 'a_signer' || v === 'mes_demandes' || v === 'tout') return v
  return canSign.value ? 'a_signer' : 'mes_demandes'
})
const setView = (v: View) => router.replace({ query: { vue: v } })
const status = ref('')

const requests = ref<SignatureRequest[]>([])
const loading = ref(true)
const error = ref('')
const notice = ref('')
const fail = (e: unknown) => (error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.')

async function load() {
  loading.value = true
  error.value = ''
  const p = new URLSearchParams()
  if (view.value !== 'tout') p.set('vue', view.value)
  const st = view.value === 'a_signer' && !status.value ? 'en_attente' : status.value
  if (st) p.set('status', st)
  try {
    requests.value = (await api<{ requests: SignatureRequest[] }>(`/signatures?${p}`)).requests
  } catch (e) {
    fail(e)
  } finally {
    loading.value = false
  }
  selected.value = selected.value.filter((id) => requests.value.some((r) => r.id === id && mayDecide(r)))
}
onMounted(async () => {
  await load()
  if (typeof route.query.demande === 'string') openDetail(route.query.demande)
})
watch([view, status], load)

const mayDecide = (r: SignatureRequest) => r.status === 'en_attente' && r.signer_id === me.value.id
const isMine = (r: SignatureRequest) => r.requested_by === me.value.id || me.value.role === 'admin'
const pending = computed(() => requests.value.filter(mayDecide))

// Sélection pour signer plusieurs documents d'un coup.
const selected = ref<string[]>([])
const allSelected = computed(() => pending.value.length > 0 && pending.value.every((r) => selected.value.includes(r.id)))
function toggleAll() {
  selected.value = allSelected.value ? [] : pending.value.map((r) => r.id)
}

const signing = ref<SignatureRequest[]>([])
function onSigned(done: SignatureRequest[]) {
  signing.value = []
  selected.value = []
  notice.value = done.length > 1 ? `${done.length} documents signés. Les copies signées sont classées dans Documents.` : `« ${done[0]?.title} » est signé. La copie signée est classée dans Documents.`
  load()
  if (shown.value) openDetail(shown.value.request.id)
}

// Refus.
const refusing = ref<SignatureRequest | null>(null)
const refuseComment = ref('')
const refuseError = ref('')
const busy = ref(false)
function openRefuse(r: SignatureRequest) {
  refusing.value = r
  refuseComment.value = ''
  refuseError.value = ''
}
async function refuse() {
  if (!refusing.value) return
  busy.value = true
  refuseError.value = ''
  try {
    await api(`/signatures/${refusing.value.id}/refuse`, { body: { comment: refuseComment.value } })
    notice.value = `« ${refusing.value.title} » est refusé. ${refusing.value.requester_name ?? 'Le demandeur'} est prévenu(e) par e-mail.`
    const id = refusing.value.id
    refusing.value = null
    await load()
    if (shown.value?.request.id === id) openDetail(id)
  } catch (e) {
    refuseError.value = e instanceof ApiError ? e.message : 'Refus impossible.'
  } finally {
    busy.value = false
  }
}

async function cancel(r: SignatureRequest) {
  if (!confirm(`Retirer « ${r.title} » du parapheur ?`)) return
  try {
    await api(`/signatures/${r.id}/cancel`, { method: 'POST' })
    notice.value = `« ${r.title} » est retiré du parapheur.`
    shown.value = null
    load()
  } catch (e) {
    fail(e)
  }
}

// Détail et journal.
const shown = ref<{ request: SignatureRequest; events: SignatureEvent[] } | null>(null)
async function openDetail(id: string) {
  try {
    shown.value = await api<{ request: SignatureRequest; events: SignatureEvent[] }>(`/signatures/${id}`)
  } catch (e) {
    fail(e)
  }
}
function closeDetail() {
  shown.value = null
  if (route.query.demande) router.replace({ query: { ...route.query, demande: undefined } })
}
const actions: Record<SignatureEvent['action'], string> = {
  soumis: 'Soumis à la signature',
  nouvelle_version: 'Nouvelle version envoyée',
  signe: 'Signé',
  refuse: 'Refusé',
  annule: 'Retiré du parapheur',
}
const when = (d: string) =>
  new Date(d).toLocaleString('fr-FR', { timeZone: 'Africa/Abidjan', day: 'numeric', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit' })

// Soumission d'un document, ou d'une nouvelle version.
interface Signer {
  id: string
  full_name: string
  role: string
  job_title: string | null
}
const signers = ref<Signer[]>([])
const clients = ref<{ id: string; name: string }[]>([])
const projects = ref<{ id: string; name: string }[]>([])
const formOpen = ref(false)
const versionOf = ref<SignatureRequest | null>(null)
const file = ref<File | null>(null)
const dragging = ref(false)
const progress = ref<number | null>(null)
const formError = ref('')
const blank = () => ({ title: '', signer_id: '', category: 'autre', visibility: 'direction', client_id: '', project_id: '', due_date: '', urgent: false, note: '' })
const form = ref(blank())

async function loadLists() {
  if (signers.value.length) return
  const [s, c, p] = await Promise.all([
    api<{ signers: Signer[] }>('/signatures/signers').catch(() => ({ signers: [] })),
    api<{ clients: { id: string; name: string }[] }>('/clients').catch(() => ({ clients: [] })),
    api<{ projects: { id: string; name: string }[] }>('/projects').catch(() => ({ projects: [] })),
  ])
  signers.value = s.signers
  clients.value = c.clients
  projects.value = p.projects
}
async function openSubmit() {
  versionOf.value = null
  form.value = blank()
  file.value = null
  formError.value = ''
  formOpen.value = true
  await loadLists()
  if (!form.value.signer_id) form.value.signer_id = signers.value.find((s) => s.role === 'direction')?.id ?? signers.value[0]?.id ?? ''
}
function openVersion(r: SignatureRequest) {
  versionOf.value = r
  form.value = { ...blank(), note: '' }
  file.value = null
  formError.value = ''
  formOpen.value = true
}
function pick(f?: File | null) {
  formError.value = ''
  if (!f) return
  if (!f.name.toLowerCase().endsWith('.pdf')) {
    formError.value = 'Seuls les fichiers PDF peuvent passer au parapheur. Enregistrez le document en PDF (Fichier › Exporter en PDF).'
    return
  }
  file.value = f
  if (!versionOf.value && !form.value.title) form.value.title = f.name.replace(/\.pdf$/i, '')
}
function onDrop(e: DragEvent) {
  dragging.value = false
  pick(e.dataTransfer?.files[0])
}
async function submit() {
  if (!file.value) return
  formError.value = ''
  const data = new FormData()
  if (versionOf.value) {
    if (form.value.note.trim()) data.append('note', form.value.note.trim())
  } else {
    for (const [k, v] of Object.entries(form.value)) {
      if (typeof v === 'boolean') data.append(k, String(v))
      else if (v.trim()) data.append(k, v.trim())
    }
  }
  data.append('file', file.value)
  progress.value = 0
  try {
    const path = versionOf.value ? `/signatures/${versionOf.value.id}/version` : '/signatures'
    const r = await uploadForm<{ request: SignatureRequest }>(path, data, (p) => (progress.value = p))
    notice.value = versionOf.value
      ? `La version ${r.request.version} de « ${r.request.title} » est envoyée à ${r.request.signer_name}.`
      : `« ${r.request.title} » (${r.request.reference}) est dans le parapheur de ${r.request.signer_name}, prévenu(e) par e-mail.`
    formOpen.value = false
    const id = versionOf.value?.id
    await load()
    if (id && shown.value?.request.id === id) openDetail(id)
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'L’envoi a échoué.'
  } finally {
    progress.value = null
  }
}

function meta(r: SignatureRequest) {
  const parts = [`${r.pages} page${r.pages > 1 ? 's' : ''}`, docCategories[r.category] ?? r.category]
  if (r.version > 1) parts.push(`version ${r.version}`)
  if (r.client_name) parts.push(r.client_name)
  return parts.join(' · ')
}
function who(r: SignatureRequest) {
  return `${r.requester_name ?? '—'} → ${r.signer_name}`
}
const overdue = (r: SignatureRequest) => r.status === 'en_attente' && r.due_date && r.due_date < new Date().toISOString().slice(0, 10)
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Parapheur</h1>
        <p v-if="canSign">Les documents préparés pour vous : lisez-les, signez-les (un par un ou plusieurs à la fois) ou refusez-les avec un motif.</p>
        <p v-else>Soumettez un document à la signature de la direction et suivez où il en est.</p>
      </div>
      <button class="btn" type="button" @click="openSubmit"><Icon name="plus" :size="18" /> Soumettre un document</button>
    </header>

    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>
    <p v-if="error" class="notice error" role="alert">{{ error }}</p>

    <div class="toolbar rise d2">
      <div class="pills" role="group" aria-label="Documents affichés">
        <button v-if="canSign" type="button" :aria-pressed="view === 'a_signer'" @click="setView('a_signer')">À signer</button>
        <button type="button" :aria-pressed="view === 'mes_demandes'" @click="setView('mes_demandes')">Mes demandes</button>
        <button type="button" :aria-pressed="view === 'tout'" @click="setView('tout')">Tout le parapheur</button>
      </div>
      <div class="filters">
        <label v-if="canSign && view === 'a_signer' && pending.length > 1" class="check">
          <input type="checkbox" :checked="allSelected" @change="toggleAll" /> Tout sélectionner
        </label>
        <button v-if="selected.length" type="button" class="btn small" @click="signing = requests.filter((r) => selected.includes(r.id))">
          <Icon name="pen" :size="15" /> Signer la sélection ({{ selected.length }})
        </button>
        <label class="field"><span class="sr">Statut</span>
          <select v-model="status">
            <option value="">{{ view === 'a_signer' ? 'En attente' : 'Tous les statuts' }}</option>
            <option v-for="(v, k) in signatureStatus" :key="k" :value="k">{{ v[0] }}</option>
          </select>
        </label>
      </div>
    </div>

    <p v-if="loading" class="empty">Chargement…</p>
    <div v-else-if="!requests.length" class="empty rise d3">
      <template v-if="view === 'a_signer'">Aucun document n’attend votre signature. Tout est à jour.</template>
      <template v-else-if="view === 'mes_demandes'">Vous n’avez soumis aucun document. Cliquez sur « Soumettre un document » pour commencer.</template>
      <template v-else>Le parapheur est vide.</template>
    </div>
    <ul v-else class="list card rise d3">
      <li v-for="r in requests" :key="r.id" :class="{ urgent: r.urgent && r.status === 'en_attente' }">
        <input
          v-if="mayDecide(r)" v-model="selected" type="checkbox" class="pick" :value="r.id" :aria-label="`Sélectionner ${r.title}`"
        />
        <span v-else class="pick-space" />
        <span class="pdf" :class="r.status">PDF</span>
        <button type="button" class="main" @click="openDetail(r.id)">
          <b>
            {{ r.title }}
            <span class="status" :class="signatureStatus[r.status]?.[1]">{{ signatureStatus[r.status]?.[0] }}</span>
            <span v-if="r.urgent && r.status === 'en_attente'" class="status danger">Urgent</span>
          </b>
          <small>{{ r.reference }} · {{ meta(r) }}</small>
          <small>{{ who(r) }} · {{ r.status === 'en_attente' ? `soumis le ${fmtDate(r.updated_at)}` : r.decided_at ? `${signatureStatus[r.status]?.[0].toLowerCase()} le ${fmtDate(r.decided_at)}` : `le ${fmtDate(r.updated_at)}` }}<template v-if="r.due_date && r.status === 'en_attente'"> · <span :class="{ late: overdue(r) }">avant le {{ fmtDate(r.due_date) }}</span></template></small>
          <small v-if="r.status === 'refuse' && r.decision_comment" class="motif">Motif : {{ r.decision_comment }}</small>
        </button>
        <div class="acts">
          <a :href="`/api/signatures/${r.id}/${r.status === 'signe' ? 'signed' : 'file'}`" target="_blank" rel="noopener" class="icon-btn" :aria-label="r.status === 'signe' ? 'Lire la copie signée' : 'Lire le document'" :title="r.status === 'signe' ? 'Lire la copie signée' : 'Lire le document'"><Icon name="eye" :size="18" /></a>
          <template v-if="mayDecide(r)">
            <button type="button" class="btn small ghost" @click="openRefuse(r)">Refuser</button>
            <button type="button" class="btn small" @click="signing = [r]">Signer</button>
          </template>
          <button v-else-if="r.status === 'refuse' && isMine(r)" type="button" class="btn small" @click="openVersion(r)">Nouvelle version</button>
          <a v-else-if="r.status === 'signe'" :href="`/api/signatures/${r.id}/signed?download=true`" class="btn small ghost"><Icon name="download" :size="15" /> Télécharger</a>
        </div>
      </li>
    </ul>

    <SignDialog :requests="signing" @close="signing = []" @signed="onSigned" />

    <Modal :open="!!refusing" title="Refuser le document" @close="refusing = null">
      <form v-if="refusing" class="form" novalidate @submit.prevent="refuse">
        <p class="muted-line">« {{ refusing.title }} » · {{ refusing.reference }}. {{ refusing.requester_name ?? 'Le demandeur' }} recevra votre motif par e-mail et pourra envoyer une nouvelle version.</p>
        <label class="field">
          <span>Motif du refus</span>
          <textarea v-model="refuseComment" rows="4" maxlength="2000" placeholder="Ex. Le montant de la ligne 3 est faux ; merci de corriger la date d’effet." required />
        </label>
        <p v-if="refuseError" class="notice error" role="alert">{{ refuseError }}</p>
        <div class="form-actions">
          <button type="button" class="btn ghost" @click="refusing = null">Annuler</button>
          <button class="btn danger-btn" :disabled="busy || !refuseComment.trim()">{{ busy ? 'Envoi…' : 'Refuser' }}</button>
        </div>
      </form>
    </Modal>

    <Modal :open="!!shown" :title="shown?.request.title ?? ''" wide @close="closeDetail">
      <div v-if="shown" class="detail">
        <div class="d-top">
          <span class="status" :class="signatureStatus[shown.request.status]?.[1]">{{ signatureStatus[shown.request.status]?.[0] }}</span>
          <span v-if="shown.request.urgent" class="status danger">Urgent</span>
          <span class="ref">{{ shown.request.reference }} · version {{ shown.request.version }}</span>
        </div>
        <dl class="facts">
          <div><dt>Fichier</dt><dd>{{ shown.request.file_name }} · {{ shown.request.pages }} page{{ shown.request.pages > 1 ? 's' : '' }} · {{ fmtSize(shown.request.size_bytes) }}</dd></div>
          <div><dt>Préparé par</dt><dd>{{ shown.request.requester_name ?? '—' }}</dd></div>
          <div><dt>Signataire</dt><dd>{{ shown.request.signer_name }}</dd></div>
          <div><dt>Catégorie</dt><dd>{{ docCategories[shown.request.category] }}{{ shown.request.visibility === 'direction' ? ' · réservé à la direction' : '' }}</dd></div>
          <div v-if="shown.request.client_name || shown.request.project_name"><dt>Lié à</dt><dd>{{ [shown.request.client_name, shown.request.project_name].filter(Boolean).join(' · ') }}</dd></div>
          <div v-if="shown.request.due_date"><dt>À signer avant le</dt><dd>{{ fmtDate(shown.request.due_date, true) }}</dd></div>
          <div v-if="shown.request.note" class="wide"><dt>Note</dt><dd>{{ shown.request.note }}</dd></div>
          <div v-if="shown.request.decision_comment" class="wide"><dt>{{ shown.request.status === 'refuse' ? 'Motif du refus' : 'Commentaire' }}</dt><dd>{{ shown.request.decision_comment }}</dd></div>
          <div class="wide"><dt>Empreinte SHA-256 du document soumis</dt><dd class="mono">{{ shown.request.sha256 }}</dd></div>
          <div v-if="shown.request.signed_sha256" class="wide"><dt>Empreinte SHA-256 de la copie signée</dt><dd class="mono">{{ shown.request.signed_sha256 }}</dd></div>
        </dl>

        <h3>Historique</h3>
        <ol class="timeline">
          <li v-for="(e, i) in shown.events" :key="i" :class="e.action">
            <b>{{ actions[e.action] }}</b>
            <small>{{ e.actor_name ?? '—' }} · {{ when(e.created_at) }} · IP {{ e.ip }}</small>
            <small v-if="e.comment" class="quote">« {{ e.comment }} »</small>
          </li>
        </ol>

        <div class="form-actions">
          <button v-if="['en_attente', 'refuse'].includes(shown.request.status) && isMine(shown.request)" type="button" class="btn ghost" @click="cancel(shown.request)">Retirer du parapheur</button>
          <button v-if="['en_attente', 'refuse'].includes(shown.request.status) && isMine(shown.request)" type="button" class="btn ghost" @click="openVersion(shown.request)">Nouvelle version</button>
          <RouterLink v-if="shown.request.document_id" :to="`/documents`" class="btn ghost">Voir dans Documents</RouterLink>
          <a :href="`/api/signatures/${shown.request.id}/file`" target="_blank" rel="noopener" class="btn ghost"><Icon name="eye" :size="16" /> Document soumis</a>
          <a v-if="shown.request.status === 'signe'" :href="`/api/signatures/${shown.request.id}/signed`" target="_blank" rel="noopener" class="btn"><Icon name="file" :size="16" /> Copie signée</a>
          <template v-if="mayDecide(shown.request)">
            <button type="button" class="btn ghost" @click="openRefuse(shown.request)">Refuser</button>
            <button type="button" class="btn" @click="signing = [shown.request]"><Icon name="pen" :size="16" /> Signer</button>
          </template>
        </div>
      </div>
    </Modal>

    <Modal :open="formOpen" :title="versionOf ? `Nouvelle version — ${versionOf.title}` : 'Soumettre un document à la signature'" wide @close="progress === null && (formOpen = false)">
      <form class="form-grid" novalidate @submit.prevent="submit">
        <p v-if="versionOf?.decision_comment" class="notice info full">Motif du refus : {{ versionOf.decision_comment }}</p>
        <label
          class="drop full" :class="{ over: dragging, has: file }"
          @dragover.prevent="dragging = true" @dragleave.prevent="dragging = false" @drop.prevent="onDrop"
        >
          <input type="file" accept="application/pdf,.pdf" class="sr" @change="pick(($event.target as HTMLInputElement).files?.[0])" />
          <span class="drop-icon"><Icon :name="file ? 'check' : 'file'" :size="26" /></span>
          <b v-if="file">{{ file.name }}</b>
          <b v-else>Glissez le PDF ici ou cliquez pour le choisir</b>
          <small>{{ file ? fmtSize(file.size) : 'PDF uniquement, non protégé par mot de passe · 25 Mo au plus' }}</small>
        </label>
        <template v-if="!versionOf">
          <label class="field full"><span>Titre</span><input v-model="form.title" maxlength="200" placeholder="Ex. Proposition commerciale — Le Don de Soi" /></label>
          <label class="field">
            <span>Signataire</span>
            <select v-model="form.signer_id" required>
              <option v-for="s in signers" :key="s.id" :value="s.id">{{ s.full_name }}{{ s.job_title ? ` — ${s.job_title}` : s.role === 'direction' ? ' — Direction générale' : ' — Direction technique' }}</option>
            </select>
          </label>
          <label class="field"><span>Catégorie</span><select v-model="form.category"><option v-for="(v, k) in docCategories" :key="k" :value="k">{{ v }}</option></select></label>
          <label class="field"><span>À signer avant le <small class="muted">(facultatif)</small></span><input v-model="form.due_date" type="date" /></label>
          <label class="field">
            <span>Copie signée visible par</span>
            <select v-model="form.visibility"><option value="direction">Direction et assistante seulement</option><option value="equipe">Toute l’équipe</option></select>
          </label>
          <label class="field"><span>Client</span><select v-model="form.client_id"><option value="">Aucun</option><option v-for="c in clients" :key="c.id" :value="c.id">{{ c.name }}</option></select></label>
          <label class="field"><span>Projet</span><select v-model="form.project_id"><option value="">Aucun</option><option v-for="p in projects" :key="p.id" :value="p.id">{{ p.name }}</option></select></label>
          <label class="check full"><input v-model="form.urgent" type="checkbox" /> Urgent : le signataire le verra en tête de liste</label>
        </template>
        <label class="field full">
          <span>{{ versionOf ? 'Ce qui a changé' : 'Note pour le signataire' }} <small class="muted">(facultatif)</small></span>
          <textarea v-model="form.note" maxlength="2000" rows="3" :placeholder="versionOf ? 'Ex. Montant corrigé en page 2.' : 'Ex. Deux exemplaires à retourner au client avant vendredi.'" />
        </label>
        <div v-if="progress !== null" class="full upload-progress">
          <div class="progress"><i :style="{ width: `${progress}%` }" /></div><small>Envoi… {{ progress }} %</small>
        </div>
        <p v-if="formError" class="notice error full" role="alert">{{ formError }}</p>
        <div class="form-actions full">
          <button class="btn ghost" type="button" :disabled="progress !== null" @click="formOpen = false">Annuler</button>
          <button class="btn" type="submit" :disabled="progress !== null || !file || (!versionOf && !form.signer_id)">
            {{ progress !== null ? 'Envoi…' : versionOf ? 'Envoyer la nouvelle version' : 'Soumettre' }}
          </button>
        </div>
      </form>
    </Modal>
  </section>
</template>

<style scoped>
.filters { display: flex; gap: 10px; flex-wrap: wrap; align-items: center; }
.filters .field { display: block; }
.filters select { width: auto; min-width: 190px; background: var(--surface); }
.check { display: inline-flex; align-items: center; gap: 8px; font-size: 14px; color: var(--ink); cursor: pointer; }
.check input, .pick { width: 18px; height: 18px; accent-color: var(--night); cursor: pointer; }

.list { list-style: none; margin: 0; padding: 8px 22px; }
.list li { display: flex; align-items: center; gap: 14px; padding: 16px 0; border-top: 1px solid var(--line); }
.list li:first-child { border-top: 0; }
.pick-space { width: 18px; flex: none; }
.pdf { flex: none; width: 44px; height: 44px; border-radius: 13px; background: var(--frame); display: grid; place-items: center; font-size: 10.5px; font-weight: 700; color: var(--muted); }
.pdf.en_attente { background: #fdf1d4; color: #8a5a00; }
.pdf.signe { background: #e3f4ea; color: var(--ok); }
.pdf.refuse { background: #fde8e6; color: #a3241a; }
.main { flex: 1; min-width: 0; display: grid; gap: 3px; border: 0; background: transparent; text-align: left; font: inherit; color: var(--ink); cursor: pointer; padding: 0; }
.main b { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; font-size: 15.5px; font-weight: 600; }
.main:hover b { text-decoration: underline; text-decoration-thickness: 1px; }
.main small { color: var(--muted); font-size: 13px; }
.motif { color: #a3241a !important; }
.acts { display: flex; align-items: center; gap: 8px; flex: none; }
.acts .btn { display: inline-flex; align-items: center; gap: 6px; text-decoration: none; }

.form { display: grid; gap: 16px; }
.muted-line { color: var(--muted); font-size: 14px; line-height: 1.55; }
.muted { color: var(--soft); font-weight: 400; }
.danger-btn { background: var(--red); }
.danger-btn:hover:not(:disabled) { background: #c22a20; }
textarea { width: 100%; border: 1.5px solid transparent; background: var(--tile); border-radius: 16px; padding: 12px 14px; font: inherit; font-size: 15px; resize: vertical; }
textarea:focus { outline: none; background: var(--surface); border-color: var(--night); }

.detail { display: grid; gap: 18px; }
.d-top { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.ref { color: var(--muted); font-size: 13.5px; }
.facts { display: grid; grid-template-columns: 1fr 1fr; gap: 12px 20px; margin: 0; }
.facts .wide { grid-column: 1 / -1; }
.facts dt { font-size: 12.5px; color: var(--muted); }
.facts dd { margin: 3px 0 0; font-size: 14.5px; overflow-wrap: anywhere; }
.mono { font-family: var(--mono); font-size: 12.5px !important; }
.detail h3 { font-size: 16px; font-weight: 650; }
.timeline { list-style: none; margin: 0; padding: 0 0 0 18px; border-left: 2px solid var(--line); display: grid; gap: 14px; }
.timeline li { position: relative; display: grid; gap: 2px; }
.timeline li::before { content: ''; position: absolute; left: -25px; top: 4px; width: 12px; height: 12px; border-radius: 50%; background: var(--tile-2); border: 2px solid var(--surface); }
.timeline li.signe::before { background: var(--ok); }
.timeline li.refuse::before { background: var(--red); }
.timeline b { font-size: 14.5px; font-weight: 600; }
.timeline small { color: var(--muted); font-size: 13px; }
.timeline .quote { color: var(--ink); }
.form-actions { flex-wrap: wrap; }
.form-actions .btn { display: inline-flex; align-items: center; gap: 8px; text-decoration: none; }

.drop {
  display: grid; justify-items: center; gap: 6px; padding: 28px 20px; border-radius: 22px; border: 2px dashed var(--tile-2);
  background: var(--tile); text-align: center; cursor: pointer; transition: border-color .2s, background .2s;
}
.drop:hover, .drop.over { border-color: var(--blue); background: #e7f0f8; }
.drop.has { border-style: solid; border-color: var(--ok); background: #eaf6ef; }
.drop:focus-within { outline: 3px solid rgba(44, 133, 198, .35); outline-offset: 2px; }
.drop-icon { width: 54px; height: 54px; border-radius: 16px; background: var(--surface); display: grid; place-items: center; }
.drop b { font-size: 15px; font-weight: 600; overflow-wrap: anywhere; }
.drop small { color: var(--muted); font-size: 13px; }
.upload-progress { display: grid; gap: 6px; }
.upload-progress small { color: var(--muted); }

@media (max-width: 720px) {
  .list { padding: 4px 16px; }
  .list li { flex-wrap: wrap; }
  .acts { width: 100%; justify-content: flex-end; }
  .facts { grid-template-columns: 1fr; }
}
</style>
