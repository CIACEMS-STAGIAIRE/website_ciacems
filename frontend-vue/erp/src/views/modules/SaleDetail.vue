<script setup lang="ts">
// Une pièce de vente : contenu, état, actions (émettre, paiements, avoir, FNE), historique.
import { computed, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import { fmtDate, fmtTime } from '../../labels'
import { openPrint } from '../../printer'
import { desktopInvoke } from '../../scanner'
import { eventLabel, fcfa, kindLabel, methods, parseAmount, qtyText, saleState, type SaleDetail } from '../../sales'
import { currentUser } from '../../session'
import '../app/workspace.css'
import './modules.css'

const props = defineProps<{ id: string }>()
const router = useRouter()
const data = ref<SaleDetail | null>(null)
const error = ref('')
const notice = ref('')
const busy = ref(false)

async function load() {
  error.value = ''
  try {
    data.value = await api<SaleDetail>(`/sales/${props.id}`)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Pièce introuvable.'
  }
}
onMounted(load)
watch(() => props.id, load)

const doc = computed(() => data.value?.document)
const role = computed(() => currentUser.value!.role)
const draft = computed(() => doc.value?.status === 'brouillon')
const canIssue = computed(() => (doc.value?.kind === 'devis' ? true : role.value === 'direction'))
const state = computed(() => (doc.value ? saleState(doc.value) : ['', '']))
const pdfUrl = computed(() => `/api/sales/${props.id}/pdf`)
const canPrint = desktopInvoke() !== null
const listUrl = computed(() => `/ventes?vue=${doc.value?.kind === 'devis' ? 'devis' : doc.value?.kind === 'avoir' ? 'avoirs' : 'factures'}`)

async function act(fn: () => Promise<unknown>, done: string) {
  busy.value = true
  error.value = ''
  notice.value = ''
  try {
    await fn()
    notice.value = done
    await load()
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Action impossible.'
  } finally {
    busy.value = false
  }
}

async function issue() {
  const what = doc.value!.kind === 'devis' ? 'ce devis' : doc.value!.kind === 'avoir' ? 'cet avoir' : 'cette facture'
  if (!confirm(`Émettre ${what} ? Il reçoit son numéro et ne pourra plus être modifié.`)) return
  let number = ''
  const label = kindLabel[doc.value!.kind]
  await act(async () => {
    number = (await api<{ number: string }>(`/sales/${props.id}/issue`, { method: 'POST' })).number
  }, '')
  if (number) notice.value = `${label} émis${doc.value!.kind === 'facture' ? 'e' : ''} sous le numéro ${number}.`
}
async function removeDraft() {
  if (!confirm('Supprimer ce brouillon ?')) return
  busy.value = true
  try {
    await api(`/sales/${props.id}`, { method: 'DELETE' })
    await router.push(listUrl.value)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Suppression impossible.'
  } finally {
    busy.value = false
  }
}
const setStatus = (status: string, done: string) => act(() => api(`/sales/${props.id}/status`, { body: { status } }), done)
async function toInvoice() {
  busy.value = true
  try {
    const r = await api<{ id: string }>(`/sales/${props.id}/invoice`, { method: 'POST' })
    await router.push(`/ventes/${r.id}/modifier`)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Transformation impossible.'
  } finally {
    busy.value = false
  }
}
async function creditNote() {
  if (!confirm('Préparer un avoir sur cette facture ? Il reprend toutes ses lignes ; vous pourrez en retirer pour un avoir partiel.')) return
  busy.value = true
  try {
    const r = await api<{ id: string }>(`/sales/${props.id}/credit-note`, { method: 'POST' })
    await router.push(`/ventes/${r.id}/modifier`)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Avoir impossible.'
  } finally {
    busy.value = false
  }
}

// Paiement.
const payOpen = ref(false)
const pay = ref({ amount: '', paid_on: '', method: 'virement', note: '' })
const payError = ref('')
function openPay() {
  pay.value = { amount: String(doc.value?.remaining ?? ''), paid_on: new Date().toISOString().slice(0, 10), method: 'virement', note: '' }
  payError.value = ''
  payOpen.value = true
}
async function savePay() {
  payError.value = ''
  const amount = parseAmount(pay.value.amount)
  if (!(amount > 0)) {
    payError.value = 'Montant invalide.'
    return
  }
  try {
    await api(`/sales/${props.id}/payments`, { body: { ...pay.value, amount } })
    payOpen.value = false
    notice.value = `Paiement de ${fcfa(amount)} enregistré.`
    await load()
  } catch (e) {
    payError.value = e instanceof ApiError ? e.message : 'Enregistrement impossible.'
  }
}
async function removePay(id: string, amount: number) {
  if (!confirm(`Supprimer le paiement de ${fcfa(amount)} ? Il reste dans l’historique.`)) return
  await act(() => api(`/sales/${props.id}/payments/${id}`, { method: 'DELETE' }), 'Paiement supprimé.')
}

// Référence FNE (saisie à la main tant que la plateforme de la DGI n'est pas connectée).
const fneOpen = ref(false)
const fne = ref('')
function openFne() {
  fne.value = doc.value?.fne_reference ?? ''
  fneOpen.value = true
}
async function saveFne() {
  fneOpen.value = false
  await act(() => api(`/sales/${props.id}/fne`, { method: 'PUT', body: { reference: fne.value } }), fne.value.trim() ? 'Référence FNE enregistrée.' : 'Référence FNE retirée.')
}
</script>

<template>
  <section>
    <RouterLink :to="listUrl" class="back rise d1"><Icon name="left" :size="16" /> Ventes</RouterLink>
    <p v-if="error && !data" class="notice error" role="alert">{{ error }}</p>

    <template v-if="doc && data">
      <header class="page-head rise d1">
        <div>
          <h1>{{ kindLabel[doc.kind] }} {{ doc.number ?? '(brouillon)' }}</h1>
          <p>
            {{ doc.client_name }}<template v-if="doc.subject"> · {{ doc.subject }}</template>
            <template v-if="doc.source_number">
              · {{ doc.kind === 'avoir' ? 'sur la facture' : 'issue du devis' }}
              <RouterLink :to="`/ventes/${doc.source_id}`">{{ doc.source_number }}</RouterLink>
            </template>
          </p>
        </div>
        <div class="head-actions">
          <a :href="pdfUrl" target="_blank" rel="noopener" class="btn ghost"><Icon name="download" :size="18" /> PDF</a>
          <button v-if="canPrint" type="button" class="btn ghost" @click="openPrint({ title: `${kindLabel[doc!.kind]} ${doc!.number ?? '(brouillon)'}`, url: pdfUrl })"><Icon name="printer" :size="18" /> Imprimer</button>
          <template v-if="draft">
            <button type="button" class="btn ghost" :disabled="busy" @click="removeDraft"><Icon name="close" :size="18" /> Supprimer</button>
            <RouterLink :to="`/ventes/${doc.id}/modifier`" class="btn ghost"><Icon name="pen" :size="18" /> Modifier</RouterLink>
            <button v-if="canIssue" type="button" class="btn" :disabled="busy" @click="issue"><Icon name="check" :size="18" /> Émettre</button>
          </template>
          <template v-else-if="doc.kind === 'devis'">
            <button v-if="doc.status !== 'refuse'" type="button" class="btn" :disabled="busy" @click="toInvoice"><Icon name="file" :size="18" /> Transformer en facture</button>
          </template>
          <template v-else-if="doc.kind === 'facture'">
            <button type="button" class="btn ghost" :disabled="busy" @click="creditNote">Faire un avoir</button>
            <button v-if="(doc.remaining ?? 0) > 0" type="button" class="btn" :disabled="busy" @click="openPay"><Icon name="plus" :size="18" /> Paiement reçu</button>
          </template>
        </div>
      </header>

      <p v-if="error" class="notice error" role="alert">{{ error }}</p>
      <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>
      <p v-if="draft && !canIssue" class="notice info">Brouillon prêt : seul le directeur général émet les factures et les avoirs.</p>

      <div class="detail">
        <section class="card paper rise d2">
          <div class="parties">
            <div>
              <small>Client</small>
              <strong>{{ doc.client.name }}</strong>
              <span v-if="doc.client.contact_name">{{ doc.client.contact_name }}</span>
              <span v-if="doc.client.address">{{ doc.client.address }}</span>
              <span v-if="doc.client.city">{{ doc.client.city }}</span>
              <span v-if="doc.client.tax_id">Compte contribuable : {{ doc.client.tax_id }}</span>
            </div>
            <dl>
              <div><dt>Date</dt><dd>{{ fmtDate(doc.issue_date, true) }}</dd></div>
              <div v-if="doc.kind !== 'avoir'"><dt>{{ doc.kind === 'devis' ? 'Valable jusqu’au' : 'Échéance' }}</dt><dd :class="{ late: doc.overdue }">{{ fmtDate(doc.due_date, true) }}</dd></div>
              <div v-if="doc.project_name"><dt>Projet</dt><dd><RouterLink :to="`/projets/${doc.project_id}`">{{ doc.project_name }}</RouterLink></dd></div>
            </dl>
          </div>
          <div class="table-wrap">
            <table class="data compact">
              <thead><tr><th>Désignation</th><th class="num">Qté</th><th class="num">P.U. HT</th><th class="num">Rem.</th><th class="num">TVA</th><th class="num">Montant HT</th></tr></thead>
              <tbody>
                <tr v-for="l in data.lines" :key="l.id">
                  <td class="desc">{{ l.description }}</td>
                  <td class="num">{{ qtyText(l.quantity) }} {{ l.unit ?? '' }}</td>
                  <td class="num">{{ fcfa(l.unit_price) }}</td>
                  <td class="num">{{ l.discount_pct ? `${l.discount_pct} %` : '—' }}</td>
                  <td class="num">{{ l.tva_rate }} %</td>
                  <td class="num">{{ fcfa(l.total_ht ?? 0) }}</td>
                </tr>
              </tbody>
            </table>
          </div>
          <dl class="totals">
            <div><dt>Total HT</dt><dd>{{ fcfa(data.totals.ht) }}</dd></div>
            <div v-for="r in data.totals.by_rate" :key="r.rate">
              <dt>{{ r.rate ? `TVA ${r.rate} % sur ${fcfa(r.base)}` : `Exonéré de TVA (${fcfa(r.base)})` }}</dt><dd>{{ fcfa(r.tva) }}</dd>
            </div>
            <div class="ttc"><dt>Total TTC</dt><dd>{{ fcfa(data.totals.ttc) }}</dd></div>
          </dl>
          <p class="words">Soit {{ data.amount_in_words }} francs CFA.</p>
          <div v-if="doc.terms || doc.notes" class="texts">
            <p v-if="doc.terms"><small>Conditions</small>{{ doc.terms }}</p>
            <p v-if="doc.notes"><small>Mentions</small>{{ doc.notes }}</p>
          </div>
        </section>

        <aside class="side">
          <section class="card rise d2">
            <div class="state-line"><span class="status" :class="state[1]">{{ state[0] }}</span></div>
            <template v-if="doc.kind === 'devis' && !draft">
              <div class="choice">
                <button v-if="doc.status !== 'accepte'" type="button" class="btn ghost small" :disabled="busy" @click="setStatus('accepte', 'Devis marqué accepté.')">Accepté</button>
                <button v-if="doc.status !== 'refuse'" type="button" class="btn ghost small" :disabled="busy" @click="setStatus('refuse', 'Devis marqué refusé.')">Refusé</button>
                <button v-if="doc.status !== 'emis'" type="button" class="btn ghost small" :disabled="busy" @click="setStatus('emis', 'Devis remis en attente.')">En attente</button>
              </div>
              <ul v-if="data.invoices.length" class="links">
                <li v-for="f in data.invoices" :key="f.id"><RouterLink :to="`/ventes/${f.id}`">Facture {{ f.number ?? '(brouillon)' }}</RouterLink> · {{ fcfa(f.total_ttc) }}</li>
              </ul>
            </template>
            <template v-if="doc.kind === 'facture' && !draft">
              <dl class="money">
                <div><dt>Total TTC</dt><dd>{{ fcfa(doc.total_ttc) }}</dd></div>
                <div v-if="doc.credited"><dt>Avoirs</dt><dd>− {{ fcfa(doc.credited) }}</dd></div>
                <div><dt>Payé</dt><dd>− {{ fcfa(doc.paid) }}</dd></div>
                <div class="rest"><dt>Reste à payer</dt><dd>{{ fcfa(doc.remaining) }}</dd></div>
              </dl>
            </template>
            <div v-if="doc.fne_status" class="fne">
              <div>
                <small>Facture normalisée (FNE)</small>
                <strong v-if="doc.fne_reference">{{ doc.fne_reference }}</strong>
                <span v-else class="warn-text">À certifier</span>
              </div>
              <button type="button" class="btn ghost small" :disabled="busy" @click="openFne">{{ doc.fne_reference ? 'Modifier' : 'Saisir la référence' }}</button>
            </div>
          </section>

          <section v-if="doc.kind === 'facture' && !draft" class="card rise d3">
            <div class="card-head"><h2>Paiements</h2></div>
            <p v-if="!data.payments.length" class="empty small">Aucun paiement reçu.</p>
            <ul v-else class="pays">
              <li v-for="p in data.payments" :key="p.id">
                <div>
                  <strong>{{ fcfa(p.amount) }}</strong>
                  <small>{{ fmtDate(p.paid_on, true) }} · {{ methods[p.method] ?? p.method }}<template v-if="p.note"> · {{ p.note }}</template></small>
                </div>
                <button type="button" class="icon-btn danger" aria-label="Supprimer ce paiement" @click="removePay(p.id, p.amount)"><Icon name="close" :size="16" /></button>
              </li>
            </ul>
            <ul v-if="data.credit_notes.length" class="links">
              <li v-for="a in data.credit_notes" :key="a.id">
                <RouterLink :to="`/ventes/${a.id}`">Avoir {{ a.number ?? '(brouillon)' }}</RouterLink> · {{ fcfa(a.total_ttc) }}
              </li>
            </ul>
          </section>

          <section class="card rise d4">
            <div class="card-head"><h2>Historique</h2></div>
            <ol class="history">
              <li v-for="(e, i) in data.events" :key="i">
                <strong>{{ eventLabel[e.action] ?? e.action }}<template v-if="e.detail"> — {{ e.detail }}</template></strong>
                <small>{{ fmtDate(e.at, true) }} à {{ fmtTime(e.at) }}<template v-if="e.by"> · {{ e.by }}</template></small>
              </li>
            </ol>
          </section>
        </aside>
      </div>
    </template>

    <Modal :open="payOpen" title="Paiement reçu" @close="payOpen = false">
      <form class="form" novalidate @submit.prevent="savePay">
        <label class="field"><span>Montant (FCFA)</span><input v-model="pay.amount" inputmode="numeric" required /><small>Reste à payer : {{ fcfa(doc?.remaining) }}</small></label>
        <label class="field"><span>Date</span><input v-model="pay.paid_on" type="date" required /></label>
        <label class="field">
          <span>Mode</span>
          <select v-model="pay.method"><option v-for="(l, k) in methods" :key="k" :value="k">{{ l }}</option></select>
        </label>
        <label class="field"><span>Note <em>(n° de chèque, référence du virement…)</em></span><input v-model="pay.note" maxlength="300" /></label>
        <p v-if="payError" class="notice error" role="alert">{{ payError }}</p>
        <div class="form-actions">
          <button type="button" class="btn ghost" @click="payOpen = false">Annuler</button>
          <button class="btn" type="submit">Enregistrer</button>
        </div>
      </form>
    </Modal>

    <Modal :open="fneOpen" title="Référence FNE" @close="fneOpen = false">
      <form class="form" novalidate @submit.prevent="saveFne">
        <label class="field">
          <span>Référence de la facture normalisée</span>
          <input v-model="fne" maxlength="100" placeholder="Telle que donnée par la plateforme de la DGI" />
          <small>Laissez vide pour la retirer. La connexion directe à la DGI viendra plus tard.</small>
        </label>
        <div class="form-actions">
          <button type="button" class="btn ghost" @click="fneOpen = false">Annuler</button>
          <button class="btn" type="submit">Enregistrer</button>
        </div>
      </form>
    </Modal>
  </section>
</template>

<style scoped>
.head-actions { display: flex; gap: 10px; flex-wrap: wrap; align-items: center; }
.head-actions .btn { text-decoration: none; gap: 8px; }
.page-head p a { color: inherit; font-weight: 600; }
.detail { display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 18px; align-items: start; }
.side { display: grid; gap: 18px; }
.parties { display: flex; justify-content: space-between; gap: 20px; flex-wrap: wrap; margin-bottom: 18px; }
.parties > div { display: grid; gap: 3px; font-size: 14px; color: var(--muted); }
.parties small, .texts small, .fne small { display: block; font-size: 12px; text-transform: uppercase; letter-spacing: .06em; color: var(--muted); }
.parties strong { color: var(--ink); font-size: 17px; }
.parties dl { display: grid; gap: 6px; font-size: 14px; }
.parties dl div { display: flex; gap: 12px; justify-content: space-between; }
.parties dt { color: var(--muted); }
.data.compact { min-width: 600px; }
.data.compact td { padding: 10px 12px; }
.desc { white-space: pre-line; }
.totals { margin: 16px 0 0 auto; max-width: 380px; display: grid; gap: 6px; font-variant-numeric: tabular-nums; }
.totals div, .money div { display: flex; justify-content: space-between; gap: 20px; font-size: 14px; color: var(--muted); }
.totals dd, .money dd { color: var(--ink); white-space: nowrap; }
.totals .ttc { background: var(--night); border-radius: 14px; padding: 12px 14px; margin-top: 6px; font-weight: 600; font-size: 16px; }
.totals .ttc dt, .totals .ttc dd { color: #fff; }
.words { margin-top: 14px; font-size: 14px; color: var(--muted); }
.texts { margin-top: 16px; display: grid; gap: 10px; font-size: 14px; white-space: pre-line; }
.state-line { margin-bottom: 14px; }
.choice { display: flex; gap: 8px; flex-wrap: wrap; }
.money { display: grid; gap: 8px; font-variant-numeric: tabular-nums; }
.money .rest { border-top: 1px solid var(--line); padding-top: 8px; font-weight: 600; }
.money .rest dt, .money .rest dd { color: var(--ink); }
.fne { display: flex; justify-content: space-between; align-items: center; gap: 12px; margin-top: 16px; padding-top: 14px; border-top: 1px solid var(--line); font-size: 14px; }
.fne strong { display: block; margin-top: 2px; }
.warn-text { color: #8a5a00; font-weight: 500; }
.pays { list-style: none; display: grid; gap: 8px; padding: 0; }
.pays li { display: flex; justify-content: space-between; align-items: center; gap: 10px; background: var(--frame); border-radius: 14px; padding: 10px 12px; }
.pays strong { display: block; font-variant-numeric: tabular-nums; }
.pays small { color: var(--muted); font-size: 13px; }
.links { list-style: none; padding: 0; margin-top: 12px; display: grid; gap: 6px; font-size: 14px; color: var(--muted); }
.links a { color: var(--ink); font-weight: 600; }
.history { list-style: none; padding: 0; display: grid; gap: 12px; }
.history li { display: grid; gap: 2px; font-size: 14px; border-left: 2px solid var(--tile-2); padding-left: 12px; }
.history strong { font-weight: 500; }
.history small { color: var(--muted); font-size: 12.5px; }
.empty.small { font-size: 14px; padding: 6px 0; }
.form { display: grid; gap: 16px; }
.field em { font-style: normal; color: var(--muted); font-weight: 400; }
@media (max-width: 1100px) {
  .detail { grid-template-columns: 1fr; }
}
</style>
