<script setup lang="ts">
// Imprimer : état de l'imprimante du bureau (encres, papier) et impression d'un fichier du poste.
// Les documents de l'ERP s'impriment depuis leur page, avec le bouton Imprimer.
import { computed, onMounted, ref } from 'vue'
import Icon from '../../components/Icon.vue'
import { fmtSize } from '../../labels'
import { inkColors, inkLevel, inkName, loadAddress, pdfRoute, openPrint, reasonsText, saveAddress, type PrinterInfo } from '../../printer'
import { desktopInvoke } from '../../scanner'
import '../app/workspace.css'
import './modules.css'

const invoke = desktopInvoke()
const address = ref(loadAddress())
const info = ref<PrinterInfo | null>(null)
const checking = ref(false)
const error = ref('')
const file = ref<File | null>(null)
const fileError = ref('')

const warnings = computed(() => reasonsText(info.value?.reasons ?? []))
const stateText = computed(() => ({ idle: 'Prête', processing: 'Impression en cours', stopped: 'Arrêtée' })[info.value?.state ?? ''] ?? '')
const MAX = 50 * 1024 * 1024
const pdfText = {
  direct: 'PDF accepté directement',
  converted: 'PDF converti en images par l’application',
  none: 'PDF non accepté directement : imprimez avec Ctrl+P',
} as const

async function verify() {
  if (!invoke) return
  checking.value = true
  error.value = ''
  try {
    info.value = await invoke<PrinterInfo>('printer_info', { address: address.value.trim() })
    saveAddress(address.value)
  } catch (e) {
    info.value = null
    error.value = typeof e === 'string' ? e : 'Une erreur est survenue.'
  } finally {
    checking.value = false
  }
}

function pick(f: File | undefined | null) {
  fileError.value = ''
  file.value = null
  if (!f) return
  if (!['application/pdf', 'image/jpeg'].includes(f.type)) {
    fileError.value = `« ${f.name} » n’est ni un PDF ni une image JPEG. Ouvrez-le avec son logiciel puis imprimez avec Ctrl+P.`
    return
  }
  if (f.size > MAX) {
    fileError.value = `« ${f.name} » pèse ${fmtSize(f.size)} : 50 Mo au plus.`
    return
  }
  file.value = f
}

const printFile = () => file.value && openPrint({ title: file.value.name.replace(/\.[^.]+$/, ''), file: file.value })

onMounted(verify)
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Imprimer</h1>
        <p>L’imprimante du bureau : encres, papier, et impression directe sans passer par Windows.</p>
      </div>
    </header>

    <section v-if="!invoke" class="card pr-off rise d2">
      <span class="pr-off-icon"><Icon name="printer" :size="28" /></span>
      <div>
        <h2>L’impression directe se fait depuis l’application de bureau</h2>
        <p>
          Dans l’application <b>CIACEMS ERP</b> installée sur le poste de l’assistante, un bouton <b>Imprimer</b> apparaît sur les documents,
          les factures et les lettres, et cette page affiche l’état de l’imprimante.
        </p>
        <p>Depuis un navigateur : ouvrez le PDF puis imprimez avec <b>Ctrl+P</b> (l’imprimante doit être installée dans Windows).</p>
      </div>
    </section>

    <div v-else class="pr-layout">
      <section class="card rise d2">
        <div class="card-head">
          <div>
            <h2>Imprimante</h2>
            <p v-if="info">{{ info.make_and_model || 'Imprimante du bureau' }} · {{ stateText }}</p>
            <p v-else-if="checking">Recherche de l’imprimante…</p>
          </div>
          <button class="btn ghost" type="button" :disabled="checking" @click="verify"><Icon name="refresh" :size="16" /> Actualiser</button>
        </div>
        <form class="pr-address" @submit.prevent="verify">
          <label class="field"><span>Adresse sur le réseau du bureau</span><input v-model="address" inputmode="decimal" autocomplete="off" spellcheck="false" /></label>
          <button class="btn ghost" type="submit" :disabled="checking">Vérifier</button>
        </form>
        <p v-if="error" class="notice error" role="alert">{{ error }}</p>
        <template v-if="info">
          <p v-for="w in warnings" :key="w" class="notice error">{{ w }}</p>
          <ul v-if="info.inks.length" class="pr-inks" aria-label="Niveaux d’encre">
            <li v-for="ink in info.inks" :key="ink.name">
              <span>{{ inkName(ink.name) }}</span>
              <span class="pr-bar"><i :style="{ width: `${Math.max(ink.level, 0)}%`, background: `linear-gradient(90deg, ${inkColors(ink.color).join(', ')})` }" /></span>
              <b>{{ inkLevel(ink.level) }}</b>
            </li>
          </ul>
          <p class="pr-muted">
            {{ info.color ? 'Couleur ou noir et blanc' : 'Noir et blanc' }} · {{ info.duplex ? 'recto verso possible' : 'recto seulement' }}
            · {{ pdfText[pdfRoute(info.formats)] }}
          </p>
        </template>
      </section>

      <section class="card rise d3">
        <div class="card-head">
          <div>
            <h2>Imprimer un fichier du poste</h2>
            <p>Un PDF ou une image JPEG enregistré sur cet ordinateur.</p>
          </div>
        </div>
        <label class="pr-drop" :class="{ has: file }">
          <input type="file" accept="application/pdf,.pdf,image/jpeg,.jpg,.jpeg" class="sr" @change="pick(($event.target as HTMLInputElement).files?.[0])" />
          <Icon :name="file ? 'check' : 'file'" :size="24" />
          <b>{{ file ? file.name : 'Choisir un fichier' }}</b>
          <small>{{ file ? fmtSize(file.size) : 'PDF ou JPEG · 50 Mo au plus' }}</small>
        </label>
        <p v-if="fileError" class="notice error" role="alert">{{ fileError }}</p>
        <button class="btn pr-go" type="button" :disabled="!file || !info" @click="printFile"><Icon name="printer" :size="18" /> Imprimer</button>
        <p class="pr-muted pr-tip">
          Pour un document de l’ERP, utilisez son bouton <Icon name="printer" :size="14" /> dans
          <RouterLink to="/documents" class="pr-link">Documents</RouterLink>, <RouterLink to="/ventes" class="pr-link">Ventes</RouterLink> ou
          <RouterLink to="/modeles" class="pr-link">Nouveau document</RouterLink>.
        </p>
      </section>
    </div>
  </section>
</template>

<style scoped>
.pr-off { display: flex; gap: 20px; align-items: flex-start; max-width: 760px; }
.pr-off h2 { font-size: 20px; font-weight: 650; margin-bottom: 8px; }
.pr-off p { color: var(--muted); line-height: 1.55; margin-top: 6px; }
.pr-off-icon { width: 56px; height: 56px; border-radius: 18px; background: var(--tile); display: grid; place-items: center; flex: none; }
.pr-layout { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 20px; align-items: start; }
@media (max-width: 980px) { .pr-layout { grid-template-columns: 1fr; } }
.pr-address { display: flex; gap: 10px; align-items: flex-end; margin-bottom: 16px; }
.pr-address .field { flex: 1; }
.pr-inks { list-style: none; display: grid; gap: 10px; margin: 6px 0 16px; }
.pr-inks li { display: grid; grid-template-columns: 80px 1fr minmax(48px, auto); gap: 12px; align-items: center; font-size: 14.5px; }
.pr-inks b { text-align: right; font-weight: 600; }
.pr-bar { height: 12px; border-radius: 999px; background: var(--tile); overflow: hidden; }
.pr-bar i { display: block; height: 100%; border-radius: 999px; }
.pr-muted { color: var(--muted); font-size: 13.5px; line-height: 1.5; }
.pr-drop {
  display: grid; justify-items: center; gap: 6px; padding: 26px 20px; border-radius: 22px; border: 2px dashed var(--tile-2);
  background: var(--tile); text-align: center; cursor: pointer; margin-bottom: 14px;
}
.pr-drop.has { border-style: solid; border-color: var(--ok); background: #eaf6ef; }
.pr-drop:focus-within { outline: 3px solid rgba(44, 133, 198, .35); outline-offset: 2px; }
.pr-drop b { overflow-wrap: anywhere; }
.pr-drop small { color: var(--muted); }
.pr-go { width: 100%; justify-content: center; }
.pr-tip { margin-top: 14px; }
.pr-link { color: var(--blue); font-weight: 600; }
</style>
