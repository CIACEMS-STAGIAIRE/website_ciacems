<script setup lang="ts">
// Fiche d'une demande de congé : détail, historique, décision (accepter / refuser) ou annulation.
import { computed, ref, watch } from 'vue'
import { api, ApiError, roleLabels, type Role } from '../api'
import { fmtDate, fmtDays, fmtSize, fmtTime, leaveEvent, leaveKind, leavePeriod, leaveStatus, todayIso } from '../labels'
import { currentUser } from '../session'
import type { LeaveEvent, LeaveRequest } from '../types'
import Icon from './Icon.vue'
import Modal from './Modal.vue'

const props = defineProps<{ id: string | null }>()
const emit = defineEmits<{ close: []; changed: [message: string] }>()

const data = ref<{ request: LeaveRequest; events: LeaveEvent[]; can_decide: boolean } | null>(null)
const error = ref('')
const comment = ref('')
const busy = ref(false)

watch(
  () => props.id,
  async (id) => {
    data.value = null
    error.value = ''
    comment.value = ''
    if (!id) return
    try {
      data.value = await api(`/leaves/${id}`)
    } catch (e) {
      error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
    }
  },
  { immediate: true },
)

const r = computed(() => data.value?.request)
const declared = computed(() => data.value?.events.some((e) => e.action === 'declaree') ?? false)
const statusKey = computed(() => (declared.value && r.value?.status === 'acceptee' ? 'declaree' : r.value?.status ?? ''))
const mine = computed(() => r.value?.user_id === currentUser.value?.id)
const canCancel = computed(
  () => mine.value && (r.value?.status === 'en_attente' || (r.value?.status === 'acceptee' && r.value.start_date > todayIso())),
)
const decidable = computed(() => data.value?.can_decide && r.value?.status === 'en_attente')

async function act(action: 'accept' | 'refuse' | 'cancel') {
  if (action === 'cancel' && !confirm('Annuler cette demande ?')) return
  busy.value = true
  error.value = ''
  try {
    const body = action === 'cancel' ? undefined : { comment: comment.value.trim() || null }
    await api(`/leaves/${props.id}/${action}`, { method: 'POST', body })
    const who = r.value!.user_name
    emit(
      'changed',
      action === 'accept' ? `Demande acceptée : ${who} est prévenu(e) par e-mail.`
        : action === 'refuse' ? `Demande refusée : ${who} est prévenu(e) par e-mail.`
          : 'Demande annulée.',
    )
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <Modal :open="!!id" :title="r ? `${leaveKind[r.kind]} · ${r.user_name}` : 'Demande de congé'" wide @close="emit('close')">
    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <template v-if="r">
      <div class="summary">
        <div>
          <strong>{{ leavePeriod(r) }}</strong>
          <small>{{ fmtDays(r.days) }} ouvré{{ r.days > 1 ? 's' : '' }} · {{ roleLabels[r.user_role as Role] ?? r.user_role }}</small>
        </div>
        <span class="status" :class="leaveStatus[statusKey]?.[1]">{{ leaveStatus[statusKey]?.[0] }}</span>
      </div>

      <p v-if="r.over_balance" class="notice warn">
        <b>Solde dépassé</b> : cette demande dépasse de {{ fmtDays(r.over_balance) }} le solde de congés de {{ r.user_name }}.
      </p>

      <dl class="facts">
        <template v-if="r.reason"><dt>Motif</dt><dd>{{ r.reason }}</dd></template>
        <template v-if="r.attachment_name">
          <dt>Justificatif</dt>
          <dd><a :href="`/api/leaves/${r.id}/attachment`" target="_blank" rel="noopener"><Icon name="clip" :size="16" /> {{ r.attachment_name }}</a> <small class="muted">({{ fmtSize(r.attachment_size ?? 0) }})</small></dd>
        </template>
        <template v-if="r.decided_by_name && !declared">
          <dt>{{ r.status === 'refusee' ? 'Refusée par' : 'Acceptée par' }}</dt>
          <dd>{{ r.decided_by_name }}, le {{ fmtDate(r.decided_at, true) }}<template v-if="r.decision_comment"> : « {{ r.decision_comment }} »</template></dd>
        </template>
      </dl>

      <div>
        <h3 class="sub">Historique</h3>
        <ol class="timeline">
          <li v-for="(e, i) in data!.events" :key="i">
            <b>{{ leaveEvent[e.action] }}</b>
            <span class="muted"> · {{ e.actor_name ?? '—' }}, le {{ fmtDate(e.created_at) }} à {{ fmtTime(e.created_at) }}</span>
            <p v-if="e.comment && e.action !== 'demande' && e.action !== 'declaree'">« {{ e.comment }} »</p>
          </li>
        </ol>
      </div>

      <template v-if="decidable">
        <label class="field">
          <span>Commentaire <small class="muted">(obligatoire pour refuser)</small></span>
          <textarea v-model="comment" maxlength="1000" rows="3" />
        </label>
        <p class="muted small">Une seule décision suffit : la vôtre ou celle de l’autre responsable.</p>
        <div class="form-actions">
          <button class="btn ghost" type="button" :disabled="busy || !comment.trim()" @click="act('refuse')">Refuser</button>
          <button class="btn" type="button" :disabled="busy" @click="act('accept')"><Icon name="check" :size="18" /> Accepter</button>
        </div>
      </template>
      <div v-else-if="canCancel" class="form-actions">
        <button class="btn ghost" type="button" :disabled="busy" @click="act('cancel')">Annuler ma demande</button>
      </div>
    </template>
    <p v-else-if="!error" class="muted">Chargement…</p>
  </Modal>
</template>

<style scoped>
.summary { display: flex; justify-content: space-between; align-items: center; gap: 16px; background: var(--tile); border-radius: 20px; padding: 16px 18px; }
.summary div { display: grid; gap: 2px; }
.summary strong { font-size: 17px; font-weight: 650; }
.summary small { color: var(--muted); font-size: 13px; }
.facts { display: grid; grid-template-columns: max-content 1fr; gap: 8px 18px; margin: 0; font-size: 15px; }
.facts dt { color: var(--muted); }
.facts dd { margin: 0; white-space: pre-line; }
.facts a { color: var(--blue); display: inline-flex; gap: 6px; align-items: center; }
.sub { font-size: 14px; color: var(--muted); font-weight: 500; margin-bottom: 8px; }
.timeline { list-style: none; margin: 0; padding: 0 0 0 14px; border-left: 2px solid var(--line); display: grid; gap: 10px; font-size: 14px; }
.timeline p { margin-top: 4px; color: var(--ink); }
.small { font-size: 13px; }
.notice.warn { background: #fdf1d4; color: #8a5a00; }
@media (max-width: 560px) { .facts { grid-template-columns: 1fr; gap: 2px; } .facts dd { margin-bottom: 8px; } }
</style>
