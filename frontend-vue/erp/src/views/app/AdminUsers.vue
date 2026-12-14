<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { api, ApiError, roleLabels, type Role } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import { contracts, nullify } from '../../labels'
import { currentUser } from '../../session'
import './workspace.css'

interface Account {
  id: string
  email: string
  full_name: string
  role: Role
  is_active: boolean
  has_password: boolean
  locked_until: string | null
  last_login_at: string | null
}

const accounts = ref<Account[]>([])
const loading = ref(true)
const feedback = ref<{ kind: 'ok' | 'error'; text: string } | null>(null)
const form = ref({ full_name: '', email: '', role: 'employe' as Role })
const creating = ref(false)
const roles = Object.keys(roleLabels) as Role[]

function fail(e: unknown) {
  feedback.value = { kind: 'error', text: e instanceof ApiError ? e.message : 'Une erreur est survenue.' }
}

async function load() {
  try {
    accounts.value = (await api<{ users: Account[] }>('/admin/users')).users
  } catch (e) {
    fail(e)
  } finally {
    loading.value = false
  }
}
onMounted(load)

async function create() {
  creating.value = true
  feedback.value = null
  try {
    await api('/admin/users', { body: form.value })
    feedback.value = { kind: 'ok', text: `Compte créé. ${form.value.email} a reçu un lien pour choisir son mot de passe.` }
    form.value = { full_name: '', email: '', role: 'employe' }
    await load()
  } catch (e) {
    fail(e)
  } finally {
    creating.value = false
  }
}

async function act(a: Account, action: 'invite' | 'disable' | 'enable' | 'unlock') {
  if (action === 'disable' && !confirm(`Désactiver le compte de ${a.full_name} ? Ses sessions seront fermées immédiatement.`)) return
  feedback.value = null
  try {
    await api(`/admin/users/${a.id}/${action}`, { method: 'POST' })
    const done = {
      invite: `Lien envoyé à ${a.email}.`,
      disable: `Compte de ${a.full_name} désactivé.`,
      enable: `Compte de ${a.full_name} réactivé.`,
      unlock: `Compte de ${a.full_name} déverrouillé.`,
    }
    feedback.value = { kind: 'ok', text: done[action] }
    await load()
  } catch (e) {
    fail(e)
  }
}

// Modifier : tout sauf le mot de passe (fiche complète, e-mail compris).
interface Staff {
  id: string
  full_name: string
  email: string
  role: Role
  job_title: string | null
  department: string | null
  phone: string | null
  contract: string | null
  start_date: string | null
  end_date: string | null
  initials: string | null
}
const editing = ref<Account | null>(null)
const editForm = ref({ full_name: '', email: '', role: 'employe' as Role, job_title: '', department: '', phone: '', contract: '', start_date: '', end_date: '', initials: '' })
const editError = ref('')
const saving = ref(false)
async function edit(a: Account) {
  feedback.value = null
  try {
    const s = (await api<{ staff: Staff[] }>('/staff')).staff.find((x) => x.id === a.id)
    editForm.value = {
      full_name: a.full_name, email: a.email, role: a.role, job_title: s?.job_title ?? '', department: s?.department ?? '',
      phone: s?.phone ?? '', contract: s?.contract ?? '', start_date: s?.start_date ?? '', end_date: s?.end_date ?? '', initials: s?.initials ?? '',
    }
    editError.value = ''
    editing.value = a
  } catch (e) {
    fail(e)
  }
}
async function saveEdit() {
  const a = editing.value!
  const emailChanged = editForm.value.email.toLowerCase() !== a.email.toLowerCase()
  const self = a.id === currentUser.value!.id
  const warning = self
    ? 'Vous serez déconnecté et devrez vous reconnecter avec la nouvelle adresse. Continuer ?'
    : `Les sessions ouvertes de ${a.full_name} seront fermées. Continuer ?`
  if ((emailChanged || editForm.value.role !== a.role) && !confirm(warning)) return
  saving.value = true
  editError.value = ''
  try {
    await api(`/staff/${a.id}`, { method: 'PUT', body: nullify(editForm.value) })
    feedback.value = {
      kind: 'ok',
      text: emailChanged
        ? 'Compte mis à jour. Sessions fermées ; une nouvelle invitation est partie si la personne n’avait pas encore de mot de passe.'
        : 'Compte mis à jour.',
    }
    editing.value = null
    await load()
  } catch (e) {
    editError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    saving.value = false
  }
}

// Supprimer définitivement : seulement un compte sans trace à conserver.
const removing = ref<Account | null>(null)
const traces = ref<{ label: string; count: number }[] | null>(null)
const removeForm = ref({ full_name: '', password: '' })
const removeError = ref('')
const deleting = ref(false)
const nameMatches = computed(() => !!removing.value && removeForm.value.full_name.trim() === removing.value.full_name.trim())
async function askRemove(a: Account) {
  feedback.value = null
  removing.value = a
  traces.value = null
  removeForm.value = { full_name: '', password: '' }
  removeError.value = ''
  try {
    traces.value = (await api<{ traces: { label: string; count: number }[] }>(`/admin/users/${a.id}/traces`)).traces
  } catch (e) {
    removeError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  }
}
async function remove() {
  const a = removing.value!
  deleting.value = true
  removeError.value = ''
  try {
    await api(`/admin/users/${a.id}`, { method: 'DELETE', body: removeForm.value })
    feedback.value = { kind: 'ok', text: `Compte de ${a.full_name} supprimé définitivement.` }
    removing.value = null
    await load()
  } catch (e) {
    removeError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    deleting.value = false
    removeForm.value.password = ''
  }
}
async function disableInstead() {
  const a = removing.value!
  removing.value = null
  await act(a, 'disable')
}

function status(a: Account): [string, string] {
  if (!a.is_active) return ['Désactivé', 'off']
  if (a.locked_until) return [`Verrouillé jusqu'à ${new Date(a.locked_until).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' })}`, 'warn']
  if (!a.has_password) return ['Invitation en attente', 'next']
  return ['Actif', 'ok']
}

const lastSeen = (d: string | null) =>
  d ? new Date(d).toLocaleString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' }) : 'Jamais'
</script>

<template>
  <section>
    <header class="ws-head rise d1">
      <h1>Comptes</h1>
      <p>Vous seul créez les comptes. La personne reçoit un lien valable 72 heures pour choisir son mot de passe.</p>
    </header>

    <form class="create rise d2" novalidate @submit.prevent="create">
      <div class="create-title"><span class="sq"><Icon name="plus" /></span><div><b>Nouveau compte</b><small>Une invitation part aussitôt par email</small></div></div>
      <label class="field">
        <span>Nom complet</span>
        <input v-model.trim="form.full_name" required autocomplete="off" />
      </label>
      <label class="field">
        <span>Adresse email</span>
        <input v-model.trim="form.email" type="email" required autocomplete="off" />
      </label>
      <label class="field">
        <span>Rôle</span>
        <select v-model="form.role">
          <option v-for="r in roles" :key="r" :value="r">{{ roleLabels[r] }}</option>
        </select>
      </label>
      <button class="btn" type="submit" :disabled="creating || !form.full_name || !form.email">
        {{ creating ? 'Création…' : 'Créer et inviter' }}
      </button>
    </form>

    <p v-if="feedback" class="notice rise" :class="feedback.kind" role="status">{{ feedback.text }}</p>

    <div class="card table-wrap rise d3">
      <div class="card-head"><div><h2>Équipe</h2><p>{{ accounts.length }} compte(s)</p></div></div>
      <p v-if="loading" class="empty">Chargement…</p>
      <table v-else>
        <thead>
          <tr><th>Personne</th><th>Rôle</th><th>État</th><th>Dernière connexion</th><th><span class="sr">Actions</span></th></tr>
        </thead>
        <tbody>
          <tr v-for="a in accounts" :key="a.id">
            <td><div class="person"><span class="av">{{ a.full_name.split(/\s+/).slice(0, 2).map((w) => w[0]).join('').toUpperCase() }}</span><div><strong>{{ a.full_name }}</strong><small>{{ a.email }}</small></div></div></td>
            <td>{{ roleLabels[a.role] }}</td>
            <td><span class="status" :class="status(a)[1]">{{ status(a)[0] }}</span></td>
            <td>{{ lastSeen(a.last_login_at) }}</td>
            <td class="actions">
              <button class="btn ghost small" type="button" @click="edit(a)">Modifier</button>
              <template v-if="a.is_active">
                <button v-if="a.locked_until" class="btn ghost small" type="button" @click="act(a, 'unlock')">Déverrouiller</button>
                <button class="btn ghost small" type="button" @click="act(a, 'invite')">
                  {{ a.has_password ? 'Envoyer un lien de réinitialisation' : 'Renvoyer l’invitation' }}
                </button>
                <button v-if="a.id !== currentUser!.id" class="btn ghost small danger" type="button" @click="act(a, 'disable')">Désactiver</button>
              </template>
              <button v-else class="btn ghost small" type="button" @click="act(a, 'enable')">Réactiver</button>
              <button v-if="a.id !== currentUser!.id" class="btn ghost small danger" type="button" @click="askRemove(a)">Supprimer</button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <Modal :open="!!editing" :title="editing ? `Modifier le compte de ${editing.full_name}` : ''" wide @close="editing = null">
      <form class="form-grid" novalidate @submit.prevent="saveEdit">
        <label class="field"><span>Nom complet</span><input v-model.trim="editForm.full_name" required maxlength="120" /></label>
        <label class="field"><span>Adresse email</span><input v-model.trim="editForm.email" type="email" required autocomplete="off" /></label>
        <label class="field">
          <span>Rôle dans l’ERP</span>
          <select v-model="editForm.role" :disabled="editing?.id === currentUser!.id">
            <option v-for="r in roles" :key="r" :value="r">{{ roleLabels[r] }}</option>
          </select>
        </label>
        <label class="field"><span>Poste</span><input v-model.trim="editForm.job_title" maxlength="120" /></label>
        <label class="field"><span>Service</span><input v-model.trim="editForm.department" maxlength="80" /></label>
        <label class="field"><span>Téléphone</span><input v-model.trim="editForm.phone" type="tel" maxlength="40" /></label>
        <label class="field">
          <span>Contrat</span>
          <select v-model="editForm.contract"><option value="">Non renseigné</option><option v-for="(v, k) in contracts" :key="k" :value="k">{{ v }}</option></select>
        </label>
        <label class="field"><span>Initiales <em>(ordres de dépense)</em></span>
          <input v-model.trim="editForm.initials" maxlength="4" style="text-transform: uppercase" @blur="editForm.initials = editForm.initials.toUpperCase()" />
        </label>
        <label class="field"><span>Date d’entrée</span><input v-model="editForm.start_date" type="date" /></label>
        <label class="field"><span>Date de fin (CDD, stage)</span><input v-model="editForm.end_date" type="date" /></label>
        <p class="hint full">Le mot de passe ne se modifie pas ici : envoyez un lien de réinitialisation.</p>
        <p v-if="editError" class="notice error full" role="alert">{{ editError }}</p>
        <div class="form-actions full">
          <button class="btn ghost" type="button" @click="editing = null">Annuler</button>
          <button class="btn" type="submit" :disabled="saving || !editForm.full_name || !editForm.email">{{ saving ? 'Enregistrement…' : 'Enregistrer' }}</button>
        </div>
      </form>
    </Modal>

    <Modal :open="!!removing" :title="removing ? `Supprimer le compte de ${removing.full_name}` : ''" @close="removing = null">
      <p v-if="traces === null && !removeError" class="empty">Vérification…</p>
      <template v-else-if="traces && traces.length">
        <p class="notice error">Ce compte ne peut pas être supprimé : {{ traces.map((t) => t.label).join(', ') }}. Ces pièces doivent garder leur auteur.</p>
        <div class="form-actions">
          <button class="btn ghost" type="button" @click="removing = null">Retour</button>
          <button v-if="removing?.is_active" class="btn" type="button" @click="disableInstead">Désactiver le compte</button>
        </div>
      </template>
      <form v-else-if="traces" class="form-grid one" novalidate @submit.prevent="remove">
        <p class="notice info">Seront effacés : les pointages, congés et justificatifs, rapports d’activité, agendas abonnés et le coffre-fort de {{ removing?.full_name }}. Ses tâches et rendez-vous restent, sans auteur. C’est irréversible.</p>
        <label class="field"><span>Retapez le nom : <b>{{ removing?.full_name }}</b></span><input v-model="removeForm.full_name" autocomplete="off" /></label>
        <label class="field"><span>Votre mot de passe</span><input v-model="removeForm.password" type="password" autocomplete="current-password" /></label>
        <p v-if="removeError" class="notice error" role="alert">{{ removeError }}</p>
        <div class="form-actions">
          <button class="btn ghost" type="button" @click="removing = null">Annuler</button>
          <button class="btn danger-fill" type="submit" :disabled="deleting || !nameMatches || !removeForm.password">{{ deleting ? 'Suppression…' : 'Supprimer définitivement' }}</button>
        </div>
      </form>
      <p v-if="removeError && traces === null" class="notice error" role="alert">{{ removeError }}</p>
    </Modal>
  </section>
</template>

<style scoped>
.create {
  background: var(--tile); border-radius: 26px; padding: 22px; margin-bottom: 20px;
  display: grid; grid-template-columns: 1.1fr 1.3fr 1.3fr 1fr auto; gap: 16px; align-items: end;
}
.create .field input, .create .field select { background: var(--surface); }
.create-title { display: flex; align-items: center; gap: 14px; align-self: center; }
.create-title b { display: block; font-size: 17px; font-weight: 650; }
.create-title small { font-size: 13px; color: var(--muted); }
.sq { width: 52px; height: 52px; border-radius: 16px; background: var(--night); color: #fff; display: grid; place-items: center; flex: none; }
.notice { margin-bottom: 20px; }
.table-wrap { overflow-x: auto; }
table { width: 100%; border-collapse: collapse; font-size: 14px; min-width: 760px; }
th { text-align: left; font-weight: 500; font-size: 13px; color: var(--muted); padding: 10px 12px; }
td { padding: 14px 12px; border-top: 1px solid var(--line); vertical-align: middle; }
tbody tr { transition: background .2s; }
tbody tr:hover { background: var(--frame); }
.person { display: flex; align-items: center; gap: 12px; }
.av { width: 40px; height: 40px; border-radius: 50%; background: var(--tile); display: grid; place-items: center; font-size: 13px; font-weight: 600; flex: none; }
td strong { display: block; font-weight: 600; }
td small { color: var(--muted); }
.actions { display: flex; gap: 8px; justify-content: flex-end; flex-wrap: wrap; }
.danger { color: var(--red); }
.empty { padding: 24px; color: var(--muted); }
.form-grid.one { grid-template-columns: 1fr; }
.hint { font-size: 13px; color: var(--muted); margin: 0; }
.danger-fill { background: var(--red); }
@media (max-width: 1280px) { .create { grid-template-columns: 1fr 1fr; } .create-title { grid-column: 1 / -1; } }
@media (max-width: 600px) { .create { grid-template-columns: 1fr; } }
</style>
