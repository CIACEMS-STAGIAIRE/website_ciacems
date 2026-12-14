<script setup lang="ts">
// Dialogue d'impression de l'application de bureau : un seul, monté dans le cadre,
// ouvert par openPrint() depuis n'importe quelle page.
import { computed, ref, watch } from 'vue'
import { encodeHeader, inkColors, inkLevel, inkName, loadAddress, printJob, progressText, reasonsText, type PrintStep, type PrinterInfo } from '../printer'
import { desktopInvoke } from '../scanner'
import Modal from './Modal.vue'

const invoke = desktopInvoke()
const info = ref<PrinterInfo | null>(null)
const loading = ref(false)
const error = ref('')
const sending = ref(false)
const done = ref('')
const step = ref<PrintStep | null>(null)
const cancelled = ref(false)
const copies = ref(1)
const color = ref(false)
const duplex = ref(false)

const job = computed(() => printJob.value)
const progress = computed(() => progressText(step.value))
// L'annulation n'est plus possible une fois l'envoi à l'imprimante commencé.
const cancellable = computed(() => sending.value && step.value?.etape !== 'envoi')
const warnings = computed(() => reasonsText(info.value?.reasons ?? []))
const stateText = computed(() => ({ idle: 'Prête', processing: 'Impression en cours', stopped: 'Arrêtée' })[info.value?.state ?? ''] ?? '')

const why = (e: unknown) => (typeof e === 'string' ? e : e instanceof Error ? e.message : 'Une erreur est survenue.')

watch(job, async (j) => {
  if (!j || !invoke) return
  info.value = null
  error.value = ''
  done.value = ''
  copies.value = 1
  color.value = false
  duplex.value = false
  loading.value = true
  try {
    info.value = await invoke<PrinterInfo>('printer_info', { address: loadAddress() })
  } catch (e) {
    error.value = `${why(e)} L’adresse se règle dans Imprimer.`
  } finally {
    loading.value = false
  }
})

async function documentBytes(j: NonNullable<typeof job.value>): Promise<Uint8Array> {
  if (j.file) return new Uint8Array(await j.file.arrayBuffer())
  const r = await fetch(j.url!, { credentials: 'same-origin' })
  if (!r.ok) throw new Error('Le document n’a pas pu être récupéré. Rechargez la page puis réessayez.')
  return new Uint8Array(await r.arrayBuffer())
}

// Pendant l'envoi, l'étape est lue toutes les 300 ms auprès de l'application.
function watchProgress(): () => void {
  const timer = setInterval(async () => {
    const now = await invoke!<PrintStep | null>('print_progress').catch(() => null)
    step.value = now
    // Annulé avant que l'application ait pris le travail en charge : on redemande.
    if (cancelled.value && now?.etape === 'pages') invoke!('print_cancel').catch(() => {})
  }, 300)
  return () => clearInterval(timer)
}

async function send() {
  const j = job.value
  if (!j || !invoke || !info.value) return
  sending.value = true
  cancelled.value = false
  step.value = null
  error.value = ''
  const stop = watchProgress()
  try {
    const bytes = await documentBytes(j)
    if (cancelled.value) throw new Error('Impression annulée.')
    const options = { copies: copies.value, color: info.value.color && color.value, duplex: duplex.value, title: j.title }
    await invoke<number>('print_document', bytes, { headers: { 'x-address': encodeHeader(loadAddress()), 'x-options': encodeHeader(options) } })
    if (printJob.value === j) done.value = `« ${j.title} » est parti à l’imprimante${copies.value > 1 ? ` (${copies.value} exemplaires)` : ''}.`
  } catch (e) {
    if (printJob.value === j) error.value = why(e)
  } finally {
    stop()
    sending.value = false
    step.value = null
  }
}

function cancel() {
  cancelled.value = true
  invoke?.('print_cancel').catch(() => {})
}

// Fermer pendant la préparation annule l'impression ; pendant l'envoi, la fenêtre reste ouverte.
function close() {
  if (sending.value && !cancellable.value) return
  if (sending.value) cancel()
  printJob.value = null
}
</script>

<template>
  <Modal v-if="invoke" :open="!!job" :title="job ? `Imprimer « ${job.title} »` : 'Imprimer'" @close="close">
    <div class="pd">
      <p v-if="loading" class="pd-muted">Recherche de l’imprimante…</p>
      <template v-if="info">
        <p class="pd-printer"><b>{{ info.make_and_model || 'Imprimante du bureau' }}</b> <span class="pd-muted">· {{ stateText }}</span></p>
        <p v-for="w in warnings" :key="w" class="notice error">{{ w }}</p>
        <ul v-if="info.inks.length" class="pd-inks" aria-label="Niveaux d’encre">
          <li v-for="ink in info.inks" :key="ink.name">
            <span class="pd-ink-name">{{ inkName(ink.name) }}</span>
            <span class="pd-bar" :title="inkLevel(ink.level)">
              <i :style="{ width: `${Math.max(ink.level, 0)}%`, background: `linear-gradient(90deg, ${inkColors(ink.color).join(', ')})` }" />
            </span>
            <small>{{ inkLevel(ink.level) }}</small>
          </li>
        </ul>
      </template>

      <p v-if="done" class="notice ok" role="status">{{ done }}</p>
      <form v-else-if="info" class="pd-form" @submit.prevent="send">
        <label class="field"><span>Exemplaires</span><input v-model.number="copies" type="number" min="1" max="99" required /></label>
        <div v-if="info.color" class="field">
          <span>Couleur</span>
          <div class="pills" role="group" aria-label="Couleur">
            <button type="button" :aria-pressed="!color" @click="color = false">Noir et blanc</button>
            <button type="button" :aria-pressed="color" @click="color = true">Couleur</button>
          </div>
        </div>
        <label v-if="info.duplex" class="pd-check"><input v-model="duplex" type="checkbox" /> Recto verso</label>
      </form>
      <div v-if="sending" class="pd-progress" role="status">
        <span>{{ cancelled ? 'Annulation…' : progress.text }}</span>
        <span class="pd-bar"><i :style="{ width: `${Math.round(progress.share * 100)}%` }" /></span>
      </div>
      <p v-if="error" class="notice error" role="alert">{{ error }}</p>

      <div class="form-actions">
        <button v-if="sending" class="btn ghost" type="button" :disabled="!cancellable || cancelled" @click="cancel">Annuler</button>
        <button v-else class="btn ghost" type="button" @click="close">{{ done ? 'Fermer' : 'Annuler' }}</button>
        <button v-if="!done" class="btn" type="button" :disabled="!info || sending || copies < 1 || copies > 99" @click="send">
          {{ sending ? 'Impression…' : 'Imprimer' }}
        </button>
      </div>
    </div>
  </Modal>
</template>

<style scoped>
.pd { display: grid; gap: 16px; }
.pd-muted { color: var(--muted); }
.pd-printer { font-size: 15px; }
.pd-inks { list-style: none; display: grid; gap: 8px; }
.pd-inks li { display: grid; grid-template-columns: 80px 1fr minmax(44px, auto); gap: 10px; align-items: center; font-size: 14px; }
.pd-inks small { color: var(--muted); text-align: right; }
.pd-bar { height: 10px; border-radius: 999px; background: var(--tile); overflow: hidden; }
.pd-bar i { display: block; height: 100%; border-radius: 999px; }
.pd-form { display: grid; gap: 16px; }
.pd-form input[type='number'] { max-width: 120px; }
.pd-progress { display: grid; gap: 6px; font-size: 14px; }
.pd-progress .pd-bar i { background: var(--blue); transition: width 0.2s; }
.pd-check { display: flex; gap: 8px; align-items: center; font-size: 14.5px; }
</style>
