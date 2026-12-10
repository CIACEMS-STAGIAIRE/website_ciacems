<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import PinPad from '../../components/PinPad.vue'
import { fmtSize } from '../../labels'
import { uploadForm } from '../../upload'
import '../app/workspace.css'
import './modules.css'

interface Status {
  configured: boolean
  initialized: boolean
  state: 'locked' | 'pin' | 'open'
  locked_until: string | null
  idle_seconds: number
  item_count: number
}
interface Item {
  id: string
  kind: 'acces' | 'note'
  title: string
  username: string | null
  url: string | null
  notes: string | null
  has_password: boolean
  updated_at: string
  files: VaultFile[]
}
interface VaultFile {
  id: string
  name: string
  mime: string
  size: number
  created_at: string
}
interface VaultEvent {
  kind: string
  ip: string
  user_agent: string
  created_at: string
}

const status = ref<Status | null>(null)
const loadError = ref('')
const busy = ref(false)
const error = ref('')
const notice = ref('')
/** Clé de secours à montrer une seule fois (création, changement de phrase, récupération). */
const recoveryCode = ref('')
const recoveryNoted = ref(false)
const lockedMode = ref<'unlock' | 'recover'>('unlock')
const tab = ref<'items' | 'settings'>('items')
const pinpad = ref<InstanceType<typeof PinPad>>()

const message = (e: unknown, fallback: string) => (e instanceof ApiError ? e.message : fallback)

async function loadStatus() {
  try {
    status.value = await api<Status>('/vault')
    loadError.value = ''
    if (status.value.state === 'open') {
      touch()
      await loadItems()
    }
  } catch (e) {
    loadError.value = message(e, 'Le coffre-fort ne répond pas.')
  }
}

/** Appels au coffre : toute réponse 423 signifie qu'il s'est refermé entre-temps. */
async function vcall<T>(path: string, options: { method?: string; body?: unknown } = {}): Promise<T> {
  try {
    const r = await api<T>(path, options)
    touch()
    return r
  } catch (e) {
    if (e instanceof ApiError && e.status === 423) {
      items.value = []
      revealed.value = {}
      await loadStatus()
      throw new ApiError(423, 'Le coffre s’est verrouillé. Rouvrez-le avec votre code PIN.')
    }
    throw e
  }
}

// ----- Verrouillage automatique (le serveur fait de même de son côté).
const lastActivity = ref(Date.now())
const now = ref(Date.now())
let timer: number | undefined
function touch() {
  lastActivity.value = Date.now()
}
const remaining = computed(() => {
  if (status.value?.state !== 'open') return 0
  return Math.max(0, Math.min(status.value.idle_seconds, Math.ceil(status.value.idle_seconds - (now.value - lastActivity.value) / 1000)))
})
const remainingLabel = computed(() => `${Math.floor(remaining.value / 60)}:${String(remaining.value % 60).padStart(2, '0')}`)

onMounted(() => {
  loadStatus()
  timer = window.setInterval(() => {
    now.value = Date.now()
    if (status.value?.state === 'open' && remaining.value <= 0) lock()
  }, 1000)
})
onBeforeUnmount(() => window.clearInterval(timer))

async function lock() {
  items.value = []
  revealed.value = {}
  await api('/vault/lock', { method: 'POST' }).catch(() => undefined)
  await loadStatus()
}

const lockedUntil = computed(() => {
  const t = status.value?.locked_until
  return t ? new Date(t).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit', timeZone: 'Africa/Abidjan' }) : ''
})

// ----- Création.
const setup = reactive({ passphrase: '', passphrase2: '', pin: '', pin2: '', account_password: '' })
const setupProblem = computed(() => {
  if (setup.passphrase.length < 12) return 'La phrase secrète doit contenir au moins 12 caractères.'
  if (setup.passphrase !== setup.passphrase2) return 'Les deux phrases secrètes ne sont pas identiques.'
  if (!/^\d{6,12}$/.test(setup.pin)) return 'Le code PIN doit contenir de 6 à 12 chiffres.'
  if (setup.pin !== setup.pin2) return 'Les deux codes PIN ne sont pas identiques.'
  if (!setup.account_password) return 'Saisissez le mot de passe de votre compte.'
  return ''
})
async function createVault() {
  error.value = ''
  busy.value = true
  try {
    const r = await api<{ recovery_code: string }>('/vault/setup', {
      body: { passphrase: setup.passphrase, pin: setup.pin, account_password: setup.account_password },
    })
    Object.assign(setup, { passphrase: '', passphrase2: '', pin: '', pin2: '', account_password: '' })
    showRecovery(r.recovery_code)
    await loadStatus()
  } catch (e) {
    error.value = message(e, 'Création impossible.')
  } finally {
    busy.value = false
  }
}

function showRecovery(code: string) {
  recoveryCode.value = code
  recoveryNoted.value = false
}
async function copyText(text: string, what: string) {
  try {
    await navigator.clipboard.writeText(text)
    notice.value = `${what} copié.`
    setTimeout(() => (notice.value = ''), 2500)
  } catch {
    error.value = 'Copie impossible dans ce navigateur. Sélectionnez le texte à la main.'
  }
}

// ----- Ouverture.
const unlockForm = reactive({ passphrase: '', pin: '' })
async function unlock() {
  error.value = ''
  busy.value = true
  try {
    await api('/vault/unlock', { body: { ...unlockForm } })
    Object.assign(unlockForm, { passphrase: '', pin: '' })
    await loadStatus()
  } catch (e) {
    error.value = message(e, 'Ouverture impossible.')
    await loadStatus()
  } finally {
    busy.value = false
  }
}
async function unlockPin(pin: string) {
  error.value = ''
  busy.value = true
  try {
    await api('/vault/unlock-pin', { body: { pin } })
    await loadStatus()
  } catch (e) {
    pinpad.value?.fail()
    error.value = message(e, 'Ouverture impossible.')
    await loadStatus()
  } finally {
    busy.value = false
  }
}

const recover = reactive({ recovery_code: '', new_passphrase: '', new_passphrase2: '', new_pin: '', new_pin2: '' })
const recoverProblem = computed(() => {
  if (recover.recovery_code.replace(/[^0-9a-z]/gi, '').length < 25) return 'La clé de secours compte 25 caractères.'
  if (recover.new_passphrase.length < 12) return 'La nouvelle phrase secrète doit contenir au moins 12 caractères.'
  if (recover.new_passphrase !== recover.new_passphrase2) return 'Les deux phrases secrètes ne sont pas identiques.'
  if (!/^\d{6,12}$/.test(recover.new_pin)) return 'Le code PIN doit contenir de 6 à 12 chiffres.'
  if (recover.new_pin !== recover.new_pin2) return 'Les deux codes PIN ne sont pas identiques.'
  return ''
})
async function doRecover() {
  error.value = ''
  busy.value = true
  try {
    const r = await api<{ recovery_code: string }>('/vault/recover', {
      body: { recovery_code: recover.recovery_code, new_passphrase: recover.new_passphrase, new_pin: recover.new_pin },
    })
    Object.assign(recover, { recovery_code: '', new_passphrase: '', new_passphrase2: '', new_pin: '', new_pin2: '' })
    lockedMode.value = 'unlock'
    showRecovery(r.recovery_code)
    await loadStatus()
  } catch (e) {
    error.value = message(e, 'Récupération impossible.')
    await loadStatus()
  } finally {
    busy.value = false
  }
}

// ----- Contenu.
const items = ref<Item[]>([])
const search = ref('')
const revealed = ref<Record<string, string>>({})
const shown = computed(() => {
  const q = search.value.trim().toLowerCase()
  if (!q) return items.value
  return items.value.filter((i) => [i.title, i.username, i.url, i.notes].some((v) => v?.toLowerCase().includes(q)))
})
async function loadItems() {
  try {
    items.value = (await vcall<{ items: Item[] }>('/vault/items')).items
  } catch (e) {
    error.value = message(e, 'Chargement impossible.')
  }
}
async function secret(i: Item): Promise<string> {
  if (revealed.value[i.id] !== undefined) return revealed.value[i.id]!
  return (await vcall<{ password: string }>(`/vault/items/${i.id}/secret`, { method: 'POST' })).password
}
async function toggleReveal(i: Item) {
  if (revealed.value[i.id] !== undefined) {
    delete revealed.value[i.id]
    return
  }
  try {
    revealed.value[i.id] = await secret(i)
    // Masqué de nouveau au bout de 20 secondes.
    setTimeout(() => delete revealed.value[i.id], 20000)
  } catch (e) {
    error.value = message(e, 'Affichage impossible.')
  }
}
async function copySecret(i: Item) {
  try {
    await copyText(await secret(i), 'Mot de passe')
  } catch (e) {
    error.value = message(e, 'Copie impossible.')
  }
}
function host(url: string) {
  try {
    return new URL(url).host.replace(/^www\./, '')
  } catch {
    return url
  }
}

const modal = ref(false)
const edited = ref<Item | null>(null)
const form = reactive({ kind: 'acces' as Item['kind'], title: '', username: '', password: '', url: '', notes: '' })
const passwordTouched = ref(false)
const showPassword = ref(false)
const formError = ref('')
function openNew() {
  edited.value = null
  Object.assign(form, { kind: 'acces', title: '', username: '', password: '', url: '', notes: '' })
  passwordTouched.value = false
  showPassword.value = false
  formError.value = ''
  modal.value = true
}
function openEdit(i: Item) {
  edited.value = i
  Object.assign(form, { kind: i.kind, title: i.title, username: i.username ?? '', password: '', url: i.url ?? '', notes: i.notes ?? '' })
  passwordTouched.value = false
  showPassword.value = false
  formError.value = ''
  modal.value = true
}
/** Mot de passe aléatoire de 20 caractères, sans les caractères qu'on confond (0/O, 1/l). */
function generate() {
  const chars = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789-_!@#%+=?'
  const out: string[] = []
  const buf = new Uint8Array(1)
  while (out.length < 20) {
    crypto.getRandomValues(buf)
    const b = buf[0]!
    if (b < 256 - (256 % chars.length)) out.push(chars[b % chars.length]!)
  }
  form.password = out.join('')
  passwordTouched.value = true
  showPassword.value = true
}
async function saveItem() {
  formError.value = ''
  busy.value = true
  const body: Record<string, unknown> = { kind: form.kind, title: form.title, username: form.username, url: form.url, notes: form.notes }
  if (!edited.value || passwordTouched.value) body.password = form.kind === 'acces' ? form.password : ''
  try {
    if (edited.value) {
      const it = await vcall<Item>(`/vault/items/${edited.value.id}`, { method: 'PUT', body })
      items.value = items.value.map((x) => (x.id === it.id ? { ...it, files: x.files } : x))
      delete revealed.value[it.id]
    } else {
      items.value = [...items.value, await vcall<Item>('/vault/items', { body })].sort((a, b) => a.title.localeCompare(b.title, 'fr'))
    }
    form.password = ''
    modal.value = false
  } catch (e) {
    formError.value = message(e, 'Enregistrement impossible.')
  } finally {
    busy.value = false
  }
}
// ----- Fichiers joints (chiffrés sur le serveur avec la clé du coffre).
const uploading = ref<Record<string, number>>({})
async function attach(i: Item, input: HTMLInputElement) {
  const f = input.files?.[0]
  input.value = ''
  if (!f) return
  error.value = ''
  const data = new FormData()
  data.append('file', f)
  uploading.value[i.id] = 0
  try {
    const file = await uploadForm<VaultFile>(`/vault/items/${i.id}/files`, data, (p) => (uploading.value[i.id] = p))
    touch()
    i.files = [...i.files, file]
    notice.value = `« ${file.name} » est chiffré et rangé avec « ${i.title} ».`
  } catch (e) {
    if (e instanceof ApiError && e.status === 423) {
      items.value = []
      await loadStatus()
    }
    error.value = message(e, 'Envoi impossible.')
  } finally {
    delete uploading.value[i.id]
  }
}
async function download(f: VaultFile) {
  error.value = ''
  try {
    const res = await fetch(`/api/vault/files/${f.id}`, { credentials: 'same-origin' })
    if (res.status === 423) {
      items.value = []
      await loadStatus()
      throw new ApiError(423, 'Le coffre s’est verrouillé. Rouvrez-le avec votre code PIN.')
    }
    if (!res.ok) throw new ApiError(res.status, 'Téléchargement impossible.')
    const blob = await res.blob()
    touch()
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = f.name
    document.body.appendChild(a)
    a.click()
    a.remove()
    setTimeout(() => URL.revokeObjectURL(url), 10_000)
  } catch (e) {
    error.value = message(e, 'Téléchargement impossible.')
  }
}
async function removeFile(i: Item, f: VaultFile) {
  if (!confirm(`Supprimer définitivement le fichier « ${f.name} » ?`)) return
  try {
    await vcall(`/vault/files/${f.id}`, { method: 'DELETE' })
    i.files = i.files.filter((x) => x.id !== f.id)
  } catch (e) {
    error.value = message(e, 'Suppression impossible.')
  }
}

async function removeItem(i: Item) {
  if (!confirm(`Supprimer définitivement « ${i.title} » du coffre-fort ?`)) return
  try {
    await vcall(`/vault/items/${i.id}`, { method: 'DELETE' })
    items.value = items.value.filter((x) => x.id !== i.id)
  } catch (e) {
    error.value = message(e, 'Suppression impossible.')
  }
}

// ----- Réglages.
const pinForm = reactive({ current_pin: '', new_pin: '', new_pin2: '' })
const phraseForm = reactive({ current_passphrase: '', new_passphrase: '', new_passphrase2: '' })
async function changePin() {
  error.value = ''
  if (pinForm.new_pin !== pinForm.new_pin2) return void (error.value = 'Les deux nouveaux codes PIN ne sont pas identiques.')
  busy.value = true
  try {
    await vcall('/vault/pin', { body: { current_pin: pinForm.current_pin, new_pin: pinForm.new_pin } })
    Object.assign(pinForm, { current_pin: '', new_pin: '', new_pin2: '' })
    notice.value = 'Code PIN modifié.'
  } catch (e) {
    error.value = message(e, 'Modification impossible.')
  } finally {
    busy.value = false
  }
}
async function changePhrase() {
  error.value = ''
  if (phraseForm.new_passphrase !== phraseForm.new_passphrase2) return void (error.value = 'Les deux nouvelles phrases ne sont pas identiques.')
  busy.value = true
  try {
    const r = await vcall<{ recovery_code: string }>('/vault/passphrase', {
      body: { current_passphrase: phraseForm.current_passphrase, new_passphrase: phraseForm.new_passphrase },
    })
    Object.assign(phraseForm, { current_passphrase: '', new_passphrase: '', new_passphrase2: '' })
    showRecovery(r.recovery_code)
  } catch (e) {
    error.value = message(e, 'Modification impossible.')
    await loadStatus()
  } finally {
    busy.value = false
  }
}

const events = ref<VaultEvent[]>([])
async function openSettings() {
  tab.value = 'settings'
  try {
    events.value = (await vcall<{ events: VaultEvent[] }>('/vault/events')).events
  } catch (e) {
    error.value = message(e, 'Journal indisponible.')
  }
}
const eventLabels: Record<string, string> = {
  vault_created: 'Coffre créé',
  vault_opened: 'Coffre ouvert',
  vault_unlock_failed: 'Ouverture refusée',
  vault_pin_failed: 'Code PIN incorrect',
  vault_locked: 'Coffre bloqué après plusieurs erreurs',
  vault_reveal: 'Mot de passe affiché ou copié',
  vault_item_added: 'Élément ajouté',
  vault_item_changed: 'Élément modifié',
  vault_item_deleted: 'Élément supprimé',
  vault_pin_changed: 'Code PIN modifié',
  vault_passphrase_changed: 'Phrase secrète modifiée',
  vault_passphrase_failed: 'Phrase secrète incorrecte',
  vault_recovered: 'Ouvert avec la clé de secours',
  vault_recovery_failed: 'Clé de secours incorrecte',
  vault_account_password_failed: 'Mot de passe du compte incorrect',
  vault_erased: 'Coffre effacé',
}
const warnEvents = new Set(['vault_unlock_failed', 'vault_pin_failed', 'vault_locked', 'vault_passphrase_failed', 'vault_recovery_failed', 'vault_account_password_failed'])
function browser(ua: string) {
  const b = /Edg\//.test(ua) ? 'Edge' : /Firefox\//.test(ua) ? 'Firefox' : /Chrome\//.test(ua) ? 'Chrome' : /Safari\//.test(ua) ? 'Safari' : 'Navigateur'
  const os = /Windows/.test(ua) ? 'Windows' : /Android/.test(ua) ? 'Android' : /iPhone|iPad/.test(ua) ? 'iPhone' : /Mac OS/.test(ua) ? 'Mac' : /Linux/.test(ua) ? 'Linux' : ''
  return os ? `${b} · ${os}` : b
}
const fmtWhen = (iso: string) =>
  new Date(iso).toLocaleString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit', timeZone: 'Africa/Abidjan' })

const resetModal = ref(false)
const resetForm = reactive({ account_password: '', confirm: '' })
async function erase() {
  error.value = ''
  busy.value = true
  try {
    await api('/vault/reset', { body: { ...resetForm } })
    Object.assign(resetForm, { account_password: '', confirm: '' })
    resetModal.value = false
    items.value = []
    tab.value = 'items'
    lockedMode.value = 'unlock'
    notice.value = 'Le coffre-fort a été effacé.'
    await loadStatus()
  } catch (e) {
    error.value = message(e, 'Effacement impossible.')
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Coffre-fort</h1>
        <p>Vos codes d’accès (banque, impôts, CNPS, messageries…), chiffrés. Personne d’autre ne peut les lire, pas même l’administrateur.</p>
      </div>
      <div v-if="status?.state === 'open' && !recoveryCode" class="head-tools">
        <span class="countdown" :class="{ soon: remaining <= 60 }" title="Le coffre se verrouille seul après quelques minutes sans activité">
          <Icon name="clock" :size="16" /> {{ remainingLabel }}
        </span>
        <button type="button" class="btn" @click="lock"><Icon name="lock" :size="18" /> Verrouiller</button>
      </div>
    </header>

    <p v-if="loadError" class="notice error" role="alert">{{ loadError }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <!-- Clé de secours : montrée une seule fois. -->
    <div v-if="recoveryCode" class="stage rise d2">
      <div class="card narrow">
        <span class="big-icon gold"><Icon name="key" :size="28" /></span>
        <h2>Votre clé de secours</h2>
        <p class="lead">
          Si vous oubliez votre phrase secrète, cette clé est le <strong>seul moyen</strong> de récupérer le contenu du coffre.
          Elle ne sera plus jamais affichée.
        </p>
        <output class="code">{{ recoveryCode }}</output>
        <button type="button" class="btn ghost" @click="copyText(recoveryCode, 'Clé de secours')"><Icon name="copy" :size="18" /> Copier la clé</button>
        <p class="hint">Écrivez-la sur papier et rangez-la en lieu sûr (coffre de l’agence, enveloppe scellée). Ne la gardez pas dans vos emails.</p>
        <label class="check"><input v-model="recoveryNoted" type="checkbox" /> J’ai mis ma clé de secours en lieu sûr</label>
        <button type="button" class="btn" :disabled="!recoveryNoted" @click="recoveryCode = ''">Continuer</button>
      </div>
    </div>

    <template v-else-if="status">
      <!-- Serveur sans VAULT_KEY. -->
      <div v-if="!status.configured" class="stage rise d2">
        <div class="card narrow">
          <span class="big-icon"><Icon name="shield" :size="28" /></span>
          <h2>Coffre-fort pas encore activé</h2>
          <p class="lead">L’administrateur doit d’abord définir la clé du serveur (VAULT_KEY). Le coffre sera ensuite disponible ici.</p>
        </div>
      </div>

      <!-- Création. -->
      <div v-else-if="!status.initialized" class="setup rise d2">
        <div class="dark explain">
          <span class="big-icon gold"><Icon name="lock" :size="28" /></span>
          <h2>Créez votre coffre-fort</h2>
          <ul>
            <li><b>Une phrase secrète</b>, au moins 12 caractères et différente de votre mot de passe. Quatre mots au hasard font une bonne phrase.</li>
            <li><b>Un code PIN</b> de 6 chiffres ou plus, pour rouvrir le coffre rapidement pendant la journée.</li>
            <li>Le coffre se verrouille seul après {{ Math.round(status.idle_seconds / 60) }} minutes sans activité.</li>
            <li>Une <b>clé de secours</b> vous sera remise : gardez-la sur papier.</li>
          </ul>
        </div>
        <form class="card form" novalidate @submit.prevent="createVault">
          <label class="field"><span>Phrase secrète</span><input v-model="setup.passphrase" type="password" autocomplete="new-password" maxlength="128" /><small>{{ setup.passphrase.length }} caractère(s) sur 12 minimum</small></label>
          <label class="field"><span>Répétez la phrase secrète</span><input v-model="setup.passphrase2" type="password" autocomplete="new-password" maxlength="128" /></label>
          <div class="two">
            <label class="field"><span>Code PIN</span><input v-model="setup.pin" type="password" inputmode="numeric" autocomplete="off" maxlength="12" /></label>
            <label class="field"><span>Répétez le code PIN</span><input v-model="setup.pin2" type="password" inputmode="numeric" autocomplete="off" maxlength="12" /></label>
          </div>
          <label class="field"><span>Mot de passe de votre compte ERP</span><input v-model="setup.account_password" type="password" autocomplete="current-password" /><small>Pour confirmer que c’est bien vous.</small></label>
          <p v-if="error" class="notice error" role="alert">{{ error }}</p>
          <div class="form-actions">
            <small v-if="setupProblem && (setup.passphrase || setup.pin)" class="muted">{{ setupProblem }}</small>
            <button class="btn" :disabled="busy || !!setupProblem">{{ busy ? 'Création…' : 'Créer mon coffre-fort' }}</button>
          </div>
        </form>
      </div>

      <!-- Le code PIN suffit. -->
      <div v-else-if="status.state === 'pin'" class="stage rise d2">
        <div class="dark pin-card">
          <span class="big-icon gold"><Icon name="lock" :size="28" /></span>
          <h2>Coffre verrouillé</h2>
          <p>Tapez votre code PIN, puis validez.</p>
          <PinPad ref="pinpad" :busy="busy" @submit="unlockPin" />
          <p v-if="error" class="pin-error" role="alert">{{ error }}</p>
        </div>
      </div>

      <!-- Phrase secrète, ou récupération. -->
      <div v-else-if="status.state === 'locked'" class="stage rise d2">
        <form v-if="lockedMode === 'unlock'" class="card narrow form" novalidate @submit.prevent="unlock">
          <span class="big-icon"><Icon name="lock" :size="28" /></span>
          <h2>Ouvrir le coffre-fort</h2>
          <p class="lead">Une fois par session : ensuite, votre code PIN suffit pour le rouvrir.</p>
          <p v-if="lockedUntil" class="notice error" role="alert">Coffre bloqué après plusieurs erreurs, jusqu’à {{ lockedUntil }}.</p>
          <label class="field"><span>Phrase secrète</span><input v-model="unlockForm.passphrase" type="password" autocomplete="current-password" maxlength="128" /></label>
          <label class="field"><span>Code PIN</span><input v-model="unlockForm.pin" type="password" inputmode="numeric" autocomplete="off" maxlength="12" /></label>
          <p v-if="error" class="notice error" role="alert">{{ error }}</p>
          <button class="btn" :disabled="busy || !unlockForm.passphrase || unlockForm.pin.length < 6">{{ busy ? 'Ouverture…' : 'Ouvrir' }}</button>
          <button type="button" class="linkish" @click="(lockedMode = 'recover'), (error = '')">J’ai oublié ma phrase secrète</button>
        </form>

        <form v-else class="card narrow form" novalidate @submit.prevent="doRecover">
          <span class="big-icon gold"><Icon name="key" :size="28" /></span>
          <h2>Utiliser la clé de secours</h2>
          <p class="lead">Saisissez la clé remise à la création du coffre, puis choisissez une nouvelle phrase secrète et un nouveau code PIN.</p>
          <label class="field"><span>Clé de secours</span><input v-model="recover.recovery_code" class="mono" autocomplete="off" spellcheck="false" placeholder="XXXXX-XXXXX-XXXXX-XXXXX-XXXXX" maxlength="40" /></label>
          <label class="field"><span>Nouvelle phrase secrète</span><input v-model="recover.new_passphrase" type="password" autocomplete="new-password" maxlength="128" /></label>
          <label class="field"><span>Répétez-la</span><input v-model="recover.new_passphrase2" type="password" autocomplete="new-password" maxlength="128" /></label>
          <div class="two">
            <label class="field"><span>Nouveau code PIN</span><input v-model="recover.new_pin" type="password" inputmode="numeric" maxlength="12" /></label>
            <label class="field"><span>Répétez-le</span><input v-model="recover.new_pin2" type="password" inputmode="numeric" maxlength="12" /></label>
          </div>
          <p v-if="error" class="notice error" role="alert">{{ error }}</p>
          <small v-else-if="recoverProblem && recover.recovery_code" class="muted">{{ recoverProblem }}</small>
          <button class="btn" :disabled="busy || !!recoverProblem">{{ busy ? 'Récupération…' : 'Récupérer mon coffre' }}</button>
          <div class="split">
            <button type="button" class="linkish" @click="(lockedMode = 'unlock'), (error = '')">Retour</button>
            <button type="button" class="linkish danger-text" @click="resetModal = true">J’ai aussi perdu la clé de secours</button>
          </div>
        </form>
      </div>

      <!-- Coffre ouvert. -->
      <template v-else>
        <div class="toolbar rise d2">
          <div class="pills" role="group" aria-label="Affichage">
            <button type="button" :aria-pressed="tab === 'items'" @click="tab = 'items'">Mes accès</button>
            <button type="button" :aria-pressed="tab === 'settings'" @click="openSettings">Réglages et journal</button>
          </div>
          <div v-if="tab === 'items'" class="filters">
            <label class="field search"><span class="sr">Rechercher</span><input v-model="search" type="search" placeholder="Rechercher un accès…" /></label>
            <button type="button" class="btn" @click="openNew"><Icon name="plus" :size="18" /> Ajouter</button>
          </div>
        </div>

        <p v-if="error" class="notice error" role="alert">{{ error }}</p>

        <div v-if="tab === 'items'" class="rise d3">
          <p v-if="!items.length" class="empty">Votre coffre est vide. Ajoutez vos premiers accès : banque, e-Impôts, CNPS, messagerie…</p>
          <p v-else-if="!shown.length" class="empty">Aucun accès ne correspond à cette recherche.</p>
          <div v-else class="items">
            <article v-for="i in shown" :key="i.id" class="item">
              <span class="kind" :class="i.kind"><Icon :name="i.kind === 'note' ? 'note' : 'key'" /></span>
              <div class="item-main">
                <h3>{{ i.title }}</h3>
                <a v-if="i.url" :href="i.url" target="_blank" rel="noopener noreferrer" class="url">{{ host(i.url) }} <Icon name="external" :size="12" /></a>
                <dl v-if="i.kind === 'acces'">
                  <div v-if="i.username">
                    <dt>Identifiant</dt>
                    <dd>
                      <span class="value">{{ i.username }}</span>
                      <button type="button" class="icon-btn" aria-label="Copier l’identifiant" @click="copyText(i.username, 'Identifiant')"><Icon name="copy" :size="16" /></button>
                    </dd>
                  </div>
                  <div v-if="i.has_password">
                    <dt>Mot de passe</dt>
                    <dd>
                      <span class="value mono">{{ revealed[i.id] ?? '••••••••••••' }}</span>
                      <button type="button" class="icon-btn" :aria-label="revealed[i.id] !== undefined ? 'Masquer' : 'Afficher'" @click="toggleReveal(i)"><Icon :name="revealed[i.id] !== undefined ? 'eyeoff' : 'eye'" :size="16" /></button>
                      <button type="button" class="icon-btn" aria-label="Copier le mot de passe" @click="copySecret(i)"><Icon name="copy" :size="16" /></button>
                    </dd>
                  </div>
                </dl>
                <p v-if="i.notes" class="notes">{{ i.notes }}</p>
                <ul v-if="i.files?.length" class="files">
                  <li v-for="f in i.files" :key="f.id">
                    <Icon name="clip" :size="15" />
                    <button type="button" class="fname" :title="`Télécharger ${f.name}`" @click="download(f)">{{ f.name }}</button>
                    <small>{{ fmtSize(f.size) }}</small>
                    <button type="button" class="icon-btn danger" :aria-label="`Supprimer ${f.name}`" @click="removeFile(i, f)"><Icon name="close" :size="14" /></button>
                  </li>
                </ul>
                <div v-if="uploading[i.id] !== undefined" class="up"><div class="progress"><i :style="{ width: `${uploading[i.id]}%` }" /></div><small>Chiffrement et envoi… {{ uploading[i.id] }} %</small></div>
                <label v-else class="attach">
                  <input type="file" class="sr" @change="attach(i, $event.target as HTMLInputElement)" />
                  <Icon name="clip" :size="15" /> Joindre un fichier
                </label>
              </div>
              <div class="item-tools">
                <button type="button" class="icon-btn" aria-label="Modifier" @click="openEdit(i)"><Icon name="pen" :size="17" /></button>
                <button type="button" class="icon-btn danger" aria-label="Supprimer" @click="removeItem(i)"><Icon name="close" :size="17" /></button>
              </div>
            </article>
          </div>
        </div>

        <div v-else class="settings rise d3">
          <form class="card form" novalidate @submit.prevent="changePin">
            <h2>Code PIN</h2>
            <label class="field"><span>Code PIN actuel</span><input v-model="pinForm.current_pin" type="password" inputmode="numeric" maxlength="12" /></label>
            <div class="two">
              <label class="field"><span>Nouveau code PIN</span><input v-model="pinForm.new_pin" type="password" inputmode="numeric" maxlength="12" /></label>
              <label class="field"><span>Répétez-le</span><input v-model="pinForm.new_pin2" type="password" inputmode="numeric" maxlength="12" /></label>
            </div>
            <button class="btn" :disabled="busy || pinForm.current_pin.length < 6 || pinForm.new_pin.length < 6">Changer le code PIN</button>
          </form>
          <form class="card form" novalidate @submit.prevent="changePhrase">
            <h2>Phrase secrète</h2>
            <label class="field"><span>Phrase secrète actuelle</span><input v-model="phraseForm.current_passphrase" type="password" autocomplete="current-password" maxlength="128" /></label>
            <label class="field"><span>Nouvelle phrase secrète</span><input v-model="phraseForm.new_passphrase" type="password" autocomplete="new-password" maxlength="128" /></label>
            <label class="field"><span>Répétez-la</span><input v-model="phraseForm.new_passphrase2" type="password" autocomplete="new-password" maxlength="128" /><small>Une nouvelle clé de secours vous sera remise ; l’ancienne ne fonctionnera plus.</small></label>
            <button class="btn" :disabled="busy || !phraseForm.current_passphrase || phraseForm.new_passphrase.length < 12">Changer la phrase secrète</button>
          </form>

          <section class="card journal">
            <div class="card-head">
              <div><h2>Journal du coffre</h2><p>Les 40 dernières actions. Une erreur que vous n’avez pas faite doit vous alerter.</p></div>
            </div>
            <div class="table-wrap">
              <table class="data">
                <thead><tr><th>Quand</th><th>Action</th><th>Depuis</th></tr></thead>
                <tbody>
                  <tr v-for="(e, n) in events" :key="n">
                    <td class="when">{{ fmtWhen(e.created_at) }}</td>
                    <td :class="{ 'danger-text': warnEvents.has(e.kind) }">{{ eventLabels[e.kind] ?? e.kind }}</td>
                    <td><small>{{ browser(e.user_agent) }} · {{ e.ip }}</small></td>
                  </tr>
                </tbody>
              </table>
            </div>
          </section>

          <section class="card danger-zone">
            <div>
              <h2>Effacer le coffre-fort</h2>
              <p>Supprime définitivement tout son contenu. À utiliser seulement si la phrase secrète et la clé de secours sont perdues, ou avant de quitter l’entreprise.</p>
            </div>
            <button type="button" class="btn ghost danger-text" @click="resetModal = true">Effacer…</button>
          </section>
        </div>
      </template>
    </template>
    <p v-else-if="!loadError" class="empty">Chargement…</p>

    <Modal :open="modal" :title="edited ? 'Modifier' : 'Ajouter au coffre-fort'" @close="modal = false">
      <form class="form" novalidate @submit.prevent="saveItem">
        <div class="pills" role="group" aria-label="Type">
          <button type="button" :aria-pressed="form.kind === 'acces'" @click="form.kind = 'acces'">Accès à un site</button>
          <button type="button" :aria-pressed="form.kind === 'note'" @click="form.kind = 'note'">Note confidentielle</button>
        </div>
        <label class="field"><span>Nom</span><input v-model="form.title" maxlength="150" :placeholder="form.kind === 'acces' ? 'Banque Atlantique, e-Impôts…' : 'Code de l’alarme, RIB…'" /></label>
        <template v-if="form.kind === 'acces'">
          <label class="field"><span>Adresse du site</span><input v-model="form.url" maxlength="500" inputmode="url" placeholder="https://…" /></label>
          <label class="field"><span>Identifiant</span><input v-model="form.username" maxlength="200" autocomplete="off" /></label>
          <label class="field">
            <span>Mot de passe</span>
            <div class="pw">
              <input v-model="form.password" :type="showPassword ? 'text' : 'password'" maxlength="500" autocomplete="new-password" :placeholder="edited?.has_password && !passwordTouched ? 'Inchangé' : ''" @input="passwordTouched = true" />
              <button type="button" class="icon-btn" :aria-label="showPassword ? 'Masquer' : 'Afficher'" @click="showPassword = !showPassword"><Icon :name="showPassword ? 'eyeoff' : 'eye'" :size="17" /></button>
              <button type="button" class="icon-btn" aria-label="Générer un mot de passe" title="Générer un mot de passe solide" @click="generate"><Icon name="refresh" :size="17" /></button>
            </div>
          </label>
        </template>
        <label class="field"><span>Notes</span><textarea v-model="form.notes" maxlength="4000" rows="3" /></label>
        <p v-if="formError" class="notice error" role="alert">{{ formError }}</p>
        <div class="form-actions">
          <button type="button" class="btn ghost" @click="modal = false">Annuler</button>
          <button class="btn" :disabled="busy || !form.title.trim()">{{ busy ? 'Enregistrement…' : 'Enregistrer' }}</button>
        </div>
      </form>
    </Modal>

    <Modal :open="resetModal" title="Effacer le coffre-fort" @close="resetModal = false">
      <form class="form" novalidate @submit.prevent="erase">
        <p class="notice error">Tout le contenu du coffre sera supprimé définitivement. Personne ne pourra le récupérer.</p>
        <label class="field"><span>Mot de passe de votre compte ERP</span><input v-model="resetForm.account_password" type="password" autocomplete="current-password" /></label>
        <label class="field"><span>Tapez EFFACER pour confirmer</span><input v-model="resetForm.confirm" autocomplete="off" /></label>
        <p v-if="error && resetModal" class="notice error" role="alert">{{ error }}</p>
        <div class="form-actions">
          <button type="button" class="btn ghost" @click="resetModal = false">Annuler</button>
          <button class="btn danger" :disabled="busy || resetForm.confirm !== 'EFFACER' || !resetForm.account_password">Effacer définitivement</button>
        </div>
      </form>
    </Modal>
  </section>
</template>

<style scoped>
.head-tools { display: flex; align-items: center; gap: 12px; }
.countdown { display: inline-flex; align-items: center; gap: 6px; font-size: 14px; color: var(--muted); font-variant-numeric: tabular-nums; background: var(--surface); padding: 10px 14px; border-radius: 999px; }
.countdown.soon { color: #8a5a00; background: #fdf1d4; }

.stage { display: grid; place-items: center; padding: 10px 0 30px; }
.narrow { width: min(520px, 100%); display: grid; gap: 16px; justify-items: stretch; padding: 34px; }
.narrow h2, .pin-card h2, .explain h2 { font-size: 26px; font-weight: 700; letter-spacing: -.03em; }
.lead { color: var(--muted); font-size: 15px; line-height: 1.55; }
.big-icon { width: 60px; height: 60px; border-radius: 20px; background: var(--frame); display: grid; place-items: center; color: var(--night); }
.big-icon.gold { background: #fdf1d4; color: #8a5a00; }
.dark .big-icon.gold { background: rgba(237, 168, 3, .14); color: var(--gold); }

.code {
  display: block; text-align: center; font-family: ui-monospace, 'SF Mono', Menlo, Consolas, monospace; font-size: clamp(17px, 2.2vw, 22px); font-weight: 600;
  letter-spacing: .06em; background: var(--night); color: #fff; border-radius: 18px; padding: 22px 14px; word-break: break-all; user-select: all;
}
.hint { color: var(--muted); font-size: 14px; line-height: 1.55; }
.check { display: flex; gap: 10px; align-items: center; font-size: 15px; font-weight: 500; cursor: pointer; }
.check input { width: 18px; height: 18px; accent-color: var(--night); }

.setup { display: grid; grid-template-columns: minmax(0, .9fr) minmax(0, 1.1fr); gap: 24px; align-items: start; }
.explain ul { display: grid; gap: 14px; padding-left: 0; list-style: none; }
.explain li { color: #c7d6e4; font-size: 15px; line-height: 1.55; padding-left: 22px; position: relative; }
.explain li::before { content: ''; position: absolute; left: 0; top: 9px; width: 8px; height: 8px; border-radius: 50%; background: var(--gold); }
.explain li b { color: #fff; font-weight: 600; }
.form { display: grid; gap: 16px; }
.form h2 { font-size: 21px; font-weight: 650; letter-spacing: -.02em; }
.two { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
.form-actions { align-items: center; }
.muted { color: var(--muted); font-size: 13px; }
.mono, .value.mono { font-family: ui-monospace, 'SF Mono', Menlo, Consolas, monospace; letter-spacing: .03em; }
.split { display: flex; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
.linkish { background: none; border: 0; padding: 0; color: var(--blue); font: inherit; font-size: 14px; cursor: pointer; justify-self: center; }
.linkish:hover { text-decoration: underline; }

.pin-card { width: min(440px, 100%); justify-items: center; text-align: center; padding: 36px 28px; }
.pin-error { color: #ffb4ab; font-size: 14px; line-height: 1.5; max-width: 32ch; }

.items { display: grid; grid-template-columns: repeat(auto-fill, minmax(360px, 1fr)); gap: 16px; }
.item { background: var(--surface); border-radius: 24px; padding: 22px; display: grid; grid-template-columns: auto minmax(0, 1fr) auto; gap: 16px; align-items: start; }
.kind { width: 48px; height: 48px; border-radius: 15px; display: grid; place-items: center; background: var(--night); color: var(--gold); }
.kind.note { background: var(--frame); color: var(--night); }
.item h3 { font-size: 17px; font-weight: 650; letter-spacing: -.01em; overflow-wrap: anywhere; }
.url { display: inline-flex; align-items: center; gap: 4px; color: var(--blue); font-size: 13px; text-decoration: none; margin-top: 2px; }
.url:hover { text-decoration: underline; }
.item dl { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; margin-top: 14px; }
.item dl > div { min-width: 0; }
.item dt { font-size: 12px; color: var(--muted); }
.item dd { display: flex; align-items: center; gap: 2px; min-width: 0; margin: 4px 0 0; }
.value { flex: 1; min-width: 0; font-size: 15px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; background: var(--frame); padding: 8px 12px; border-radius: 12px; margin-right: 4px; }
.item dd .icon-btn { width: 34px; height: 34px; flex: none; }
.notes { margin-top: 12px; font-size: 14px; color: var(--ink); white-space: pre-wrap; line-height: 1.5; background: var(--frame); border-radius: 12px; padding: 10px 12px; overflow-wrap: anywhere; }
.item-tools { display: grid; gap: 4px; }
.files { list-style: none; margin: 14px 0 0; padding: 0; display: grid; gap: 4px; }
.files li { display: flex; align-items: center; gap: 8px; min-width: 0; background: var(--frame); border-radius: 12px; padding: 4px 4px 4px 12px; color: var(--muted); }
.fname { flex: 1; min-width: 0; border: 0; background: transparent; font: inherit; font-size: 14px; color: var(--ink); text-align: left; cursor: pointer; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding: 0; }
.fname:hover { text-decoration: underline; }
.files small { font-size: 12px; flex: none; }
.files .icon-btn { width: 30px; height: 30px; flex: none; }
.attach { display: inline-flex; align-items: center; gap: 6px; margin-top: 12px; font-size: 13.5px; color: var(--muted); cursor: pointer; border-radius: 10px; padding: 6px 10px 6px 8px; margin-left: -8px; }
.attach:hover { color: var(--ink); background: var(--frame); }
.attach:focus-within { outline: 3px solid rgba(44, 133, 198, .35); }
.up { display: grid; gap: 6px; margin-top: 12px; }
.up small { color: var(--muted); font-size: 12.5px; }

.settings { display: grid; grid-template-columns: 1fr 1fr; gap: 24px; align-items: start; }
.journal, .danger-zone { grid-column: 1 / -1; }
.when { white-space: nowrap; font-variant-numeric: tabular-nums; }
.danger-zone { display: flex; justify-content: space-between; align-items: center; gap: 20px; flex-wrap: wrap; }
.danger-zone h2 { font-size: 19px; font-weight: 650; }
.danger-zone p { color: var(--muted); font-size: 14px; margin-top: 4px; max-width: 70ch; line-height: 1.5; }
.btn.danger { background: var(--red); }
.btn.danger:hover:not(:disabled) { background: #a3261c; }

.pw { display: flex; gap: 6px; align-items: center; }
.pw input { flex: 1; min-width: 0; }

.toolbar { display: flex; justify-content: space-between; align-items: center; gap: 14px; flex-wrap: wrap; margin-bottom: 20px; }
.filters { display: flex; gap: 10px; align-items: center; flex-wrap: wrap; }
.filters .field { display: block; }
.search { width: 300px; max-width: 100%; }

@media (max-width: 960px) {
  .setup, .settings { grid-template-columns: 1fr; }
  .two { grid-template-columns: 1fr; }
  .items { grid-template-columns: 1fr; }
}
</style>
