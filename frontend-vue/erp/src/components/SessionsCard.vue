<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { api, ApiError } from '../api'
import { deviceLabel } from '../journal'

interface OpenSession {
  id: string
  ip: string
  user_agent: string
  created_at: string
  last_seen_at: string
  is_current: boolean
  office_network: boolean
}

const sessions = ref<OpenSession[]>([])
const loading = ref(true)
const busy = ref(false)
const feedback = ref<{ kind: 'ok' | 'error'; text: string } | null>(null)

async function load() {
  try {
    sessions.value = (await api<{ sessions: OpenSession[] }>('/auth/sessions')).sessions
  } catch (e) {
    feedback.value = { kind: 'error', text: e instanceof ApiError ? e.message : 'Une erreur est survenue.' }
  } finally {
    loading.value = false
  }
}

async function close(s: OpenSession) {
  if (!confirm(`Fermer la session « ${deviceLabel(s.user_agent)} » ? Cet appareil devra se reconnecter.`)) return
  busy.value = true
  feedback.value = null
  try {
    await api(`/auth/sessions/${s.id}`, { method: 'DELETE' })
    feedback.value = { kind: 'ok', text: 'Session fermée.' }
    await load()
  } catch (e) {
    feedback.value = { kind: 'error', text: e instanceof ApiError ? e.message : 'Une erreur est survenue.' }
  } finally {
    busy.value = false
  }
}

async function closeOthers() {
  if (!confirm('Fermer toutes vos autres sessions ? Ces appareils devront se reconnecter.')) return
  busy.value = true
  feedback.value = null
  try {
    const r = await api<{ closed: number }>('/auth/sessions/close-others', { body: {} })
    feedback.value = { kind: 'ok', text: r.closed > 1 ? `${r.closed} sessions fermées.` : r.closed === 1 ? '1 session fermée.' : 'Aucune autre session ouverte.' }
    await load()
  } catch (e) {
    feedback.value = { kind: 'error', text: e instanceof ApiError ? e.message : 'Une erreur est survenue.' }
  } finally {
    busy.value = false
  }
}

const opened = (d: string) =>
  new Date(d).toLocaleString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })

function ago(d: string): string {
  const min = Math.max(0, Math.round((Date.now() - new Date(d).getTime()) / 60000))
  if (min < 1) return 'active à l’instant'
  if (min < 60) return `active il y a ${min} min`
  const h = Math.floor(min / 60)
  return `active il y a ${h} h${min % 60 ? ` ${String(min % 60).padStart(2, '0')}` : ''}`
}

onMounted(load)
</script>

<template>
  <section class="card sessions rise d3">
    <div class="card-head">
      <div>
        <h2>Mes sessions</h2>
        <p>Les appareils connectés à votre compte. Fermez celles que vous ne reconnaissez pas, puis changez votre mot de passe.</p>
      </div>
    </div>
    <p v-if="feedback" class="notice" :class="feedback.kind" role="status">{{ feedback.text }}</p>
    <p v-if="loading" class="empty">Chargement…</p>
    <ul v-else class="list">
      <li v-for="s in sessions" :key="s.id">
        <div class="what">
          <strong>{{ deviceLabel(s.user_agent) }} <span v-if="s.is_current" class="status ok">Cet appareil</span></strong>
          <small>{{ s.ip }}<template v-if="s.office_network"> · Réseau du bureau</template></small>
          <small>Ouverte le {{ opened(s.created_at) }} · {{ ago(s.last_seen_at) }}</small>
        </div>
        <button v-if="!s.is_current" class="btn ghost small danger" type="button" :disabled="busy" @click="close(s)">Fermer</button>
      </li>
    </ul>
    <button v-if="sessions.some((s) => !s.is_current)" class="btn ghost small" type="button" :disabled="busy" @click="closeOthers">
      Fermer toutes les autres
    </button>
  </section>
</template>

<style scoped>
.sessions { display: grid; gap: 14px; max-width: 640px; margin-top: 24px; }
.sessions h2 { font-size: 22px; font-weight: 650; letter-spacing: -.02em; }
.card-head { margin-bottom: 0; }
.card-head p { color: var(--muted); font-size: 14px; line-height: 1.55; margin-top: 6px; }
.list { list-style: none; margin: 0; padding: 0; display: grid; }
.list li { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 14px 0; border-top: 1px solid var(--line); }
.what { display: grid; gap: 4px; }
.what strong { font-weight: 600; display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
.what small { color: var(--muted); font-size: 13px; }
.danger { color: var(--red); }
.sessions > .btn { justify-self: start; }
</style>
