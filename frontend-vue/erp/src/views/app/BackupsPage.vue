<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { api, ApiError } from '../../api'
import { DRIVE_WARNING_BYTES, fmtSize, isStale, statusLabel, triggerLabel, type BackupPage } from '../../backups'
import './workspace.css'

const data = ref<BackupPage | null>(null)
const loading = ref(true)
const busy = ref(false)
const feedback = ref<{ kind: 'ok' | 'error'; text: string } | null>(null)
let timer: ReturnType<typeof setInterval> | undefined

const configured = computed(() => (data.value?.missing.length ?? 1) === 0)
const stale = computed(() => isStale(data.value?.last_success?.finished_at ?? null))

const when = (d: string | null) =>
  d ? new Date(d).toLocaleString('fr-FR', { day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit' }) : '—'

function fail(e: unknown) {
  feedback.value = { kind: 'error', text: e instanceof ApiError ? e.message : 'Une erreur est survenue.' }
}

async function load() {
  try {
    data.value = await api<BackupPage>('/admin/sauvegardes')
  } catch (e) {
    fail(e)
  } finally {
    loading.value = false
  }
  // Rafraîchir tant qu'une sauvegarde tourne.
  if (data.value?.running && !timer) timer = setInterval(load, 5000)
  if (!data.value?.running && timer) {
    clearInterval(timer)
    timer = undefined
  }
}

async function connect() {
  busy.value = true
  feedback.value = null
  try {
    const r = await api<{ url: string }>('/admin/sauvegardes/google/debut', { body: {} })
    window.location.assign(r.url)
  } catch (e) {
    fail(e)
    busy.value = false
  }
}

async function disconnect() {
  if (!confirm('Déconnecter Google Drive ? Les sauvegardes s’arrêteront jusqu’à la prochaine connexion. Les fichiers déjà sur le Drive restent en place.')) return
  busy.value = true
  feedback.value = null
  try {
    await api('/admin/sauvegardes/google', { method: 'DELETE' })
    feedback.value = { kind: 'ok', text: 'Google Drive déconnecté.' }
    await load()
  } catch (e) {
    fail(e)
  } finally {
    busy.value = false
  }
}

async function runNow() {
  busy.value = true
  feedback.value = null
  try {
    await api('/admin/sauvegardes/lancer', { body: {} })
    feedback.value = { kind: 'ok', text: 'Sauvegarde lancée. Elle peut prendre quelques minutes.' }
    await load()
  } catch (e) {
    fail(e)
  } finally {
    busy.value = false
  }
}

onMounted(() => {
  const notice = (window.history.state as { notice?: { kind: 'ok' | 'error'; text: string } } | null)?.notice
  if (notice) feedback.value = notice
  void load()
})
onUnmounted(() => timer && clearInterval(timer))
</script>

<template>
  <section>
    <header class="ws-head rise d1">
      <h1>Sauvegardes</h1>
      <p>Chaque nuit à 2 h, une copie chiffrée de l’ERP (base de données et documents) part sur Google Drive. On garde 7 jours, 4 semaines et 6 mois.</p>
    </header>

    <p v-if="feedback" class="notice rise" :class="feedback.kind" role="status">{{ feedback.text }}</p>
    <p v-if="loading" class="empty">Chargement…</p>

    <template v-else-if="data">
      <p v-if="!configured" class="notice error" role="alert">
        Sauvegarde non configurée : il manque {{ data.missing.join(', ') }} dans les variables du serveur (Dokploy).
      </p>

      <div class="card status-card rise d2">
        <div class="row">
          <div>
            <h2><span class="dot" :class="{ on: !!data.drive }" aria-hidden="true"></span>{{ data.drive ? `Drive connecté : ${data.drive.email}` : 'Google Drive non connecté' }}</h2>
            <p v-if="data.drive" class="muted">Depuis le {{ when(data.drive.connected_at) }}</p>
          </div>
          <button v-if="data.drive" class="btn ghost small" type="button" :disabled="busy" @click="disconnect">Déconnecter</button>
          <button v-else class="btn" type="button" :disabled="busy || !configured" @click="connect">Connecter Google Drive</button>
        </div>
        <div class="row">
          <div>
            <p class="last" :class="{ late: stale }">
              Dernière sauvegarde réussie :
              <strong v-if="data.last_success">{{ when(data.last_success.finished_at) }} — {{ fmtSize(data.last_success.size_bytes) }}</strong>
              <strong v-else>aucune</strong>
            </p>
            <p class="muted">Espace occupé sur le Drive : {{ fmtSize(data.drive_used_bytes) }}</p>
          </div>
          <button class="btn" type="button" :disabled="busy || data.running || !configured || !data.drive" @click="runNow">
            {{ data.running ? 'Sauvegarde en cours…' : 'Sauvegarder maintenant' }}
          </button>
        </div>
        <p v-if="data.drive_used_bytes > DRIVE_WARNING_BYTES" class="notice warn">
          Les sauvegardes occupent plus de 8 Go : le Drive gratuit (15 Go partagés avec Gmail) risque de se remplir.
        </p>
        <p class="notice info">
          Rappel : sans les clés VAULT_KEY et PASSWORD_PEPPER du serveur, ni la clé privée de sauvegarde, une sauvegarde ne peut pas être restaurée.
          Gardez-les hors du serveur et hors de ce Drive.
        </p>
      </div>

      <div class="card table-wrap rise d3">
        <p v-if="!data.backups.length" class="empty">Aucune sauvegarde pour l’instant.</p>
        <table v-else>
          <thead>
            <tr><th>Date</th><th>Déclencheur</th><th>État</th><th>Taille</th><th>Sur le Drive</th><th>Détail</th></tr>
          </thead>
          <tbody>
            <tr v-for="b in data.backups" :key="b.id">
              <td class="nowrap">{{ when(b.started_at) }}</td>
              <td>{{ triggerLabel(b.trigger) }}</td>
              <td><span class="status" :class="{ ok: b.status === 'reussie', danger: b.status === 'echouee', next: b.status === 'en_cours' }">{{ statusLabel(b.status) }}</span></td>
              <td class="nowrap">{{ fmtSize(b.size_bytes) }}</td>
              <td>{{ b.status === 'reussie' ? (b.on_drive ? 'Oui' : 'Supprimée (ancienne)') : '—' }}</td>
              <td class="detail">{{ b.error ?? b.file_name ?? '' }}</td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>
  </section>
</template>

<style scoped>
.notice { margin-bottom: 20px; }
.status-card { display: grid; gap: 18px; margin-bottom: 20px; }
.status-card .notice { margin: 0; }
.notice.warn { color: #8a5a00; background: #fdf1d4; }
.row { display: flex; justify-content: space-between; align-items: center; gap: 16px; flex-wrap: wrap; }
.row h2 { font-size: 20px; font-weight: 650; display: flex; align-items: center; gap: 10px; }
.dot { width: 12px; height: 12px; border-radius: 50%; background: var(--muted); flex: none; }
.dot.on { background: var(--ok); }
.last { font-size: 15px; }
.last.late strong { color: var(--red); }
.muted { font-size: 13px; margin-top: 4px; }
.table-wrap { overflow-x: auto; }
table { width: 100%; border-collapse: collapse; font-size: 14px; min-width: 760px; }
th { text-align: left; font-weight: 500; font-size: 13px; color: var(--muted); padding: 10px 12px; }
td { padding: 12px; border-top: 1px solid var(--line); vertical-align: top; }
.detail { max-width: 380px; overflow-wrap: anywhere; color: var(--muted); }
.nowrap { white-space: nowrap; }
.empty { padding: 24px; color: var(--muted); }
</style>
