<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { api, ApiError } from '../../api'
import { appHost as host, awaitIcon, type AppShortcut } from '../../appLook'
import AppMark from '../../components/AppMark.vue'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import { currentUser } from '../../session'
import { greeting, today } from '../app/greeting'
import '../app/workspace.css'
import './modules.css'

type Shortcut = AppShortcut
interface VaultStatus {
  configured: boolean
  initialized: boolean
  state: 'locked' | 'pin' | 'open'
  locked_until: string | null
}
interface Dash {
  reports_pending: number
  tasks_overdue: number
  documents_recent: number
}

const shortcuts = ref<Shortcut[]>([])
const vault = ref<VaultStatus | null>(null)
const dash = ref<Dash | null>(null)
const loading = ref(true)
const editing = ref(false)
const error = ref('')

const suggestions = [
  { label: 'e-Impôts', url: 'https://www.e-impots.gouv.ci' },
  { label: 'CNPS', url: 'https://www.cnps.ci' },
  { label: 'Webmail', url: 'https://mail.hostinger.com' },
]
const missing = computed(() => suggestions.filter((s) => !shortcuts.value.some((x) => x.url.startsWith(s.url))))

onMounted(async () => {
  const [s, v, d] = await Promise.all([
    api<{ shortcuts: Shortcut[] }>('/shortcuts').catch(() => ({ shortcuts: [] })),
    api<VaultStatus>('/vault').catch(() => null),
    api<Dash>('/dashboard').catch(() => null),
  ])
  shortcuts.value = s.shortcuts
  vault.value = v
  dash.value = d
  loading.value = false
})

const loadShortcuts = () => api<{ shortcuts: Shortcut[] }>('/shortcuts').then((r) => r.shortcuts)
function replace(s: Shortcut) {
  shortcuts.value = shortcuts.value.map((x) => (x.id === s.id ? { ...x, has_icon: s.has_icon, icon_version: s.icon_version } : x))
}
// Le logo d'un nouveau raccourci (ou d'une nouvelle adresse) arrive quelques secondes après.
function followIcon(s: Shortcut) {
  if (!s.has_icon) void awaitIcon(s.id, loadShortcuts).then((found) => found && replace(found))
}
const refreshing = ref<string | null>(null)
async function refreshIcon(s: Shortcut) {
  refreshing.value = s.id
  error.value = ''
  try {
    const r = await api<{ has_icon: boolean; icon_version: number | null }>(`/shortcuts/${s.id}/icon`, { method: 'POST' })
    replace({ ...s, ...r })
    if (!r.has_icon) error.value = `Aucun logo trouvé sur ${host(s.url)} : les initiales restent affichées.`
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Logo non actualisé.'
  } finally {
    refreshing.value = null
  }
}

// Ajout et modification.
const modal = ref(false)
const edited = ref<Shortcut | null>(null)
const form = ref({ label: '', url: '' })
const saving = ref(false)
const formError = ref('')

function openNew(preset?: { label: string; url: string }) {
  edited.value = null
  form.value = preset ? { ...preset } : { label: '', url: '' }
  formError.value = ''
  modal.value = true
}
function openEdit(s: Shortcut) {
  edited.value = s
  form.value = { label: s.label, url: s.url }
  formError.value = ''
  modal.value = true
}
async function save() {
  saving.value = true
  formError.value = ''
  try {
    if (edited.value) {
      const s = await api<Shortcut>(`/shortcuts/${edited.value.id}`, { method: 'PUT', body: form.value })
      shortcuts.value = shortcuts.value.map((x) => (x.id === s.id ? s : x))
      followIcon(s)
    } else {
      const s = await api<Shortcut>('/shortcuts', { body: form.value })
      shortcuts.value.push(s)
      followIcon(s)
    }
    modal.value = false
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Enregistrement impossible.'
  } finally {
    saving.value = false
  }
}
async function addSuggestion(s: { label: string; url: string }) {
  try {
    const added = await api<Shortcut>('/shortcuts', { body: s })
    shortcuts.value.push(added)
    followIcon(added)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Ajout impossible.'
  }
}
async function remove(s: Shortcut) {
  if (!confirm(`Retirer le raccourci « ${s.label} » ?`)) return
  try {
    await api(`/shortcuts/${s.id}`, { method: 'DELETE' })
    shortcuts.value = shortcuts.value.filter((x) => x.id !== s.id)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Suppression impossible.'
  }
}
async function move(i: number, delta: number) {
  const list = [...shortcuts.value]
  const j = i + delta
  if (j < 0 || j >= list.length) return
  ;[list[i], list[j]] = [list[j]!, list[i]!]
  shortcuts.value = list
  try {
    await api('/shortcuts/order', { body: { ids: list.map((s) => s.id) } })
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Ordre non enregistré.'
  }
}

const vaultLine = computed(() => {
  const v = vault.value
  if (!v) return ''
  if (!v.configured) return 'Pas encore activé sur le serveur.'
  if (!v.initialized) return 'Rangez-y les codes de la banque, des impôts, de la CNPS…'
  if (v.state === 'open') return 'Ouvert dans cette session.'
  return 'Fermé. Il s’ouvre avec votre phrase secrète et votre code PIN.'
})
</script>

<template>
  <section>
    <header class="ws-head rise d1">
      <h1>{{ greeting(currentUser!.full_name) }}</h1>
      <p>{{ today() }} · vos applications et votre coffre-fort, à portée de main</p>
    </header>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>

    <div class="ws-layout">
      <div class="ws-main">
        <section class="card rise d2">
          <div class="card-head">
            <div>
              <h2>Mes applications</h2>
              <p>Ouvrez vos sites en un clic. Ils s’ouvrent dans un nouvel onglet.</p>
            </div>
            <button v-if="shortcuts.length" type="button" class="btn small ghost" :aria-pressed="editing" @click="editing = !editing">
              {{ editing ? 'Terminer' : 'Modifier' }}
            </button>
          </div>

          <p v-if="loading" class="empty">Chargement…</p>
          <div v-else class="apps" :class="{ editing }">
            <template v-for="(s, i) in shortcuts" :key="s.id">
              <div v-if="editing" class="app">
                <AppMark :id="s.id" :label="s.label" :has-icon="s.has_icon" :icon-version="s.icon_version" />
                <b>{{ s.label }}</b>
                <small>{{ host(s.url) }}</small>
                <div class="app-tools">
                  <button type="button" class="icon-btn" :disabled="i === 0" aria-label="Avancer" @click="move(i, -1)"><Icon name="left" :size="16" /></button>
                  <button type="button" class="icon-btn" :disabled="i === shortcuts.length - 1" aria-label="Reculer" @click="move(i, 1)"><Icon name="right" :size="16" /></button>
                  <button type="button" class="icon-btn" aria-label="Modifier" @click="openEdit(s)"><Icon name="pen" :size="16" /></button>
                  <button
                    type="button"
                    class="icon-btn"
                    :class="{ spin: refreshing === s.id }"
                    :disabled="refreshing === s.id"
                    aria-label="Actualiser le logo"
                    title="Actualiser le logo"
                    @click="refreshIcon(s)"
                  >
                    <Icon name="refresh" :size="16" />
                  </button>
                  <button type="button" class="icon-btn danger" aria-label="Retirer" @click="remove(s)"><Icon name="close" :size="16" /></button>
                </div>
              </div>
              <a v-else class="app" :href="s.url" target="_blank" rel="noopener noreferrer">
                <AppMark :id="s.id" :label="s.label" :has-icon="s.has_icon" :icon-version="s.icon_version" />
                <b>{{ s.label }}</b>
                <small>{{ host(s.url) }} <Icon name="external" :size="12" /></small>
              </a>
            </template>
            <button type="button" class="app add" @click="openNew()">
              <span class="mark plus"><Icon name="plus" /></span>
              <b>Ajouter</b>
              <small>un site ou une application</small>
            </button>
          </div>

          <div v-if="!loading && missing.length && shortcuts.length < 6" class="suggest">
            <span>Suggestions :</span>
            <button v-for="s in missing" :key="s.url" type="button" class="chip" @click="addSuggestion(s)"><Icon name="plus" :size="14" /> {{ s.label }}</button>
          </div>
        </section>
      </div>

      <aside class="ws-aside">
        <RouterLink to="/coffre" class="dark vault-card rise d2">
          <span class="vault-icon"><Icon :name="vault?.state === 'open' ? 'unlock' : 'lock'" :size="26" /></span>
          <div>
            <h2>Coffre-fort</h2>
            <p>{{ vaultLine }}</p>
          </div>
          <span class="btn light">{{ vault && !vault.initialized && vault.configured ? 'Créer mon coffre' : 'Ouvrir le coffre' }}</span>
        </RouterLink>

        <div class="aside-title rise d3"><h2>Raccourcis ERP</h2></div>
        <div class="todos rise d3">
          <RouterLink to="/tableau-de-bord" class="todo">
            <span class="sq"><Icon name="home" /></span>
            <div><b>Tableau de bord</b><small>La journée de l’entreprise</small></div>
          </RouterLink>
          <RouterLink to="/rapports" class="todo">
            <span class="sq"><Icon name="chart" /></span>
            <div>
              <b>Rapports d’activité</b>
              <small :class="{ warn: dash?.reports_pending }">{{ dash?.reports_pending ? `${dash.reports_pending} à lire` : 'Rien à lire pour l’instant' }}</small>
            </div>
          </RouterLink>
          <RouterLink to="/documents" class="todo">
            <span class="sq"><Icon name="file" /></span>
            <div><b>Documents</b><small>{{ dash ? `${dash.documents_recent} déposé(s) ces 7 derniers jours` : 'Courriers, contrats, factures' }}</small></div>
          </RouterLink>
        </div>
      </aside>
    </div>

    <Modal :open="modal" :title="edited ? 'Modifier le raccourci' : 'Nouveau raccourci'" @close="modal = false">
      <form class="form" novalidate @submit.prevent="save">
        <label class="field"><span>Nom</span><input v-model="form.label" maxlength="60" placeholder="Banque, e-Impôts, Webmail…" required /></label>
        <label class="field">
          <span>Adresse</span>
          <input v-model="form.url" maxlength="500" inputmode="url" placeholder="https://…" required />
          <small>L’adresse du site, telle qu’elle apparaît dans le navigateur.</small>
        </label>
        <p v-if="formError" class="notice error" role="alert">{{ formError }}</p>
        <div class="form-actions">
          <button type="button" class="btn ghost" @click="modal = false">Annuler</button>
          <button class="btn" :disabled="saving || !form.label.trim() || !form.url.trim()">{{ saving ? 'Enregistrement…' : 'Enregistrer' }}</button>
        </div>
      </form>
    </Modal>
  </section>
</template>

<style scoped>
.apps { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 14px; }
.app {
  position: relative; display: grid; justify-items: start; gap: 4px; padding: 18px; border-radius: 22px; background: var(--frame);
  color: var(--ink); text-decoration: none; border: 0; font: inherit; text-align: left; cursor: pointer; min-width: 0;
  transition: transform .25s var(--ease), box-shadow .25s var(--ease), background .2s;
}
a.app:hover, .app.add:hover { transform: translateY(-3px); box-shadow: 0 16px 34px rgba(2, 31, 53, .08); }
.app b { font-size: 15px; font-weight: 600; margin-top: 10px; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.app small { color: var(--muted); font-size: 12.5px; display: inline-flex; align-items: center; gap: 4px; max-width: 100%; overflow: hidden; white-space: nowrap; }
.mark.plus { width: 48px; height: 48px; border-radius: 15px; display: grid; place-items: center; background: var(--surface); color: var(--ink); box-shadow: inset 0 0 0 1.5px var(--tile-2); }
.app.add { background: transparent; outline: 1.5px dashed var(--tile-2); outline-offset: -1.5px; }
.editing .app { cursor: default; }
.app-tools { display: flex; gap: 2px; margin-top: 8px; flex-wrap: wrap; }
.app-tools .icon-btn { width: 32px; height: 32px; border-radius: 10px; }
.app-tools .icon-btn:disabled { opacity: .3; cursor: default; }
.app-tools .spin:disabled { opacity: 1; }
.app-tools .spin :deep(svg) { animation: turn 1s linear infinite; }
@keyframes turn { to { transform: rotate(360deg); } }
.suggest { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; margin-top: 18px; color: var(--muted); font-size: 14px; }
.chip { display: inline-flex; align-items: center; gap: 6px; border: 0; background: var(--frame); color: var(--ink); border-radius: 999px; padding: 8px 14px; font: inherit; font-size: 13px; cursor: pointer; }
.chip:hover { background: var(--tile); }

.vault-card { text-decoration: none; color: #fff; }
.vault-card:hover { box-shadow: 0 18px 40px rgba(2, 31, 53, .25); }
.vault-icon { width: 56px; height: 56px; border-radius: 18px; background: rgba(255, 255, 255, .1); display: grid; place-items: center; color: var(--gold); }
.vault-card .btn { justify-self: start; }
.form { display: grid; gap: 16px; }
@media (max-width: 960px) {
  .ws-layout { grid-template-columns: 1fr; }
  .ws-head { padding-right: 0; }
}
</style>
