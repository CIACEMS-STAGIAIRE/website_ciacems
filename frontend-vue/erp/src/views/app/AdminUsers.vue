<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { api, ApiError, roleLabels, type Role } from '../../api'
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

function status(a: Account): [string, string] {
  if (!a.is_active) return ['Désactivé', 'off']
  if (a.locked_until) return [`Verrouillé jusqu'à ${new Date(a.locked_until).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' })}`, 'warn']
  if (!a.has_password) return ['Invitation en attente', 'wait']
  return ['Actif', 'on']
}

const lastSeen = (d: string | null) =>
  d ? new Date(d).toLocaleString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' }) : 'Jamais'
</script>

<template>
  <section>
    <header class="ws-head">
      <div>
        <h1>Comptes</h1>
        <p>Vous seul créez les comptes. La personne reçoit un lien valable 72 heures pour choisir son mot de passe.</p>
      </div>
    </header>

    <form class="panel create" novalidate @submit.prevent="create">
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

    <p v-if="feedback" class="notice" :class="feedback.kind" role="status">{{ feedback.text }}</p>

    <div class="panel table-wrap">
      <p v-if="loading" class="empty">Chargement…</p>
      <table v-else>
        <thead>
          <tr><th>Personne</th><th>Rôle</th><th>État</th><th>Dernière connexion</th><th><span class="sr">Actions</span></th></tr>
        </thead>
        <tbody>
          <tr v-for="a in accounts" :key="a.id">
            <td><strong>{{ a.full_name }}</strong><small>{{ a.email }}</small></td>
            <td>{{ roleLabels[a.role] }}</td>
            <td><span class="badge" :class="status(a)[1]">{{ status(a)[0] }}</span></td>
            <td>{{ lastSeen(a.last_login_at) }}</td>
            <td class="actions">
              <template v-if="a.is_active">
                <button v-if="a.locked_until" class="btn quiet small" type="button" @click="act(a, 'unlock')">Déverrouiller</button>
                <button class="btn quiet small" type="button" @click="act(a, 'invite')">
                  {{ a.has_password ? 'Envoyer un lien de réinitialisation' : 'Renvoyer l’invitation' }}
                </button>
                <button v-if="a.id !== currentUser!.id" class="btn quiet small danger" type="button" @click="act(a, 'disable')">Désactiver</button>
              </template>
              <button v-else class="btn quiet small" type="button" @click="act(a, 'enable')">Réactiver</button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>

<style scoped>
.create { display: grid; grid-template-columns: 1.2fr 1.4fr 1fr auto; gap: 16px; align-items: end; margin-bottom: 16px; }
.notice { margin-bottom: 16px; }
.table-wrap { padding: 0; overflow-x: auto; }
table { width: 100%; border-collapse: collapse; font-size: 14px; }
th { text-align: left; font-weight: 500; color: var(--muted); padding: 14px 16px; border-bottom: 1px solid var(--line); white-space: nowrap; }
td { padding: 14px 16px; border-bottom: 1px solid var(--line); vertical-align: middle; }
tr:last-child td { border-bottom: 0; }
td strong { display: block; font-weight: 600; }
td small { color: var(--muted); }
.badge { font-size: 12px; padding: 3px 9px; border-radius: 99px; white-space: nowrap; }
.badge.on { background: #eaf6ef; color: var(--ok); }
.badge.wait { background: #e6f0f8; color: var(--blue-deep); }
.badge.warn { background: #fdf3dc; color: #8a5a00; }
.badge.off { background: #eef1f4; color: var(--muted); }
.actions { display: flex; gap: 8px; justify-content: flex-end; flex-wrap: wrap; }
.danger { color: var(--danger); }
.empty { padding: 24px; color: var(--muted); }
.sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); }
@media (max-width: 980px) { .create { grid-template-columns: 1fr 1fr; } }
@media (max-width: 560px) { .create { grid-template-columns: 1fr; } }
</style>
