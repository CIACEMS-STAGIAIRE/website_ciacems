<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import VisibilityPicker from '../../components/VisibilityPicker.vue'
import { docCategories, fmtDate, fmtSize, nullify } from '../../labels'
import { openPrint, printable } from '../../printer'
import { desktopInvoke } from '../../scanner'
import { currentUser } from '../../session'
import type { Doc } from '../../types'
import { badge, defaultVisibility, visibilityLabels, type Visibility } from '../../visibility'
import '../app/workspace.css'
import './modules.css'

const route = useRoute()
const router = useRouter()
const role = computed(() => currentUser.value!.role)
const view = computed(() => (route.query.vue === 'courrier' || route.query.vue === 'archives' ? route.query.vue : 'tous'))
const setView = (v: string) => router.replace({ query: v === 'tous' ? {} : { vue: v } })

const docs = ref<Doc[]>([])
const loading = ref(true)
const error = ref('')
const notice = ref('')
const search = ref('')
const category = ref('')
const mine = ref(false)
let timer: number | undefined

function fail(e: unknown) {
  error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
}

async function load() {
  loading.value = true
  const p = new URLSearchParams()
  if (search.value.trim()) p.set('q', search.value.trim())
  if (category.value) p.set('category', category.value)
  if (view.value === 'archives') p.set('archived', 'true')
  if (mine.value) p.set('mine', 'true')
  try {
    docs.value = (await api<{ documents: Doc[] }>(`/documents?${p}`)).documents
  } catch (e) {
    fail(e)
  } finally {
    loading.value = false
  }
}
onMounted(load)
watch([view, category, mine], load)
watch(search, () => {
  clearTimeout(timer)
  timer = window.setTimeout(load, 250)
})

const shown = computed(() => (view.value === 'courrier' ? docs.value.filter((d) => d.category.startsWith('courrier')) : docs.value))
const ext = (d: Doc) => (d.file_name.split('.').pop() ?? '').toUpperCase().slice(0, 4)
const extTone = (d: Doc) => {
  const e = ext(d)
  if (e === 'PDF') return 'pdf'
  if (['PNG', 'JPG', 'JPEG', 'WEBP'].includes(e)) return 'img'
  if (['XLSX', 'XLS', 'ODS', 'CSV'].includes(e)) return 'sheet'
  return 'doc'
}
const canPrint = desktopInvoke() !== null
const viewable = (d: Doc) => ['application/pdf', 'image/png', 'image/jpeg', 'image/webp'].includes(d.mime)
const fileUrl = (d: Doc, download = false) => `/api/documents/${d.id}/file${download ? '?download=true' : ''}`

// ——— Dépôt ———
const open = ref(false)
const editing = ref<Doc | null>(null)
const file = ref<File | null>(null)
const dragging = ref(false)
const progress = ref<number | null>(null)
const formError = ref('')
const clients = ref<{ id: string; name: string }[]>([])
const projects = ref<{ id: string; name: string }[]>([])
const blank = () => ({
  title: '', category: view.value === 'courrier' ? 'courrier_entrant' : 'autre', reference: '', doc_date: '',
  visibility: defaultVisibility(role.value) as Visibility, client_id: '', project_id: '', description: '',
})
const form = ref(blank())
const shared = ref<string[]>([])
const MAX = 25 * 1024 * 1024
const ACCEPT = '.pdf,.png,.jpg,.jpeg,.webp,.docx,.xlsx,.pptx,.odt,.ods,.zip,.doc,.xls,.txt,.csv'

async function loadLinks() {
  const [c, p] = await Promise.all([
    api<{ clients: { id: string; name: string }[] }>('/clients').catch(() => ({ clients: [] })),
    api<{ projects: { id: string; name: string }[] }>('/projects').catch(() => ({ projects: [] })),
  ])
  clients.value = c.clients
  projects.value = p.projects
}
function openUpload() {
  editing.value = null
  file.value = null
  form.value = blank()
  shared.value = []
  formError.value = ''
  progress.value = null
  open.value = true
  loadLinks()
}
function openEdit(d: Doc) {
  editing.value = d
  form.value = {
    title: d.title, category: d.category, reference: d.reference ?? '', doc_date: d.doc_date ?? '', visibility: d.visibility,
    client_id: d.client_id ?? '', project_id: d.project_id ?? '', description: d.description ?? '',
  }
  shared.value = d.shared_with.map((p) => p.id)
  formError.value = ''
  open.value = true
  loadLinks()
}
function pick(f: File | undefined | null) {
  if (!f) return
  formError.value = ''
  if (f.size > MAX) {
    formError.value = `« ${f.name} » pèse ${fmtSize(f.size)} : 25 Mo au plus.`
    return
  }
  file.value = f
  if (!form.value.title) form.value.title = f.name.replace(/\.[^.]+$/, '').replace(/[_-]+/g, ' ')
}
function onDrop(e: DragEvent) {
  dragging.value = false
  pick(e.dataTransfer?.files[0])
}

/** XMLHttpRequest rather than fetch, for the progress bar. */
function send(data: FormData): Promise<void> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest()
    xhr.open('POST', '/api/documents')
    xhr.withCredentials = true
    xhr.upload.onprogress = (e) => {
      if (e.lengthComputable) progress.value = Math.round((e.loaded / e.total) * 100)
    }
    xhr.onload = () => {
      if (xhr.status >= 200 && xhr.status < 300) return resolve()
      let msg = 'Le dépôt a échoué.'
      try {
        msg = JSON.parse(xhr.responseText).error ?? msg
      } catch {
        if (xhr.status === 413) msg = 'Fichier trop lourd.'
      }
      reject(new ApiError(xhr.status, msg))
    }
    xhr.onerror = () => reject(new ApiError(0, 'Le serveur ne répond pas. Vérifiez votre connexion puis réessayez.'))
    xhr.send(data)
  })
}

/** Chosen people are sent only for « Personnes choisies ». */
const sharedIds = () => (form.value.visibility === 'personnes' ? shared.value : [])
const missingPeople = computed(() => form.value.visibility === 'personnes' && !shared.value.length)

async function save() {
  formError.value = ''
  try {
    if (editing.value) {
      await api(`/documents/${editing.value.id}`, { method: 'PUT', body: { ...nullify(form.value), shared_with: sharedIds() } })
      notice.value = `« ${form.value.title} » mis à jour.`
    } else {
      const data = new FormData()
      for (const [k, v] of Object.entries(form.value)) if (v) data.append(k, v)
      for (const id of sharedIds()) data.append('shared_with', id)
      data.append('file', file.value!)
      progress.value = 0
      await send(data)
      notice.value = `« ${form.value.title} » déposé.`
    }
    open.value = false
    await load()
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    progress.value = null
  }
}

async function archive(d: Doc, value: boolean) {
  try {
    const { shared_with, ...rest } = d
    await api(`/documents/${d.id}`, { method: 'PUT', body: { ...nullify(rest), shared_with: shared_with.map((p) => p.id), is_archived: value } })
    notice.value = value ? `« ${d.title} » archivé.` : `« ${d.title} » restauré.`
    await load()
  } catch (e) {
    fail(e)
  }
}
async function remove(d: Doc) {
  if (!confirm(`Supprimer définitivement « ${d.title} » ? Le fichier sera effacé du serveur.`)) return
  try {
    await api(`/documents/${d.id}`, { method: 'DELETE' })
    notice.value = `« ${d.title} » supprimé.`
    await load()
  } catch (e) {
    fail(e)
  }
}
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>{{ view === 'courrier' ? 'Courrier' : view === 'archives' ? 'Archives' : 'Documents' }}</h1>
        <p>Courriers, contrats, devis, factures et pièces de travail, classés et retrouvables en un instant. Chacun choisit qui voit ce qu’il dépose.</p>
      </div>
      <button v-if="view !== 'archives'" class="btn" type="button" @click="openUpload"><Icon name="plus" :size="18" /> Déposer un document</button>
    </header>

    <div class="toolbar rise d2">
      <div class="pills" role="group" aria-label="Documents affichés">
        <button type="button" :aria-pressed="view === 'tous'" @click="setView('tous')">Tous</button>
        <button type="button" :aria-pressed="view === 'courrier'" @click="setView('courrier')">Courrier</button>
        <button type="button" :aria-pressed="view === 'archives'" @click="setView('archives')">Archives</button>
      </div>
      <div class="filters">
        <div class="pills" role="group" aria-label="Auteur">
          <button type="button" :aria-pressed="mine" @click="mine = !mine">Mes documents</button>
        </div>
        <label class="field"><span class="sr">Catégorie</span>
          <select v-model="category"><option value="">Toutes les catégories</option><option v-for="(v, k) in docCategories" :key="k" :value="k">{{ v }}</option></select>
        </label>
        <label class="field search"><span class="sr">Rechercher</span><input v-model="search" type="search" placeholder="Titre, référence, client, nom du fichier…" /></label>
      </div>
    </div>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <div class="card table-wrap rise d3">
      <p v-if="loading && !docs.length" class="empty">Chargement…</p>
      <p v-else-if="!shown.length" class="empty">
        {{ search || category || mine ? 'Aucun document ne correspond à cette recherche.' : view === 'archives' ? 'Aucun document archivé.' : 'Aucun document pour le moment. Déposez le premier avec « Déposer un document ».' }}
      </p>
      <table v-else class="data">
        <thead><tr><th>Document</th><th>Catégorie</th><th>Lié à</th><th>Date</th><th class="num">Taille</th><th><span class="sr">Actions</span></th></tr></thead>
        <tbody>
          <tr v-for="d in shown" :key="d.id">
            <td>
              <div class="person">
                <span class="ext" :class="extTone(d)">{{ ext(d) }}</span>
                <div>
                  <strong>{{ d.title }}</strong>
                  <span
                    class="vis-badge" :class="d.visibility"
                    :title="d.visibility === 'personnes' ? `Visible par vous et : ${d.shared_with.map((p) => p.full_name).join(', ')}` : visibilityLabels[d.visibility]"
                  ><Icon v-if="d.visibility === 'prive' || d.visibility === 'direction'" name="lock" :size="11" />{{ badge(d.visibility, d.shared_with.length) }}</span>
                  <small class="block">{{ d.reference ? `${d.reference} · ` : '' }}{{ d.file_name }}</small>
                </div>
              </div>
            </td>
            <td>{{ docCategories[d.category] }}</td>
            <td>
              <RouterLink v-if="d.project_id" :to="`/projets/${d.project_id}`" class="link">{{ d.project_name }}</RouterLink>
              <small v-if="d.client_name" class="block">{{ d.client_name }}</small>
              <span v-if="!d.project_id && !d.client_name" class="muted">—</span>
            </td>
            <td><strong>{{ fmtDate(d.doc_date ?? d.created_at, true) }}</strong><small>{{ d.uploaded_by_name ? `par ${d.uploaded_by_name}` : '' }}</small></td>
            <td class="num">{{ fmtSize(d.size_bytes) }}</td>
            <td>
              <div class="row-actions">
                <a v-if="viewable(d)" class="icon-btn" :href="fileUrl(d)" target="_blank" rel="noopener" title="Ouvrir dans un onglet"><Icon name="eye" :size="16" /></a>
                <button v-if="canPrint && printable(d.mime)" class="icon-btn" type="button" title="Imprimer" @click="openPrint({ title: d.title, url: fileUrl(d) })"><Icon name="printer" :size="16" /></button>
                <a class="icon-btn" :href="fileUrl(d, true)" title="Télécharger"><Icon name="download" :size="16" /></a>
                <template v-if="d.can_edit">
                  <button class="icon-btn" type="button" title="Modifier" @click="openEdit(d)"><Icon name="pen" :size="16" /></button>
                  <button class="icon-btn" type="button" :title="d.is_archived ? 'Restaurer' : 'Archiver'" @click="archive(d, !d.is_archived)"><Icon :name="d.is_archived ? 'unlock' : 'archive'" :size="16" /></button>
                </template>
                <button v-if="role === 'admin'" class="icon-btn danger" type="button" title="Supprimer définitivement" @click="remove(d)"><Icon name="close" :size="16" /></button>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <Modal :open="open" :title="editing ? 'Modifier le document' : 'Déposer un document'" wide @close="progress === null && (open = false)">
      <form class="form-grid" novalidate @submit.prevent="save">
        <label
          v-if="!editing" class="drop full" :class="{ over: dragging, has: file }"
          @dragover.prevent="dragging = true" @dragleave.prevent="dragging = false" @drop.prevent="onDrop"
        >
          <input type="file" :accept="ACCEPT" class="sr" @change="pick(($event.target as HTMLInputElement).files?.[0])" />
          <span class="drop-icon"><Icon :name="file ? 'check' : 'file'" :size="26" /></span>
          <b v-if="file">{{ file.name }}</b>
          <b v-else>Glissez un fichier ici ou cliquez pour le choisir</b>
          <small>{{ file ? fmtSize(file.size) : 'PDF, images, Word, Excel, PowerPoint, OpenDocument, ZIP, TXT, CSV · 25 Mo au plus' }}</small>
        </label>
        <label class="field full"><span>Titre</span><input v-model.trim="form.title" maxlength="200" placeholder="Ex. Contrat de maintenance SIB 2027" /></label>
        <label class="field"><span>Catégorie</span><select v-model="form.category"><option v-for="(v, k) in docCategories" :key="k" :value="k">{{ v }}</option></select></label>
        <label class="field"><span>Référence <small class="muted">(n° de courrier, de facture…)</small></span><input v-model.trim="form.reference" maxlength="80" /></label>
        <label class="field"><span>Date du document</span><input v-model="form.doc_date" type="date" /></label>
        <label class="field"><span>Client</span><select v-model="form.client_id"><option value="">Aucun</option><option v-for="c in clients" :key="c.id" :value="c.id">{{ c.name }}</option></select></label>
        <label class="field"><span>Projet</span><select v-model="form.project_id"><option value="">Aucun</option><option v-for="p in projects" :key="p.id" :value="p.id">{{ p.name }}</option></select></label>
        <label class="field full"><span>Description</span><textarea v-model="form.description" maxlength="4000" rows="3" /></label>
        <VisibilityPicker v-model:visibility="form.visibility" v-model:shared="shared" :author-only="!!editing && !editing.is_mine" />
        <div v-if="progress !== null" class="full upload-progress">
          <div class="progress"><i :style="{ width: `${progress}%` }" /></div><small>Envoi… {{ progress }} %</small>
        </div>
        <p v-if="formError" class="notice error full" role="alert">{{ formError }}</p>
        <div class="form-actions full">
          <button class="btn ghost" type="button" :disabled="progress !== null" @click="open = false">Annuler</button>
          <small v-if="missingPeople" class="muted">Cochez au moins une personne.</small>
          <button class="btn" type="submit" :disabled="progress !== null || (!editing && !file) || !form.title || missingPeople">{{ editing ? 'Enregistrer' : progress !== null ? 'Envoi…' : 'Déposer' }}</button>
        </div>
      </form>
    </Modal>
  </section>
</template>

<style scoped>
.filters { display: flex; gap: 10px; flex-wrap: wrap; align-items: center; }
.filters .field { display: block; }
.filters select { width: auto; min-width: 210px; }
.filters select, .filters input { background: var(--surface); }
.search { width: 340px; max-width: 100%; }
.ext { width: 46px; height: 46px; border-radius: 14px; display: grid; place-items: center; font-size: 11px; font-weight: 700; letter-spacing: .02em; flex: none; background: var(--tile); color: var(--ink); }
.ext.pdf { background: #fde8e6; color: #a3241a; }
.ext.img { background: #e2eef8; color: #1d5f93; }
.ext.sheet { background: #e3f4ea; color: var(--ok); }
.vis-badge { display: flex; align-items: center; gap: 4px; margin: 3px 0 2px; padding: 2px 9px; border-radius: 999px; font-size: 12px; font-weight: 500; background: var(--tile); color: var(--muted); width: fit-content; }
.vis-badge.prive { background: #fdf0dc; color: #8a5a10; }
.vis-badge.personnes { background: #e7f0f8; color: #1d5f93; }
.vis-badge.direction { background: #efe9f8; color: #5b3d8f; }
.link { color: var(--ink); font-weight: 500; }
.block { display: block; }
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
</style>
