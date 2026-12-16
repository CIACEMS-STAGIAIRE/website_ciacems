<script setup lang="ts">
// Scanner : numériser depuis l'imprimante du bureau, puis ranger le PDF dans Documents.
// Ne fonctionne que dans l'application de bureau, qui garde les pages jusqu'à l'envoi.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import VisibilityPicker from '../../components/VisibilityPicker.vue'
import { docCategories, fmtSize, todayIso } from '../../labels'
import { loadAddress, saveAddress } from '../../printer'
import { defaultDpi, desktopInvoke, printerState, tooHeavy, type Check } from '../../scanner'
import { uploadForm } from '../../upload'
import type { Visibility } from '../../visibility'
import '../app/workspace.css'
import './modules.css'

const invoke = desktopInvoke()
const address = ref(loadAddress())
const check = ref<Check | null>(null)
const checking = ref(false)
const printerError = ref('')

const source = ref<'platen' | 'feeder'>('platen')
const color = ref<'color' | 'gray'>('color')
const dpi = ref<number | null>(null)
const scanning = ref(false)
const scanError = ref('')

const thumbs = ref<string[]>([])
const notice = ref('')

const caps = computed(() => check.value?.capabilities ?? null)
const sourceCaps = computed(() => (source.value === 'feeder' ? caps.value?.feeder : caps.value?.platen) ?? null)
const modes = computed(() => sourceCaps.value?.color_modes ?? [])

watch(sourceCaps, (s) => {
  if (!s) return
  if (!dpi.value || !s.resolutions.includes(dpi.value)) dpi.value = defaultDpi(s.resolutions)
  if (color.value === 'color' && !s.color_modes.includes('RGB24')) color.value = 'gray'
  if (color.value === 'gray' && !s.color_modes.includes('Grayscale8')) color.value = 'color'
})

const why = (e: unknown) => (e instanceof ApiError ? e.message : typeof e === 'string' ? e : 'Une erreur est survenue.')

async function verify() {
  if (!invoke) return
  checking.value = true
  printerError.value = ''
  try {
    check.value = await invoke<Check>('scanner_check', { address: address.value.trim() })
    saveAddress(address.value)
  } catch (e) {
    check.value = null
    printerError.value = why(e)
  } finally {
    checking.value = false
  }
}

function clearThumbs() {
  thumbs.value.forEach((u) => URL.revokeObjectURL(u))
  thumbs.value = []
}

/** Les aperçus viennent de l'application, qui garde les pages. */
async function loadThumbs(count?: number) {
  if (!invoke) return
  const n = count ?? (await invoke<number>('scan_count'))
  const urls: string[] = []
  for (let i = 0; i < n; i++) {
    const jpeg = await invoke<ArrayBuffer>('scan_page', { index: i })
    urls.push(URL.createObjectURL(new Blob([jpeg], { type: 'image/jpeg' })))
  }
  clearThumbs()
  thumbs.value = urls
  pdfSize.value = null
}

async function scan() {
  if (!invoke || !dpi.value) return
  scanning.value = true
  scanError.value = ''
  notice.value = ''
  try {
    const n = await invoke<number>('scan', { address: address.value.trim(), settings: { source: source.value, color: color.value, dpi: dpi.value } })
    await loadThumbs(n)
  } catch (e) {
    scanError.value = why(e)
  } finally {
    scanning.value = false
  }
}

async function removePage(i: number) {
  if (!invoke) return
  await loadThumbs(await invoke<number>('scan_remove', { index: i }))
}

async function clearAll() {
  if (!invoke || !confirm('Effacer toutes les pages numérisées ?')) return
  await invoke('scan_clear')
  await loadThumbs(0)
}

// ——— Rangement dans Documents ———
const clients = ref<{ id: string; name: string }[]>([])
const projects = ref<{ id: string; name: string }[]>([])
const blank = () => ({
  title: '', category: 'courrier_entrant', reference: '', doc_date: todayIso(), visibility: 'equipe' as Visibility,
  client_id: '', project_id: '', description: '',
})
const form = ref(blank())
const shared = ref<string[]>([])
const missingPeople = computed(() => form.value.visibility === 'personnes' && !shared.value.length)
const progress = ref<number | null>(null)
const saveError = ref('')
const pdfSize = ref<number | null>(null)

async function save() {
  if (!invoke || !thumbs.value.length || !form.value.title) return
  saveError.value = ''
  progress.value = 0
  try {
    const pdf = await invoke<ArrayBuffer>('scan_pdf')
    pdfSize.value = pdf.byteLength
    if (tooHeavy(pdf.byteLength)) {
      saveError.value = `Le PDF pèse ${fmtSize(pdf.byteLength)} : 25 Mo au plus. Retirez des pages, ou numérisez en gris ou à une résolution plus basse.`
      return
    }
    const name = `${form.value.title.replace(/[\\/:*?"<>|]+/g, ' ').trim().slice(0, 120) || 'numerisation'}.pdf`
    const data = new FormData()
    for (const [k, v] of Object.entries(form.value)) if (v) data.append(k, v)
    if (form.value.visibility === 'personnes') for (const id of shared.value) data.append('shared_with', id)
    data.append('file', new File([pdf], name, { type: 'application/pdf' }))
    await uploadForm('/documents', data, (p) => (progress.value = p))
    notice.value = `« ${form.value.title} » est rangé dans Documents (${thumbs.value.length} page${thumbs.value.length > 1 ? 's' : ''}).`
    await invoke('scan_clear')
    await loadThumbs(0)
    form.value = blank()
    shared.value = []
  } catch (e) {
    saveError.value = why(e)
  } finally {
    progress.value = null
  }
}

onMounted(async () => {
  if (!invoke) return
  verify()
  loadThumbs()
  const [c, p] = await Promise.all([
    api<{ clients: { id: string; name: string }[] }>('/clients').catch(() => ({ clients: [] })),
    api<{ projects: { id: string; name: string }[] }>('/projects').catch(() => ({ projects: [] })),
  ])
  clients.value = c.clients
  projects.value = p.projects
})
onBeforeUnmount(clearThumbs)
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Scanner</h1>
        <p>Numérisez un courrier ou une pièce depuis l’imprimante du bureau, puis rangez le PDF directement dans Documents.</p>
      </div>
    </header>

    <section v-if="!invoke" class="card scan-off rise d2">
      <span class="scan-off-icon"><Icon name="scan" :size="28" /></span>
      <div>
        <h2>Le scanner s’utilise depuis l’application de bureau</h2>
        <p>
          Pour des raisons de sécurité, un navigateur ne peut pas parler à l’imprimante du bureau. Ouvrez l’ERP avec
          l’application <b>CIACEMS ERP</b> installée sur le poste de l’assistante : cette page y affiche le scanner.
        </p>
        <p>Vous avez déjà un fichier numérisé ? Déposez-le dans <RouterLink to="/documents" class="scan-link">Documents</RouterLink>.</p>
      </div>
    </section>

    <div v-else class="scan-layout">
      <section class="card rise d2">
        <div class="card-head">
          <div>
            <h2>Imprimante</h2>
            <p v-if="check">{{ check.capabilities.make_and_model || 'Imprimante' }} · {{ printerState(check.status) }}</p>
            <p v-else-if="checking">Recherche de l’imprimante…</p>
          </div>
        </div>
        <form class="scan-address" @submit.prevent="verify">
          <label class="field"><span>Adresse sur le réseau du bureau</span><input v-model="address" inputmode="decimal" autocomplete="off" spellcheck="false" /></label>
          <button class="btn ghost" type="submit" :disabled="checking">{{ checking ? 'Vérification…' : 'Vérifier' }}</button>
        </form>
        <p v-if="printerError" class="notice error" role="alert">{{ printerError }}</p>

        <template v-if="caps">
          <fieldset class="scan-options" :disabled="scanning">
            <div class="field">
              <span>Source</span>
              <div class="pills" role="group" aria-label="Source">
                <button type="button" :aria-pressed="source === 'platen'" :disabled="!caps.platen" @click="source = 'platen'">Vitre</button>
                <button type="button" :aria-pressed="source === 'feeder'" :disabled="!caps.feeder" @click="source = 'feeder'">Chargeur</button>
              </div>
            </div>
            <div class="field">
              <span>Couleur</span>
              <div class="pills" role="group" aria-label="Couleur">
                <button type="button" :aria-pressed="color === 'color'" :disabled="!modes.includes('RGB24')" @click="color = 'color'">Couleur</button>
                <button type="button" :aria-pressed="color === 'gray'" :disabled="!modes.includes('Grayscale8')" @click="color = 'gray'">Gris</button>
              </div>
            </div>
            <label class="field">
              <span>Résolution</span>
              <select v-model.number="dpi">
                <option v-for="r in sourceCaps?.resolutions ?? []" :key="r" :value="r">{{ r }} dpi{{ r === 200 ? ' (courrier)' : r === 300 ? ' (fine)' : r >= 600 ? ' (photo, lourd)' : '' }}</option>
              </select>
            </label>
          </fieldset>
          <p class="scan-hint">
            <Icon name="info" :size="16" />
            {{ source === 'feeder' ? 'Jusqu’à 35 feuilles dans le bac, face imprimée vers le haut, haut de la page en premier.' : 'Posez la page face contre la vitre, calée dans le coin repéré par la flèche.' }}
          </p>
          <button class="btn scan-go" type="button" :disabled="scanning || !dpi" @click="scan">
            <Icon name="scan" :size="18" /> {{ scanning ? 'Numérisation en cours…' : thumbs.length ? 'Numériser d’autres pages' : 'Numériser' }}
          </button>
          <p v-if="scanError" class="notice error" role="alert">{{ scanError }}</p>
        </template>
      </section>

      <section class="card rise d3">
        <div class="card-head">
          <div>
            <h2>Pages <small v-if="thumbs.length" class="muted">· {{ thumbs.length }}</small></h2>
            <p>{{ thumbs.length ? 'Elles forment un seul PDF, dans cet ordre.' : 'Les pages numérisées s’affichent ici.' }}</p>
          </div>
          <button v-if="thumbs.length" class="btn ghost" type="button" @click="clearAll">Tout effacer</button>
        </div>
        <p v-if="notice" class="notice ok" role="status">{{ notice }} <RouterLink to="/documents" class="scan-link">Voir Documents</RouterLink></p>

        <ol v-if="thumbs.length" class="scan-pages">
          <li v-for="(src, i) in thumbs" :key="src">
            <img :src="src" :alt="`Page ${i + 1}`" />
            <span class="scan-no">{{ i + 1 }}</span>
            <button class="icon-btn danger scan-del" type="button" :title="`Retirer la page ${i + 1}`" @click="removePage(i)"><Icon name="close" :size="16" /></button>
          </li>
        </ol>

        <form v-if="thumbs.length" class="form-grid scan-form" novalidate @submit.prevent="save">
          <h3 class="full">Ranger dans Documents</h3>
          <label class="field full"><span>Titre</span><input v-model.trim="form.title" maxlength="200" placeholder="Ex. Courrier de la DGI du 12 décembre" /></label>
          <label class="field"><span>Catégorie</span><select v-model="form.category"><option v-for="(v, k) in docCategories" :key="k" :value="k">{{ v }}</option></select></label>
          <label class="field"><span>Référence <small class="muted">(n° de courrier…)</small></span><input v-model.trim="form.reference" maxlength="80" /></label>
          <label class="field"><span>Date du document</span><input v-model="form.doc_date" type="date" /></label>
          <label class="field"><span>Client</span><select v-model="form.client_id"><option value="">Aucun</option><option v-for="c in clients" :key="c.id" :value="c.id">{{ c.name }}</option></select></label>
          <label class="field"><span>Projet</span><select v-model="form.project_id"><option value="">Aucun</option><option v-for="p in projects" :key="p.id" :value="p.id">{{ p.name }}</option></select></label>
          <VisibilityPicker v-model:visibility="form.visibility" v-model:shared="shared" />
          <div v-if="progress !== null" class="full scan-progress">
            <div class="progress"><i :style="{ width: `${progress}%` }" /></div><small>Envoi… {{ progress }} %</small>
          </div>
          <p v-if="saveError" class="notice error full" role="alert">{{ saveError }}</p>
          <div class="form-actions full">
            <small v-if="pdfSize" class="muted">PDF : {{ fmtSize(pdfSize) }}</small>
            <button class="btn" type="submit" :disabled="progress !== null || !form.title || missingPeople">{{ progress !== null ? 'Envoi…' : 'Ranger le PDF' }}</button>
          </div>
        </form>
      </section>
    </div>
  </section>
</template>

<style scoped>
.scan-off { display: flex; gap: 20px; align-items: flex-start; max-width: 760px; }
.scan-off h2 { font-size: 20px; font-weight: 650; margin-bottom: 8px; }
.scan-off p { color: var(--muted); line-height: 1.55; margin-top: 6px; }
.scan-off-icon { width: 56px; height: 56px; border-radius: 18px; background: var(--tile); display: grid; place-items: center; flex: none; }
.scan-link { color: var(--blue); font-weight: 600; }
.scan-layout { display: grid; grid-template-columns: minmax(300px, 380px) minmax(0, 1fr); gap: 20px; align-items: start; }
@media (max-width: 980px) { .scan-layout { grid-template-columns: 1fr; } }
.scan-address { display: flex; gap: 10px; align-items: flex-end; }
.scan-address .field { flex: 1; }
.scan-options { display: grid; gap: 16px; margin-top: 22px; border: 0; padding: 0; min-width: 0; }
.scan-options .pills button:disabled { opacity: .4; cursor: not-allowed; }
.scan-hint { display: flex; gap: 8px; align-items: flex-start; color: var(--muted); font-size: 13.5px; line-height: 1.45; margin: 18px 0 16px; }
.scan-hint :deep(svg) { flex: none; margin-top: 1px; }
.scan-go { width: 100%; justify-content: center; }
.scan-go + .notice { margin-top: 14px; }
.scan-pages { list-style: none; display: grid; grid-template-columns: repeat(auto-fill, minmax(130px, 1fr)); gap: 14px; margin-bottom: 24px; }
.scan-pages li { position: relative; background: var(--tile); border-radius: 14px; padding: 8px; }
.scan-pages img { display: block; width: 100%; aspect-ratio: 210 / 297; object-fit: contain; background: #fff; border-radius: 8px; }
.scan-no { position: absolute; left: 14px; bottom: 14px; background: var(--night); color: #fff; font-size: 12px; font-weight: 600; border-radius: 999px; padding: 2px 9px; }
.scan-del { position: absolute; top: 12px; right: 12px; width: 32px; height: 32px; background: var(--surface); box-shadow: 0 1px 4px rgba(0, 0, 0, .12); }
.scan-form { border-top: 1px solid var(--tile-2); padding-top: 22px; }
.scan-form h3 { font-size: 17px; font-weight: 650; }
.scan-form .form-actions { align-items: center; }
.scan-progress { display: grid; gap: 6px; }
.scan-progress small { color: var(--muted); }
</style>
