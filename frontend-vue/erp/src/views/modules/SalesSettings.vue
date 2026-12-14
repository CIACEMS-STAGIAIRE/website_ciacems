<script setup lang="ts">
// Paramètres de facturation : l'entreprise telle qu'elle apparaît sur les devis et factures.
import { onMounted, ref } from 'vue'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import type { Company } from '../../sales'
import '../app/workspace.css'
import './modules.css'

const form = ref<Company | null>(null)
const saving = ref(false)
const error = ref('')
const notice = ref('')

onMounted(async () => {
  try {
    form.value = await api<Company>('/sales/settings')
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Chargement impossible.'
  }
})

async function save() {
  if (!form.value) return
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    await api('/sales/settings', { method: 'PUT', body: form.value })
    notice.value = 'Paramètres enregistrés. Ils s’appliquent aux pièces émises à partir de maintenant ; les pièces déjà émises gardent leur en-tête.'
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Enregistrement impossible.'
  } finally {
    saving.value = false
  }
}

const identity: [keyof Company, string, number, string?][] = [
  ['company_name', 'Nom commercial', 120],
  ['legal_name', 'Raison sociale complète', 200],
  ['legal_form', 'Forme juridique', 80],
  ['share_capital', 'Capital social', 60, '1 000 000 FCFA'],
  ['rccm', 'RCCM', 60],
  ['tax_id', 'Compte contribuable', 40],
  ['tax_regime', 'Régime d’imposition', 80, 'Réel normal, réel simplifié…'],
  ['tax_office', 'Centre des impôts', 120],
]
const contact: [keyof Company, string, number, string?][] = [
  ['address', 'Siège social', 240],
  ['phone', 'Téléphone', 60],
  ['email', 'E-mail', 254],
  ['website', 'Site web', 120],
  ['signatory_name', 'Signataire', 120],
  ['signatory_title', 'Fonction du signataire', 120],
  ['bank_name', 'Banque', 120],
  ['bank_account', 'RIB', 80],
]
</script>

<template>
  <section>
    <RouterLink to="/ventes" class="back rise d1"><Icon name="left" :size="16" /> Ventes</RouterLink>
    <header class="page-head rise d1">
      <div>
        <h1>Paramètres de facturation</h1>
        <p>L’en-tête, le pied de page et les conditions par défaut des devis et factures.</p>
      </div>
    </header>
    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <form v-if="form" class="settings" novalidate @submit.prevent="save">
      <section class="card rise d2">
        <div class="card-head"><div><h2>Identité légale</h2><p>Imprimée en pied de page de chaque pièce.</p></div></div>
        <div class="grid">
          <label v-for="[k, label, max, ph] in identity" :key="k" class="field">
            <span>{{ label }}</span>
            <input v-model="(form[k] as string)" :maxlength="max" :placeholder="ph" :required="k === 'company_name'" />
          </label>
        </div>
      </section>
      <section class="card rise d3">
        <div class="card-head"><div><h2>Coordonnées, signature et banque</h2><p>Le RIB est imprimé sur les devis et factures.</p></div></div>
        <div class="grid">
          <label v-for="[k, label, max, ph] in contact" :key="k" class="field" :class="{ full: k === 'address' }">
            <span>{{ label }}</span>
            <input v-model="(form[k] as string)" :maxlength="max" :placeholder="ph" />
          </label>
        </div>
      </section>
      <section class="card rise d4">
        <div class="card-head"><div><h2>Par défaut</h2><p>Repris dans chaque nouveau devis ou facture, modifiables pièce par pièce.</p></div></div>
        <div class="grid">
          <label class="field"><span>Délai de paiement (jours)</span><input v-model.number="form.payment_days" type="number" min="0" max="365" /></label>
          <label class="field"><span>Validité des devis (jours)</span><input v-model.number="form.quote_validity_days" type="number" min="1" max="365" /></label>
          <label class="field full"><span>Conditions</span><textarea v-model="form.default_terms" rows="3" maxlength="2000" placeholder="Ex. Paiement par virement à 30 jours. Pénalités de retard…" /></label>
          <label class="field full"><span>Mentions</span><textarea v-model="form.default_notes" rows="2" maxlength="2000" /></label>
        </div>
      </section>
      <div class="form-actions">
        <button class="btn" type="submit" :disabled="saving || !form.company_name">{{ saving ? 'Enregistrement…' : 'Enregistrer' }}</button>
      </div>
    </form>
  </section>
</template>

<style scoped>
.settings { display: grid; gap: 18px; }
.grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
.grid .full { grid-column: 1 / -1; }
@media (max-width: 760px) {
  .grid { grid-template-columns: 1fr; }
}
</style>
