<script setup lang="ts">
// Un document à partir d’un modèle : brouillon, aperçu PDF, validation (numéro), parapheur.
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import { fmtDate, signatureStatus } from '../../labels'
import { openPrint } from '../../printer'
import { desktopInvoke } from '../../scanner'
import { commonFields, letterStatus, missing, prefill, templates, type Letter, type StaffLite, type Template } from '../../letters'
import '../app/workspace.css'
import './modules.css'

const props = defineProps<{ id?: string }>()
const route = useRoute()
const router = useRouter()

const letter = ref<Letter | null>(null)
const template = ref<Template>('lettre')
const fields = ref<Record<string, string>>({})
const personId = ref('')
const staff = ref<StaffLite[]>([])
const error = ref('')
const notice = ref('')
const saving = ref(false)
const dirty = ref(false)
const showCommon = ref(false)

const spec = computed(() => templates[template.value])
const frozen = computed(() => letter.value?.status === 'valide')
const absent = computed(() => missing(template.value, fields.value))

async function load() {
  error.value = ''
  notice.value = ''
  letter.value = null
  fields.value = {}
  personId.value = ''
  dirty.value = false
  try {
    if (props.id && props.id !== 'nouveau') {
      letter.value = (await api<{ letter: Letter }>(`/letters/${props.id}`)).letter
      template.value = letter.value.template
      fields.value = { ...letter.value.fields }
      personId.value = letter.value.subject_user_id ?? ''
    } else {
      const m = route.query.modele
      template.value = typeof m === 'string' && m in templates ? (m as Template) : 'lettre'
      // « Refaire à partir de » : mêmes champs, nouveau brouillon.
      if (typeof route.query.depuis === 'string') {
        const from = (await api<{ letter: Letter }>(`/letters/${route.query.depuis}`)).letter
        template.value = from.template
        fields.value = { ...from.fields }
        personId.value = from.subject_user_id ?? ''
      }
    }
    showCommon.value = commonFields.some((f) => fields.value[f.key])
    if (spec.value.person && !staff.value.length) staff.value = (await api<{ staff: (StaffLite & { is_active: boolean })[] }>('/staff')).staff
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  }
}
// Même page pour « nouveau » et pour un document : on recharge quand l’adresse désigne un autre document
// (pas après notre propre enregistrement, qui ne fait que mettre l’adresse à jour).
watch(
  () => route.fullPath,
  () => {
    if (!letter.value || props.id !== letter.value.id) load()
  },
  { immediate: true },
)

function pickPerson() {
  const s = staff.value.find((x) => x.id === personId.value)
  if (s) {
    // La fiche remplace les champs qu’elle connaît ; le reste (civilité, mentions…) est gardé.
    fields.value = { ...fields.value, ...prefill(template.value, s) }
    dirty.value = true
  }
}

function body() {
  const clean: Record<string, string | null> = {}
  for (const [k, v] of Object.entries(fields.value)) clean[k] = v?.trim() ? v : null
  return { template: template.value, subject_user_id: personId.value || null, fields: clean }
}

async function save(): Promise<boolean> {
  error.value = ''
  saving.value = true
  try {
    if (letter.value) {
      letter.value = (await api<{ letter: Letter }>(`/letters/${letter.value.id}`, { method: 'PUT', body: body() })).letter
    } else {
      letter.value = (await api<{ letter: Letter }>('/letters', { method: 'POST', body: body() })).letter
      await router.replace(`/modeles/${letter.value.id}`)
    }
    dirty.value = false
    return true
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
    return false
  } finally {
    saving.value = false
  }
}

async function saveDraft() {
  if (await save()) notice.value = 'Brouillon enregistré.'
}

async function preview() {
  // Ouvert tout de suite (sinon le navigateur bloque la fenêtre), rempli après l’enregistrement.
  const w = window.open('', '_blank')
  if (frozen.value || (await save())) {
    if (w) w.location.href = `/api/letters/${letter.value!.id}/pdf`
  } else w?.close()
}

async function validate() {
  if (!confirm('Valider ce document ? Il reçoit son numéro dans le registre et ne pourra plus être modifié.')) return
  if (dirty.value || !letter.value) {
    if (!(await save())) return
  }
  try {
    letter.value = (await api<{ letter: Letter }>(`/letters/${letter.value!.id}/validate`, { method: 'POST' })).letter
    notice.value = `Document validé sous le numéro ${letter.value.number}.`
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  }
}

const urgent = ref(false)
async function toParapheur() {
  error.value = ''
  try {
    const r = await api<{ request: { reference: string } }>(`/letters/${letter.value!.id}/parapheur`, { method: 'POST', body: { urgent: urgent.value } })
    letter.value = (await api<{ letter: Letter }>(`/letters/${letter.value!.id}`)).letter
    notice.value = `Envoyé au parapheur (${r.request.reference}) : le DG est prévenu par e-mail.`
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  }
}

async function remove() {
  if (!letter.value || !confirm('Supprimer ce brouillon ?')) return
  try {
    await api(`/letters/${letter.value.id}`, { method: 'DELETE' })
    await router.push('/modeles')
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  }
}

const canResend = computed(() => frozen.value && (!letter.value?.signature_request_id || letter.value.signature_status === 'annule'))
const canPrint = desktopInvoke() !== null
</script>

<template>
  <section>
    <RouterLink to="/modeles" class="back rise d1"><Icon name="left" :size="16" /> Nouveau document</RouterLink>
    <header class="page-head rise d1">
      <div>
        <h1>{{ letter ? letter.title : spec.label }}</h1>
        <p v-if="!letter">Remplissez le modèle, enregistrez le brouillon, vérifiez l’aperçu PDF puis validez : le document reçoit alors son numéro.</p>
        <p v-else class="meta">
          <span class="status" :class="letterStatus[letter.status]![1]">{{ letterStatus[letter.status]![0] }}</span>
          <b v-if="letter.number" class="ref-no">{{ letter.number }}</b>
          <template v-if="letter.issue_date"> · du {{ fmtDate(letter.issue_date, true) }}</template>
          <template v-if="letter.validated_by_name"> · validé par {{ letter.validated_by_name }}</template>
          <template v-else-if="letter.created_by_name"> · préparé par {{ letter.created_by_name }}</template>
        </p>
      </div>
    </header>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <div v-if="frozen" class="card done rise d2">
      <div class="done-row">
        <div>
          <b>Document validé</b>
          <small>Il ne change plus. Ouvrez le PDF pour l’imprimer, ou envoyez-le à la signature du DG.</small>
        </div>
        <div class="done-actions">
          <button v-if="canPrint" class="btn ghost" type="button" @click="openPrint({ title: letter!.title, url: `/api/letters/${letter!.id}/pdf` })"><Icon name="printer" :size="16" /> Imprimer</button>
          <a class="btn ghost" :href="`/api/letters/${letter!.id}/pdf`" target="_blank" rel="noopener"><Icon :name="canPrint ? 'eye' : 'printer'" :size="16" /> {{ canPrint ? 'PDF' : 'PDF / Imprimer' }}</a>
          <RouterLink class="btn ghost" :to="`/modeles/nouveau?depuis=${letter!.id}`"><Icon name="copy" :size="16" /> Refaire à partir de celui-ci</RouterLink>
        </div>
      </div>
      <div class="done-row sign">
        <template v-if="letter!.signature_request_id && letter!.signature_status !== 'annule'">
          <div>
            <b>Parapheur · {{ letter!.signature_reference }}</b>
            <small><span class="status" :class="signatureStatus[letter!.signature_status!]?.[1]">{{ signatureStatus[letter!.signature_status!]?.[0] ?? letter!.signature_status }}</span></small>
          </div>
          <RouterLink class="btn" :to="`/parapheur?demande=${letter!.signature_request_id}`">Ouvrir dans le parapheur <Icon name="right" :size="16" /></RouterLink>
        </template>
        <template v-else-if="canResend">
          <div>
            <b>Signature du DG</b>
            <small>Le PDF part au parapheur ; la copie signée y sera disponible.</small>
          </div>
          <div class="done-actions">
            <label class="check"><input v-model="urgent" type="checkbox" /> Urgent</label>
            <button class="btn" type="button" @click="toParapheur"><Icon name="pen" :size="16" /> Envoyer au parapheur</button>
          </div>
        </template>
      </div>
    </div>

    <form class="card editor rise d2" novalidate @submit.prevent="saveDraft">
      <fieldset :disabled="frozen">
        <label v-if="spec.person" class="field who-field">
          <span>Personne concernée</span>
          <select v-model="personId" @change="pickPerson">
            <option value="">— Choisir dans le personnel pour pré-remplir —</option>
            <option v-for="s in staff" :key="s.id" :value="s.id">{{ s.full_name }}{{ s.job_title ? ` · ${s.job_title}` : '' }}</option>
          </select>
          <small>Nom, fonction, service, contrat et dates sont repris de sa fiche ; tout reste modifiable.</small>
        </label>

        <div class="grid">
          <label v-for="f in spec.fields" :key="f.key" class="field" :class="{ full: f.full || f.type === 'textarea' }">
            <span>{{ f.label }}<em v-if="!f.required"> (facultatif)</em></span>
            <textarea v-if="f.type === 'textarea'" v-model="fields[f.key]" :maxlength="f.max" :placeholder="f.placeholder" :rows="f.key === 'body' ? 12 : 3" @input="dirty = true" />
            <select v-else-if="f.type === 'select'" :value="fields[f.key] ?? ''" @change="fields[f.key] = ($event.target as HTMLSelectElement).value; dirty = true">
              <option v-for="(v, k) in f.options" :key="k" :value="k">{{ v }}</option>
            </select>
            <input v-else v-model="fields[f.key]" :type="f.type === 'date' ? 'date' : 'text'" :maxlength="f.max" :placeholder="f.placeholder" @input="dirty = true" />
            <small v-if="f.help">{{ f.help }}</small>
          </label>
        </div>

        <button v-if="!showCommon" type="button" class="btn ghost small more" @click="showCommon = true">Lieu et signataire…</button>
        <div v-else class="grid common">
          <label v-for="f in commonFields" :key="f.key" class="field">
            <span>{{ f.label }}<em> (facultatif)</em></span>
            <input v-model="fields[f.key]" type="text" :maxlength="f.max" :placeholder="f.placeholder" @input="dirty = true" />
            <small v-if="f.help">{{ f.help }}</small>
          </label>
        </div>
      </fieldset>

      <div v-if="!frozen" class="form-actions sticky">
        <button v-if="letter" class="btn ghost danger-text" type="button" @click="remove">Supprimer</button>
        <span class="spacer" />
        <small v-if="absent.length" class="missing">À remplir : {{ absent.join(', ') }}</small>
        <button class="btn ghost" type="button" :disabled="saving || !!absent.length" @click="preview"><Icon name="eye" :size="16" /> Aperçu PDF</button>
        <button class="btn ghost" type="submit" :disabled="saving || !!absent.length">{{ saving ? 'Enregistrement…' : 'Enregistrer le brouillon' }}</button>
        <button class="btn" type="button" :disabled="saving || !!absent.length" @click="validate"><Icon name="tick" :size="16" /> Valider</button>
      </div>
    </form>
  </section>
</template>

<style scoped>
.back { display: inline-flex; align-items: center; gap: 6px; color: var(--muted); text-decoration: none; font-size: 14px; margin-bottom: 10px; }
.meta { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.ref-no { font-family: var(--mono); font-size: 14px; }
.editor { padding: 22px; }
fieldset { border: 0; padding: 0; margin: 0; min-width: 0; display: grid; gap: 18px; }
.grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
.grid .full { grid-column: 1 / -1; }
.field em { font-style: normal; color: var(--muted); font-weight: 400; }
.field small { color: var(--muted); font-size: 13px; }
.who-field { max-width: 560px; }
.grid .field { align-content: start; }
.more { justify-self: start; }
.common { border-top: 1px solid var(--line); padding-top: 16px; }
.sticky { position: sticky; bottom: 12px; background: var(--frame); padding: 12px; border-radius: 18px; margin-top: 18px; display: flex; gap: 10px; align-items: center; flex-wrap: wrap; }
.spacer { flex: 1; }
.missing { color: var(--muted); font-size: 13px; }
.danger-text { color: var(--red); }
.done { padding: 18px 22px; margin-bottom: 18px; display: grid; gap: 14px; }
.done-row { display: flex; justify-content: space-between; align-items: center; gap: 16px; flex-wrap: wrap; }
.done-row > div:first-child { display: grid; gap: 4px; }
.done-row small { color: var(--muted); font-size: 14px; }
.done-row.sign { border-top: 1px solid var(--line); padding-top: 14px; }
.done-actions { display: flex; gap: 10px; align-items: center; flex-wrap: wrap; }
.done .btn { text-decoration: none; }
.check { display: inline-flex; gap: 8px; align-items: center; font-size: 14px; cursor: pointer; }
.check input { width: 18px; height: 18px; accent-color: var(--night); }
@media (max-width: 700px) { .grid { grid-template-columns: 1fr; } }
</style>
