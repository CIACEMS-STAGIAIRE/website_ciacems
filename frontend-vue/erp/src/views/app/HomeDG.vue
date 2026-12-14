<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { api, ApiError, roleLabels } from '../../api'
import { appHost, awaitIcon, type AppShortcut } from '../../appLook'
import AppMark from '../../components/AppMark.vue'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import NotificationBell from '../../components/NotificationBell.vue'
import PinPad from '../../components/PinPad.vue'
import SignDialog from '../../components/SignDialog.vue'
import TodayAgenda from '../../components/TodayAgenda.vue'
import { fmtDate } from '../../labels'
import { currentUser, signOut } from '../../session'
import type { SignatureRequest } from '../../types'
import { greeting, today } from './greeting'
import './workspace.css'

// Accueil du DG et du directeur technique : la journée en quatre chiffres, les
// applications du quotidien, les documents à signer et le coffre-fort.

interface Dashboard {
  staff_total: number
  present_today: number
  projects_active: number
  projects_at_risk: number
  clients_active: number
  clients_with_projects: number
  to_sign: number
  leaves_to_decide: number
  on_leave_today: number
}
type Shortcut = AppShortcut
interface VaultStatus {
  configured: boolean
  initialized: boolean
  state: 'locked' | 'pin' | 'open'
  locked_until: string | null
  idle_seconds: number
  item_count: number
}

// Page sans menu latéral : le compte (sécurité, déconnexion) est dans le menu de l'avatar.
const router = useRouter()
const user = computed(() => currentUser.value!)
const initials = computed(() => user.value.full_name.split(/\s+/).filter(Boolean).slice(0, 2).map((w) => w[0]!.toUpperCase()).join(''))
const menuOpen = ref(false)
const menuRef = ref<HTMLElement>()
function onDoc(e: MouseEvent) {
  if (menuOpen.value && menuRef.value && !menuRef.value.contains(e.target as Node)) menuOpen.value = false
}
async function logout() {
  await signOut().catch(() => {})
  await router.replace('/connexion')
}

const dash = ref<Dashboard | null>(null)
const shortcuts = ref<Shortcut[]>([])
const toSign = ref<SignatureRequest[]>([])
const vault = ref<VaultStatus | null>(null)
const loading = ref(true)
const notice = ref('')

async function loadVault() {
  vault.value = await api<VaultStatus>('/vault').catch(() => null)
}
async function loadToSign() {
  toSign.value = (await api<{ requests: SignatureRequest[] }>('/signatures?vue=a_signer&status=en_attente').catch(() => ({ requests: [] }))).requests
}

let poll: number | undefined
onMounted(async () => {
  document.addEventListener('click', onDoc)
  const [d, s] = await Promise.all([
    api<Dashboard>('/dashboard').catch(() => null),
    api<{ shortcuts: Shortcut[] }>('/shortcuts').catch(() => ({ shortcuts: [] })),
    loadVault(),
    loadToSign(),
  ])
  dash.value = d
  shortcuts.value = s.shortcuts
  loading.value = false
  // Le coffre se referme seul : l'état affiché suit.
  poll = window.setInterval(() => {
    if (vault.value?.state === 'open') loadVault()
  }, 30_000)
})
onBeforeUnmount(() => {
  clearInterval(poll)
  document.removeEventListener('click', onDoc)
})

const waiting = computed(() => toSign.value.length)
const kpis = computed(() => {
  const d = dash.value
  const n = (v?: number) => (d ? String(v ?? 0) : '…')
  const rate = d && d.staff_total ? Math.round((d.present_today / d.staff_total) * 100) : 0
  return [
    { label: 'Projets en cours', value: n(d?.projects_active), sub: d ? (d.projects_at_risk ? `${d.projects_at_risk} à risque` : 'Aucun en retard') : '', warn: !!d?.projects_at_risk, to: '/projets' },
    { label: 'Présents aujourd’hui', value: d ? `${d.present_today} / ${d.staff_total}` : '…', sub: d ? `${rate} % de l’équipe` : '', to: '/pointages' },
    { label: 'Clients actifs', value: n(d?.clients_active), sub: d ? `${d.clients_with_projects} avec un projet en cours` : '', to: '/clients' },
    { label: 'À signer', value: String(waiting.value), sub: 'Parapheur', warn: waiting.value > 0, to: '/parapheur' },
  ]
})

// Raccourcis : ajout rapide (le réglage complet est sur « Mes applications »).
const addOpen = ref(false)
const form = ref({ label: '', url: '' })
const saving = ref(false)
const formError = ref('')
function openAdd() {
  form.value = { label: '', url: '' }
  formError.value = ''
  addOpen.value = true
}
async function addShortcut() {
  saving.value = true
  formError.value = ''
  try {
    const s = await api<Shortcut>('/shortcuts', { body: form.value })
    shortcuts.value.push(s)
    addOpen.value = false
    // Le logo est cherché par le serveur en arrière-plan.
    void awaitIcon(s.id, () => api<{ shortcuts: Shortcut[] }>('/shortcuts').then((r) => r.shortcuts)).then((found) => {
      if (found) shortcuts.value = shortcuts.value.map((x) => (x.id === found.id ? found : x))
    })
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Enregistrement impossible.'
  } finally {
    saving.value = false
  }
}

// Parapheur.
const signing = ref<SignatureRequest[]>([])
function onSigned(done: SignatureRequest[]) {
  signing.value = []
  const ids = new Set(done.map((r) => r.id))
  toSign.value = toSign.value.filter((r) => !ids.has(r.id))
  notice.value = done.length > 1 ? `${done.length} documents signés et classés dans Documents.` : `« ${done[0]?.title} » est signé et classé dans Documents.`
}
function detail(r: SignatureRequest) {
  const parts = [r.requester_name ? `De ${r.requester_name}` : '', `${r.pages} page${r.pages > 1 ? 's' : ''}`]
  if (r.due_date) parts.push(`avant le ${fmtDate(r.due_date)}`)
  return parts.filter(Boolean).join(' · ')
}

// Coffre-fort : le code PIN suffit tant que la session est ouverte.
const pinpad = ref<InstanceType<typeof PinPad>>()
const pinBusy = ref(false)
const pinError = ref('')
async function unlock(pin: string) {
  pinBusy.value = true
  pinError.value = ''
  try {
    await api('/vault/unlock-pin', { body: { pin } })
    await loadVault()
  } catch (e) {
    pinpad.value?.fail()
    pinError.value = e instanceof ApiError ? e.message : 'Code refusé.'
    if (e instanceof ApiError && e.status === 423) await loadVault()
  } finally {
    pinBusy.value = false
  }
}
async function lockVault() {
  await api('/vault/lock', { method: 'POST' }).catch(() => null)
  await loadVault()
}
const idleMinutes = computed(() => Math.round((vault.value?.idle_seconds ?? 300) / 60))
</script>

<template>
  <div class="page">
  <section class="home">
    <header class="head rise d1">
      <img src="/logo-mark.png" alt="CIACEMS" class="logo" width="40" height="26" />
      <div class="hello">
        <h1>{{ greeting(currentUser!.full_name) }}</h1>
        <p>
          {{ today() }}
          <template v-if="waiting"> · <strong>{{ waiting }} document{{ waiting > 1 ? 's' : '' }}</strong> {{ waiting > 1 ? 'attendent' : 'attend' }} votre signature</template>
          <template v-else-if="!loading"> · aucun document n’attend votre signature</template>
        </p>
        <RouterLink v-if="dash?.leaves_to_decide" to="/conges/demandes" class="leave-link">
          <Icon name="calendar" :size="16" /> {{ dash.leaves_to_decide }} congé{{ dash.leaves_to_decide > 1 ? 's' : '' }} à traiter <Icon name="right" :size="14" />
        </RouterLink>
      </div>
      <div class="head-tools">
        <RouterLink to="/tableau-de-bord" class="btn dash-btn">Tableau de bord de l’entreprise <Icon name="right" :size="18" /></RouterLink>
        <NotificationBell />
        <div ref="menuRef" class="who">
          <button class="who-btn" type="button" :aria-expanded="menuOpen" aria-haspopup="menu" :aria-label="`Compte de ${user.full_name}`" @click="menuOpen = !menuOpen">
            <span class="avatar">{{ initials }}</span>
          </button>
          <Transition name="pop">
            <div v-if="menuOpen" class="menu" role="menu">
              <div class="menu-head"><b>{{ user.full_name }}</b><small>{{ roleLabels[user.role] }} · {{ user.email }}</small></div>
              <RouterLink to="/tableau-de-bord" role="menuitem"><Icon name="chart" :size="18" /> Tableau de bord de l’entreprise</RouterLink>
              <RouterLink to="/mon-compte" role="menuitem"><Icon name="lock" :size="18" /> Mot de passe et sécurité</RouterLink>
              <button type="button" role="menuitem" @click="logout"><Icon name="logout" :size="18" /> Se déconnecter</button>
            </div>
          </Transition>
        </div>
      </div>
    </header>
    <RouterLink to="/tableau-de-bord" class="btn mobile-dash">Tableau de bord de l’entreprise <Icon name="right" :size="18" /></RouterLink>

    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <div class="stats rise d2">
      <RouterLink v-for="k in kpis" :key="k.label" :to="k.to" class="stat">
        <span class="s-label">{{ k.label }}</span>
        <strong>{{ k.value }}</strong>
        <small :class="{ warn: k.warn }">{{ k.sub }}</small>
      </RouterLink>
    </div>

    <div class="layout">
      <div class="main">
        <section class="rise d3">
          <div class="sec-head">
            <h2>Mes applications</h2>
            <div class="sec-tools">
              <RouterLink v-if="shortcuts.length" to="/espace" class="link">Organiser</RouterLink>
              <button type="button" class="add" @click="openAdd"><Icon name="plus" :size="14" /> Ajouter un raccourci</button>
            </div>
          </div>
          <div v-if="!loading && !shortcuts.length" class="empty">
            Ajoutez ici les sites que vous ouvrez tous les jours : banque en ligne, e-Impôts, CNPS, messagerie…
          </div>
          <div v-else class="apps">
            <a v-for="s in shortcuts" :key="s.id" class="app" :href="s.url" target="_blank" rel="noopener noreferrer" :title="s.url">
              <AppMark :id="s.id" :label="s.label" :has-icon="s.has_icon" :icon-version="s.icon_version" />
              <b>{{ s.label }}</b>
              <small>{{ appHost(s.url) }}</small>
            </a>
          </div>
        </section>

        <TodayAgenda class="rise d4" title="Mon agenda aujourd’hui" />

        <section class="card sign-card rise d4">
          <div class="sec-head">
            <h2>Parapheur — à signer</h2>
            <RouterLink to="/parapheur" class="link">Ouvrir le parapheur</RouterLink>
          </div>
          <p v-if="!loading && !toSign.length" class="calm"><Icon name="tick" :size="18" /> Rien à signer pour l’instant.</p>
          <ul v-else class="docs">
            <li v-for="r in toSign.slice(0, 6)" :key="r.id">
              <span class="pdf">PDF</span>
              <a :href="`/api/signatures/${r.id}/file`" target="_blank" rel="noopener" class="doc">
                <b>{{ r.title }} <span v-if="r.urgent" class="status danger">Urgent</span></b>
                <small>{{ detail(r) }}</small>
              </a>
              <button type="button" class="btn small" @click="signing = [r]">Signer</button>
            </li>
          </ul>
          <div v-if="toSign.length > 1" class="sign-all">
            <small v-if="toSign.length > 6">et {{ toSign.length - 6 }} autre(s) dans le parapheur</small>
            <button type="button" class="btn small ghost" @click="signing = toSign.slice(0, 30)">Tout signer ({{ Math.min(toSign.length, 30) }})</button>
          </div>
        </section>
      </div>

      <aside class="vault rise d3">
        <div class="v-head">
          <div>
            <h2>Coffre-fort</h2>
            <p>Mes accès et mots de passe</p>
          </div>
          <RouterLink to="/coffre" class="v-icon" aria-label="Ouvrir le coffre-fort"><Icon :name="vault?.state === 'open' ? 'unlock' : 'lock'" :size="20" /></RouterLink>
        </div>

        <template v-if="!vault"><p class="v-text">Chargement…</p></template>
        <template v-else-if="!vault.configured">
          <p class="v-text">Le coffre-fort n’est pas encore activé sur le serveur.</p>
        </template>
        <template v-else-if="!vault.initialized">
          <p class="v-text">Rangez-y les codes de la banque, des impôts, de la CNPS… chiffrés, lisibles par vous seul.</p>
          <RouterLink to="/coffre" class="btn light">Créer mon coffre-fort</RouterLink>
        </template>
        <template v-else-if="vault.locked_until">
          <p class="v-text">Trop d’essais : le coffre est bloqué jusqu’à {{ new Date(vault.locked_until).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit', timeZone: 'Africa/Abidjan' }) }}.</p>
        </template>
        <template v-else-if="vault.state === 'open'">
          <div class="v-open">
            <span class="v-badge"><Icon name="unlock" :size="18" /> Ouvert</span>
            <p class="v-text">{{ vault.item_count }} élément{{ vault.item_count > 1 ? 's' : '' }} · se referme après {{ idleMinutes }} min sans activité.</p>
          </div>
          <div class="v-actions">
            <RouterLink to="/coffre" class="btn light">Voir mes accès</RouterLink>
            <button type="button" class="btn dark-ghost" @click="lockVault"><Icon name="lock" :size="16" /> Fermer</button>
          </div>
        </template>
        <template v-else-if="vault.state === 'pin'">
          <p class="v-label">Saisissez votre code PIN</p>
          <PinPad ref="pinpad" :busy="pinBusy" @submit="unlock" />
          <p v-if="pinError" class="v-error" role="alert">{{ pinError }}</p>
          <p class="v-foot">Verrouillage automatique après {{ idleMinutes }} min sans activité</p>
        </template>
        <template v-else>
          <p class="v-text">Fermé. Ouvrez-le une fois avec votre phrase secrète ; ensuite, votre code PIN suffit pendant la session.</p>
          <RouterLink to="/coffre" class="btn light">Ouvrir le coffre</RouterLink>
        </template>
      </aside>
    </div>

    <SignDialog :requests="signing" @close="signing = []" @signed="onSigned" />

    <Modal :open="addOpen" title="Nouveau raccourci" @close="addOpen = false">
      <form class="form" novalidate @submit.prevent="addShortcut">
        <label class="field"><span>Nom</span><input v-model="form.label" maxlength="60" placeholder="Banque en ligne, e-Impôts, Webmail…" required /></label>
        <label class="field">
          <span>Adresse</span>
          <input v-model="form.url" maxlength="500" inputmode="url" placeholder="https://…" required />
          <small>L’adresse du site, telle qu’elle apparaît dans le navigateur.</small>
        </label>
        <p v-if="formError" class="notice error" role="alert">{{ formError }}</p>
        <div class="form-actions">
          <button type="button" class="btn ghost" @click="addOpen = false">Annuler</button>
          <button class="btn" :disabled="saving || !form.label.trim() || !form.url.trim()">{{ saving ? 'Enregistrement…' : 'Ajouter' }}</button>
        </div>
      </form>
    </Modal>
  </section>
  </div>
</template>

<style scoped>
.page { min-height: 100dvh; background: var(--frame); }
.home {
  min-height: 100dvh; background: var(--frame);
  padding: 36px 40px 40px; display: grid; gap: 26px; align-content: start;
}
.head { display: flex; align-items: flex-start; gap: 18px; position: relative; z-index: 30; }
.logo { flex: none; width: 52px; height: 52px; object-fit: contain; padding: 12px 8px; border-radius: 16px; background: var(--night); }
.hello { flex: 1; min-width: 0; }
.head-tools { display: flex; align-items: center; gap: 14px; flex: none; }
.mobile-dash { display: none !important; }
.who { position: relative; }
.who-btn { background: none; border: 0; padding: 0; cursor: pointer; display: block; border-radius: 50%; }
.avatar {
  width: 48px; height: 48px; border-radius: 50%; background: var(--blue); color: #fff; display: grid; place-items: center;
  font-weight: 600; font-size: 15px; box-shadow: 0 0 0 2px rgba(237, 168, 3, .9);
}
.menu {
  position: absolute; right: 0; top: calc(100% + 10px); width: 300px; background: #fff; border-radius: 20px; padding: 8px;
  box-shadow: 0 20px 50px rgba(2, 31, 53, .16); display: grid; z-index: 20;
}
.menu-head { padding: 12px 12px 14px; border-bottom: 1px solid var(--line); margin-bottom: 6px; }
.menu-head b { display: block; font-size: 15px; }
.menu-head small { color: var(--muted); font-size: 13px; }
.menu a, .menu button {
  display: flex; align-items: center; gap: 12px; padding: 12px; border-radius: 12px; border: 0; background: none; color: var(--ink);
  text-decoration: none; font: inherit; font-size: 14px; font-weight: 500; cursor: pointer; text-align: left;
}
.menu a:hover, .menu button:hover { background: var(--frame); }
.pop-enter-active, .pop-leave-active { transition: opacity .18s, transform .18s var(--ease); transform-origin: top right; }
.pop-enter-from, .pop-leave-to { opacity: 0; transform: scale(.96) translateY(-4px); }
.head h1 { font-size: clamp(28px, 3vw, 40px); font-weight: 700; letter-spacing: -.04em; line-height: 1.05; }
.head p { color: var(--muted); font-size: 15px; margin-top: 8px; }
.head p::first-letter { text-transform: uppercase; }
.leave-link { display: inline-flex; align-items: center; gap: 6px; margin-top: 8px; padding: 6px 12px; border-radius: 999px; background: #fdf1d4; color: #8a5a00; font-size: 14px; font-weight: 600; text-decoration: none; }
.leave-link:hover { background: #fbe6b3; }
.head p strong { color: var(--ink); font-weight: 650; }
.btn.dash-btn, .btn.mobile-dash { display: inline-flex; align-items: center; gap: 10px; flex: none; text-decoration: none; }

.stats { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 16px; }
.stat {
  display: grid; gap: 6px; background: var(--tile); border-radius: 24px; padding: 20px 22px; text-decoration: none; color: var(--ink);
  transition: transform .25s var(--ease), box-shadow .25s;
}
.stat:hover { transform: translateY(-3px); box-shadow: 0 16px 34px rgba(2, 31, 53, .08); }
.s-label { font-size: 14px; color: var(--muted); }
.stat strong { font-size: 32px; font-weight: 700; letter-spacing: -.035em; line-height: 1.1; font-variant-numeric: tabular-nums; }
.stat small { font-size: 13px; color: var(--muted); }
.stat small.warn { color: #b45309; font-weight: 500; }

.layout { display: grid; grid-template-columns: minmax(0, 1fr) 390px; gap: 26px; align-items: start; }
.main { display: grid; gap: 26px; min-width: 0; }
.sec-head { display: flex; justify-content: space-between; align-items: center; gap: 8px 12px; flex-wrap: wrap; margin-bottom: 16px; }
.sec-head .link, .add { white-space: nowrap; }
.sec-head h2 { font-size: 20px; font-weight: 650; letter-spacing: -.02em; }
.sec-tools { display: flex; align-items: center; gap: 14px; }
.link { color: var(--muted); font-size: 13.5px; text-decoration: none; }
.link:hover { color: var(--ink); text-decoration: underline; }
.add {
  display: inline-flex; align-items: center; gap: 6px; border: 0; background: transparent; color: var(--muted); font: inherit; font-size: 13.5px;
  padding: 9px 14px; border-radius: 12px; outline: 1.5px dashed var(--tile-2); outline-offset: -1.5px; cursor: pointer;
}
.add:hover { color: var(--ink); background: var(--surface); }

.apps { display: grid; grid-template-columns: repeat(auto-fill, minmax(132px, 1fr)); gap: 14px; }
.app {
  display: grid; justify-items: center; align-content: start; gap: 4px; padding: 20px 12px 18px; background: var(--surface); border-radius: 22px;
  text-decoration: none; color: var(--ink); text-align: center; min-width: 0; transition: transform .25s var(--ease), box-shadow .25s;
}
.app:hover { transform: translateY(-3px); box-shadow: 0 16px 34px rgba(2, 31, 53, .08); }
.mark { width: 52px; height: 52px; border-radius: 16px; display: grid; place-items: center; font-weight: 700; font-size: 16px; letter-spacing: .02em; margin-bottom: 8px; }
.app b { font-size: 14.5px; font-weight: 600; line-height: 1.25; max-width: 100%; overflow-wrap: anywhere; }
.app small { color: var(--muted); font-size: 12.5px; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

.sign-card { padding: 22px 22px 14px; }
.sign-card .sec-head { margin-bottom: 4px; }
.docs { list-style: none; margin: 0; padding: 0; }
.docs li { display: flex; align-items: center; gap: 14px; padding: 14px 0; border-top: 1px solid var(--line); }
.pdf { flex: none; width: 40px; height: 40px; border-radius: 11px; background: var(--frame); display: grid; place-items: center; font-size: 10px; font-weight: 700; color: var(--muted); }
.doc { flex: 1; min-width: 0; text-decoration: none; color: var(--ink); }
.doc b { display: flex; align-items: center; gap: 8px; font-size: 15px; font-weight: 550; }
.doc:hover b { text-decoration: underline; }
.doc small { color: var(--muted); font-size: 13px; }
.sign-all { display: flex; justify-content: flex-end; align-items: center; gap: 14px; padding: 10px 0 6px; border-top: 1px solid var(--line); color: var(--muted); }
.calm { display: flex; align-items: center; gap: 8px; color: var(--muted); font-size: 14px; padding: 12px 0 10px; }

.vault { background: #0d1117; color: #fff; border-radius: 30px; padding: 26px; display: grid; gap: 22px; position: sticky; top: 24px; }
.v-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 12px; }
.v-head h2 { font-size: 22px; font-weight: 650; letter-spacing: -.02em; }
.v-head p { color: #a3adbb; font-size: 14px; margin-top: 4px; }
.v-icon { width: 44px; height: 44px; border-radius: 14px; background: rgba(255, 255, 255, .1); display: grid; place-items: center; color: var(--gold); }
.v-icon:hover { background: rgba(255, 255, 255, .16); }
.v-label { text-align: center; color: #d5dbe3; font-size: 15px; margin-bottom: -6px; }
.v-text { color: #b6c0cc; font-size: 14.5px; line-height: 1.55; }
.v-foot { text-align: center; color: #8a95a3; font-size: 12.5px; }
.v-error { text-align: center; color: #ffb4a8; font-size: 13.5px; margin-top: -8px; }
.v-open { display: grid; gap: 10px; }
.v-badge { justify-self: start; display: inline-flex; align-items: center; gap: 6px; color: #7ee2a8; background: rgba(126, 226, 168, .12); padding: 6px 12px; border-radius: 999px; font-size: 13px; font-weight: 600; }
.v-actions { display: flex; gap: 10px; flex-wrap: wrap; }
.vault .btn { text-decoration: none; justify-self: start; }
.btn.dark-ghost { background: transparent; color: #fff; box-shadow: inset 0 0 0 1.5px rgba(255, 255, 255, .2); display: inline-flex; align-items: center; gap: 8px; }
.btn.dark-ghost:hover:not(:disabled) { background: rgba(255, 255, 255, .08); box-shadow: inset 0 0 0 1.5px rgba(255, 255, 255, .3); }
.vault :deep(.pinpad .keys button) { background: #1c2330; }
.vault :deep(.pinpad .keys button:hover:not(:disabled)) { background: #273041; }

.empty { color: var(--muted); font-size: 14px; line-height: 1.6; background: var(--surface); border-radius: 20px; padding: 18px; }
.form { display: grid; gap: 16px; }

@media (max-width: 1240px) {
  .layout { grid-template-columns: 1fr; }
  .vault { position: static; max-width: 520px; }
}
@media (max-width: 860px) {
  .page { padding: 0; }
  .home { border-radius: 0; padding: 20px 16px 28px; min-height: 100dvh; gap: 20px; }
  .stats { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .head { flex-wrap: wrap; }
  .head-tools { margin-left: auto; }
  .hello { order: 3; flex-basis: 100%; }
  .dash-btn { display: none !important; }
  .mobile-dash { display: inline-flex !important; justify-self: start; }
}
@media (max-width: 520px) {
  .stat strong { font-size: 26px; }
  .apps { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .docs li { flex-wrap: wrap; }
  .docs li .btn { margin-left: 54px; }
}
</style>
