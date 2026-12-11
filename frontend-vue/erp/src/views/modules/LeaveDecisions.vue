<script setup lang="ts">
// Demandes de congé (admin, direction) : à traiter, puis l'historique de celles que je vois.
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError, roleLabels, type Role } from '../../api'
import Icon from '../../components/Icon.vue'
import LeaveDetail from '../../components/LeaveDetail.vue'
import { fmtDate, fmtDays, initials, leaveKind, leavePeriod, leaveStatus, leaveStatusKey } from '../../labels'
import type { LeaveRequest } from '../../types'
import '../app/workspace.css'
import './modules.css'

const route = useRoute()
const router = useRouter()
const tab = computed<'a_traiter' | 'toutes'>(() => (route.query.vue === 'toutes' ? 'toutes' : 'a_traiter'))
const status = computed(() => (typeof route.query.etat === 'string' ? route.query.etat : ''))
const setQuery = (q: Record<string, string | undefined>) => router.replace({ query: { ...route.query, ...q } })

const error = ref('')
const notice = ref('')
const rows = ref<LeaveRequest[]>([])
const loaded = ref(false)

async function load() {
  error.value = ''
  try {
    const q = new URLSearchParams({ vue: tab.value })
    if (tab.value === 'toutes' && status.value) q.set('status', status.value)
    rows.value = (await api<{ requests: LeaveRequest[] }>(`/leaves?${q}`)).requests
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    loaded.value = true
  }
}
onMounted(load)
watch(() => [tab.value, status.value], load)

const openedId = computed(() => (typeof route.query.demande === 'string' ? route.query.demande : null))
const closeRequest = () => setQuery({ demande: undefined })
async function onChanged(message: string) {
  notice.value = message
  closeRequest()
  await load()
}
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Demandes de congé</h1>
        <p>Une seule décision suffit : la vôtre ou celle de l’autre responsable. La personne est prévenue par e-mail.</p>
      </div>
      <div class="pills" role="group" aria-label="Demandes affichées">
        <button type="button" :aria-pressed="tab === 'a_traiter'" @click="setQuery({ vue: 'a_traiter', etat: undefined })">À traiter</button>
        <button type="button" :aria-pressed="tab === 'toutes'" @click="setQuery({ vue: 'toutes' })">Toutes</button>
      </div>
    </header>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <section class="card table-wrap rise d2">
      <div class="card-head">
        <div>
          <h2 v-if="tab === 'a_traiter'">{{ rows.length ? `${rows.length} demande(s) à traiter` : 'Aucune demande à traiter' }}</h2>
          <h2 v-else>Toutes les demandes</h2>
          <p v-if="tab === 'a_traiter'">Ouvrez une demande pour l’accepter ou la refuser.</p>
          <p v-else>Les demandes de l’équipe que vous pouvez voir.</p>
        </div>
        <select v-if="tab === 'toutes'" class="inline-select off" :value="status" aria-label="Filtrer par état" @change="setQuery({ etat: ($event.target as HTMLSelectElement).value || undefined })">
          <option value="">Tous les états</option>
          <option v-for="s in ['en_attente', 'acceptee', 'refusee', 'annulee']" :key="s" :value="s">{{ leaveStatus[s]![0] }}</option>
        </select>
      </div>
      <p v-if="loaded && !rows.length" class="empty">{{ tab === 'a_traiter' ? 'Tout est traité. 👍' : 'Aucune demande.' }}</p>
      <table v-else-if="rows.length" class="data">
        <thead><tr><th>Personne</th><th>Type</th><th>Période</th><th class="num">Jours</th><th>État</th><th><span class="sr">Actions</span></th></tr></thead>
        <tbody>
          <tr v-for="r in rows" :key="r.id" class="clickable" @click="setQuery({ demande: r.id })">
            <td><div class="person"><span class="av">{{ initials(r.user_name) }}</span><div><strong>{{ r.user_name }}</strong><small>{{ roleLabels[r.user_role as Role] ?? r.user_role }}</small></div></div></td>
            <td>{{ leaveKind[r.kind] }}<small v-if="r.attachment_name" class="sub"><Icon name="clip" :size="14" /> justificatif</small></td>
            <td>{{ leavePeriod(r) }}<small class="sub">demandé le {{ fmtDate(r.created_at) }}</small></td>
            <td class="num">{{ fmtDays(r.days) }}<small v-if="r.over_balance" class="sub over">solde dépassé de {{ fmtDays(r.over_balance) }}</small></td>
            <td>
              <span class="status" :class="leaveStatus[leaveStatusKey(r)]?.[1]">{{ leaveStatus[leaveStatusKey(r)]?.[0] }}</span>
              <small v-if="r.decided_by_name" class="sub">par {{ r.decided_by_name }}</small>
            </td>
            <td><div class="row-actions"><button class="btn ghost small" type="button" @click.stop="setQuery({ demande: r.id })">{{ r.status === 'en_attente' && tab === 'a_traiter' ? 'Examiner' : 'Voir' }}</button></div></td>
          </tr>
        </tbody>
      </table>
    </section>

    <LeaveDetail :id="openedId" @close="closeRequest" @changed="onChanged" />
  </section>
</template>

<style scoped>
.sub { display: flex; align-items: center; gap: 4px; margin-top: 4px; }
.sub.over { color: #8a5a00; justify-content: flex-end; }
</style>
