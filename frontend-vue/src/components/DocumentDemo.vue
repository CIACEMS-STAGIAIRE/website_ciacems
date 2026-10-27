<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import gsap from 'gsap'

const steps = [
  { label: 'Réception', title: 'Un document arrive', text: 'Une facture fournisseur fictive est déposée dans l’espace de traitement. Aucun fichier réel n’est utilisé dans cette démonstration.' },
  { label: 'Extraction', title: 'Les informations utiles sont extraites', text: 'Le traitement repère quelques champs et propose une valeur pour chacun. À ce stade, rien n’est encore enregistré.' },
  { label: 'Contrôle', title: 'Un champ est signalé', text: 'Des règles de cohérence vérifient les valeurs. Ici, le total TTC ne correspond pas au montant HT augmenté de la TVA.' },
  { label: 'Validation', title: 'Une personne habilitée décide', text: 'Le champ signalé est soumis à un agent dont le rôle l’autorise à valider. Il compare avec le document et confirme la correction.' },
  { label: 'Enregistrement', title: 'L’enregistrement est préparé', text: 'Les données validées sont prêtes à rejoindre l’application métier, avec la trace de qui a validé quoi.' }
]
const fields = [
  { id: 'supplier', label: 'Fournisseur', value: 'Fournitures Exemple SARL' },
  { id: 'number', label: 'N° de facture', value: 'FAC-2026-0147' },
  { id: 'date', label: 'Date', value: '14/03/2026' },
  { id: 'ht', label: 'Montant HT', value: '850 000 FCFA' },
  { id: 'tva', label: 'TVA 18 %', value: '153 000 FCFA' },
  { id: 'ttc', label: 'Total TTC', value: '1 030 000 FCFA' }
]
const corrected = '1 003 000 FCFA'

const step = ref(0)
const validated = ref(false)
const panel = ref<HTMLElement>()
const current = computed(() => steps[step.value]!)
const ttc = computed(() => validated.value ? corrected : fields[5]!.value)

function go(index: number) {
  step.value = Math.min(Math.max(index, 0), steps.length - 1)
}
function validate() {
  validated.value = true
  go(4)
}
function restart() {
  validated.value = false
  go(0)
}
function onStepsKey(event: KeyboardEvent, index: number) {
  const next = event.key === 'ArrowRight' || event.key === 'ArrowDown' ? index + 1 : event.key === 'ArrowLeft' || event.key === 'ArrowUp' ? index - 1 : -1
  if (next < 0 || next >= steps.length) return
  event.preventDefault()
  go(next)
  const buttons = (event.currentTarget as HTMLElement).closest('ol')?.querySelectorAll<HTMLButtonElement>('button')
  buttons?.[next]?.focus()
}

watch(step, async () => {
  await nextTick()
  if (!panel.value || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return
  gsap.fromTo(panel.value, { opacity: 0, y: 8 }, { opacity: 1, y: 0, duration: 0.25, ease: 'power1.out', clearProps: 'all' })
})
</script>

<template>
  <div class="doc-demo">
    <div class="doc-demo-head">
      <p class="mono">Démonstration illustrative · données fictives</p>
      <p class="doc-demo-note">Aucun appel à un service d’IA, aucun envoi : tout se passe dans cette page.</p>
    </div>

    <ol class="doc-steps" aria-label="Étapes du traitement">
      <li v-for="(item, i) in steps" :key="item.label">
        <button type="button" :aria-current="step === i ? 'step' : undefined" :class="{ done: i < step }" @click="go(i)" @keydown="onStepsKey($event, i)">
          <span class="mono">0{{ i + 1 }}</span>{{ item.label }}
        </button>
      </li>
    </ol>

    <div class="doc-stage">
      <figure class="doc-paper" :class="`at-${step}`" aria-label="Facture fictive">
        <figcaption class="mono">Facture · exemple fictif</figcaption>
        <p class="doc-paper-from">Fournitures Exemple SARL<br><span>Abidjan · NCC 0000000 X</span></p>
        <dl>
          <div v-for="field in fields" :key="field.id" :class="{ picked: step >= 1, flagged: field.id === 'ttc' && step >= 2 && !validated, fixed: field.id === 'ttc' && validated }">
            <dt>{{ field.label }}</dt>
            <dd>{{ field.id === 'ttc' ? ttc : field.value }}</dd>
          </div>
        </dl>
        <p class="doc-paper-foot">Document de démonstration, sans valeur.</p>
      </figure>

      <div ref="panel" class="doc-panel" aria-live="polite">
        <p class="doc-panel-step mono">Étape {{ step + 1 }} sur {{ steps.length }}</p>
        <h3>{{ current.title }}</h3>
        <p>{{ current.text }}</p>

        <table v-if="step === 1 || step === 2" class="doc-table">
          <caption class="sr-only">Champs extraits du document</caption>
          <thead><tr><th scope="col">Champ</th><th scope="col">Valeur proposée</th><th scope="col">État</th></tr></thead>
          <tbody>
            <tr v-for="field in fields" :key="field.id" :class="{ warn: step === 2 && field.id === 'ttc' }">
              <th scope="row">{{ field.label }}</th>
              <td>{{ field.value }}</td>
              <td>{{ step === 2 ? (field.id === 'ttc' ? 'À vérifier' : 'Cohérent') : 'Proposé' }}</td>
            </tr>
          </tbody>
        </table>

        <div v-if="step === 3" class="doc-check">
          <p><strong>Total TTC lu :</strong> 1 030 000 FCFA</p>
          <p><strong>Attendu :</strong> 850 000 + 153 000 = 1 003 000 FCFA</p>
          <p class="doc-role">Rôle requis : agent comptable. Les autres profils consultent sans pouvoir valider.</p>
          <button v-if="!validated" type="button" class="button gold" @click="validate">Valider la correction <span aria-hidden="true">✓</span></button>
          <p v-else class="doc-ok">Correction validée.</p>
        </div>

        <div v-if="step === 4" class="doc-record">
          <template v-if="validated">
            <dl>
              <div><dt>Destination</dt><dd>Module achats (application fictive)</dd></div>
              <div><dt>Facture</dt><dd>FAC-2026-0147 · 1 003 000 FCFA TTC</dd></div>
              <div><dt>Validé par</dt><dd>Agent comptable · rôle habilité</dd></div>
              <div><dt>Statut</dt><dd>Prêt à enregistrer · aucun envoi effectué</dd></div>
            </dl>
          </template>
          <p v-else class="doc-blocked">Enregistrement bloqué : le total TTC n’a pas encore été validé. <button type="button" class="text-link" @click="go(3)">Revenir à la validation</button></p>
        </div>

        <div class="doc-nav">
          <button type="button" class="button outline" :disabled="step === 0" @click="go(step - 1)">Précédent</button>
          <button v-if="step < steps.length - 1" type="button" class="button outline" @click="go(step + 1)">Étape suivante <span aria-hidden="true">→</span></button>
          <button v-else type="button" class="button outline" @click="restart">Recommencer</button>
        </div>
      </div>
    </div>
  </div>
</template>
