<script setup lang="ts">
// Préparer un devis, une facture ou un avoir (brouillon) : client, objet, dates, lignes.
// Le serveur recalcule tout ; les totaux affichés ici sont un aperçu.
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import {
  fcfa,
  group,
  kindLabel,
  lineHt,
  parseAmount,
  parseQty,
  previewTotals,
  qtyText,
  TVA_RATES,
  tvaLabel,
  type SaleDetail,
  type SaleKind,
  type SaleLine,
} from '../../sales'
import type { Client, Project } from '../../types'
import '../app/workspace.css'
import './modules.css'

const props = defineProps<{ id?: string }>()
const route = useRoute()
const router = useRouter()

interface EditLine {
  key: number
  description: string
  qty: string
  unit: string
  price: string
  discount: number
  tva: number
}
let keys = 0
const newLine = (): EditLine => ({ key: ++keys, description: '', qty: '1', unit: '', price: '', discount: 0, tva: 18 })

const kind = ref<SaleKind>(route.query.type === 'devis' ? 'devis' : 'facture')
const number = ref<string | null>(null)
const sourceNumber = ref<string | null>(null)
const clientId = ref(typeof route.query.client === 'string' ? route.query.client : '')
const projectId = ref('')
const subject = ref('')
const issueDate = ref('')
const dueDate = ref('')
const terms = ref('')
const notes = ref('')
const lines = ref<EditLine[]>([newLine()])

const clients = ref<Client[]>([])
const projects = ref<Project[]>([])
const loading = ref(true)
const saving = ref(false)
const error = ref('')

onMounted(async () => {
  try {
    const [c, p] = await Promise.all([
      api<{ clients: Client[] }>('/clients'),
      api<{ projects: Project[] }>('/projects').catch(() => ({ projects: [] as Project[] })),
    ])
    clients.value = c.clients
    projects.value = p.projects
    if (props.id) {
      const d = await api<SaleDetail>(`/sales/${props.id}`)
      if (d.document.status !== 'brouillon') {
        await router.replace(`/ventes/${props.id}`)
        return
      }
      const doc = d.document
      kind.value = doc.kind
      number.value = doc.number
      sourceNumber.value = doc.source_number
      clientId.value = doc.client_id
      projectId.value = doc.project_id ?? ''
      subject.value = doc.subject ?? ''
      issueDate.value = doc.issue_date ?? ''
      dueDate.value = doc.due_date ?? ''
      terms.value = doc.terms ?? ''
      notes.value = doc.notes ?? ''
      lines.value = d.lines.map((l) => ({
        key: ++keys,
        description: l.description,
        qty: qtyText(l.quantity),
        unit: l.unit ?? '',
        price: group(l.unit_price),
        discount: l.discount_pct,
        tva: l.tva_rate,
      }))
      // Un client archivé reste choisi sur un ancien brouillon.
      if (!clients.value.some((c) => c.id === doc.client_id)) {
        clients.value.push({ id: doc.client_id, name: doc.client_name } as Client)
      }
    }
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Chargement impossible.'
  } finally {
    loading.value = false
  }
})

const clientProjects = computed(() => projects.value.filter((p) => !clientId.value || p.client_id === clientId.value))

function parsed(l: EditLine): SaleLine | null {
  const quantity = parseQty(l.qty)
  const unit_price = parseAmount(l.price)
  if (!l.description.trim() || !(quantity > 0) || !(unit_price >= 0) || l.price.trim() === '') return null
  return { description: l.description.trim(), quantity, unit: l.unit.trim() || null, unit_price, discount_pct: l.discount, tva_rate: l.tva }
}
const lineTotal = (l: EditLine) => {
  const p = parsed(l)
  return p ? fcfa(lineHt(p)) : '—'
}
const valid = computed(() => lines.value.map(parsed))
const totals = computed(() => previewTotals(valid.value.filter((l): l is SaleLine => l !== null)))
const problems = computed(() => {
  const out: string[] = []
  if (!clientId.value) out.push('Choisissez le client.')
  valid.value.forEach((l, i) => {
    if (!l) out.push(`Ligne ${i + 1} : désignation, quantité et prix unitaire sont requis.`)
  })
  return out
})

function move(i: number, d: number) {
  const j = i + d
  if (j < 0 || j >= lines.value.length) return
  const l = [...lines.value]
  ;[l[i], l[j]] = [l[j]!, l[i]!]
  lines.value = l
}
function remove(i: number) {
  lines.value.splice(i, 1)
  if (!lines.value.length) lines.value.push(newLine())
}
function formatPrice(l: EditLine) {
  const v = parseAmount(l.price)
  if (Number.isFinite(v) && l.price.trim()) l.price = group(v)
}

async function save() {
  if (problems.value.length) {
    error.value = problems.value[0]!
    return
  }
  saving.value = true
  error.value = ''
  const body = {
    kind: kind.value,
    client_id: clientId.value,
    project_id: projectId.value || null,
    subject: subject.value,
    issue_date: issueDate.value || null,
    due_date: dueDate.value || null,
    terms: terms.value,
    notes: notes.value,
    lines: valid.value,
  }
  try {
    if (props.id) {
      await api(`/sales/${props.id}`, { method: 'PUT', body })
      await router.push(`/ventes/${props.id}`)
    } else {
      const r = await api<{ id: string }>('/sales', { body })
      await router.push(`/ventes/${r.id}`)
    }
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Enregistrement impossible.'
  } finally {
    saving.value = false
  }
}

const title = computed(() => {
  const k = kind.value === 'facture' ? 'facture' : kindLabel[kind.value].toLowerCase()
  if (props.id) return `Modifier le brouillon${kind.value === 'facture' ? ' de facture' : kind.value === 'devis' ? ' de devis' : ' d’avoir'}`
  return kind.value === 'devis' ? 'Nouveau devis' : `Nouvelle ${k}`
})
const dueLabel = computed(() => (kind.value === 'devis' ? 'Valable jusqu’au' : 'Échéance de paiement'))
</script>

<template>
  <section>
    <RouterLink :to="props.id ? `/ventes/${props.id}` : `/ventes?vue=${kind === 'devis' ? 'devis' : 'factures'}`" class="back rise d1">
      <Icon name="left" :size="16" /> {{ props.id ? 'Retour à la pièce' : 'Ventes' }}
    </RouterLink>
    <header class="page-head rise d1">
      <div>
        <h1>{{ title }}</h1>
        <p v-if="kind === 'avoir'">Avoir sur la facture {{ sourceNumber }}. Gardez les lignes à annuler ; pour un avoir partiel, retirez les autres ou baissez les quantités.</p>
        <p v-else>Le brouillon n’a pas de numéro. Il en reçoit un quand il est émis, et ne change plus ensuite.</p>
      </div>
      <div v-if="!props.id" class="pills" role="group" aria-label="Type de pièce">
        <button type="button" :aria-pressed="kind === 'devis'" @click="kind = 'devis'">Devis</button>
        <button type="button" :aria-pressed="kind === 'facture'" @click="kind = 'facture'">Facture</button>
      </div>
    </header>

    <p v-if="loading" class="empty">Chargement…</p>
    <form v-else class="editor" novalidate @submit.prevent="save">
      <section class="card rise d2">
        <div class="grid">
          <label class="field">
            <span>Client</span>
            <select v-model="clientId" required :disabled="kind === 'avoir'">
              <option value="" disabled>Choisir un client…</option>
              <option v-for="c in clients" :key="c.id" :value="c.id">{{ c.name }}</option>
            </select>
            <small v-if="!clients.length">Aucun client : <RouterLink to="/clients">ajoutez-en un</RouterLink>.</small>
          </label>
          <label class="field">
            <span>Projet <em>(facultatif)</em></span>
            <select v-model="projectId">
              <option value="">Aucun</option>
              <option v-for="p in clientProjects" :key="p.id" :value="p.id">{{ p.name }}</option>
            </select>
          </label>
          <label class="field full">
            <span>Objet</span>
            <input v-model="subject" maxlength="300" placeholder="Ex. Audit de sécurité du réseau informatique" />
          </label>
          <label class="field">
            <span>Date <em>(par défaut : le jour de l’émission)</em></span>
            <input v-model="issueDate" type="date" />
          </label>
          <label v-if="kind !== 'avoir'" class="field">
            <span>{{ dueLabel }} <em>(par défaut : selon les paramètres)</em></span>
            <input v-model="dueDate" type="date" />
          </label>
        </div>
      </section>

      <section class="card rise d3">
        <div class="card-head">
          <div>
            <h2>Lignes</h2>
            <p>Quantités décimales possibles (1,5 jour). Prix en francs CFA, hors taxes.</p>
          </div>
        </div>
        <div class="lines-wrap">
          <table class="lines">
            <thead>
              <tr>
                <th>Désignation</th>
                <th class="n">Qté</th>
                <th>Unité</th>
                <th class="n">Prix unitaire HT</th>
                <th class="n">Remise</th>
                <th>TVA</th>
                <th class="n">Montant HT</th>
                <th><span class="sr">Actions</span></th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(l, i) in lines" :key="l.key">
                <td>
                  <textarea v-model="l.description" rows="2" maxlength="1000" :aria-label="`Désignation, ligne ${i + 1}`" placeholder="Prestation, matériel, licence…" />
                </td>
                <td class="n"><input v-model="l.qty" class="qty" inputmode="decimal" :aria-label="`Quantité, ligne ${i + 1}`" /></td>
                <td><input v-model="l.unit" class="unit" maxlength="20" placeholder="jour" :aria-label="`Unité, ligne ${i + 1}`" /></td>
                <td class="n">
                  <input v-model="l.price" class="price" inputmode="numeric" placeholder="0" :aria-label="`Prix unitaire, ligne ${i + 1}`" @blur="formatPrice(l)" />
                </td>
                <td class="n">
                  <span class="pct"><input v-model.number="l.discount" type="number" min="0" max="100" :aria-label="`Remise en pourcentage, ligne ${i + 1}`" />%</span>
                </td>
                <td>
                  <select v-model.number="l.tva" :aria-label="`TVA, ligne ${i + 1}`">
                    <option v-for="r in TVA_RATES" :key="r" :value="r">{{ tvaLabel[r] }}</option>
                  </select>
                </td>
                <td class="n total">{{ lineTotal(l) }}</td>
                <td>
                  <div class="tools">
                    <button type="button" class="icon-btn" :disabled="i === 0" aria-label="Monter" @click="move(i, -1)"><Icon name="up" :size="16" /></button>
                    <button type="button" class="icon-btn" :disabled="i === lines.length - 1" aria-label="Descendre" @click="move(i, 1)"><Icon name="down" :size="16" /></button>
                    <button type="button" class="icon-btn danger" aria-label="Retirer la ligne" @click="remove(i)"><Icon name="close" :size="16" /></button>
                  </div>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
        <button type="button" class="btn ghost small add-line" @click="lines.push(newLine())"><Icon name="plus" :size="16" /> Ajouter une ligne</button>

        <dl class="totals">
          <div><dt>Total HT</dt><dd>{{ fcfa(totals.ht) }}</dd></div>
          <div v-for="r in totals.by_rate" :key="r.rate">
            <dt>{{ r.rate ? `TVA ${r.rate} % sur ${fcfa(r.base)}` : `Exonéré de TVA (${fcfa(r.base)})` }}</dt>
            <dd>{{ fcfa(r.tva) }}</dd>
          </div>
          <div class="ttc"><dt>Total TTC</dt><dd>{{ fcfa(totals.ttc) }}</dd></div>
        </dl>
      </section>

      <section class="card rise d4">
        <div class="grid">
          <label class="field full">
            <span>Conditions <em>(paiement, délais, validité…)</em></span>
            <textarea v-model="terms" rows="3" maxlength="4000" />
          </label>
          <label class="field full">
            <span>Mentions <em>(imprimées en bas de la pièce)</em></span>
            <textarea v-model="notes" rows="2" maxlength="4000" />
          </label>
        </div>
      </section>

      <p v-if="error" class="notice error" role="alert">{{ error }}</p>
      <div class="form-actions sticky">
        <RouterLink :to="props.id ? `/ventes/${props.id}` : '/ventes'" class="btn ghost">Annuler</RouterLink>
        <button class="btn" type="submit" :disabled="saving">{{ saving ? 'Enregistrement…' : 'Enregistrer le brouillon' }}</button>
      </div>
    </form>
  </section>
</template>

<style scoped>
.editor { display: grid; gap: 18px; }
.grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
.grid .full { grid-column: 1 / -1; }
.field em { font-style: normal; color: var(--muted); font-weight: 400; }
.lines-wrap { overflow-x: auto; }
table.lines { width: 100%; border-collapse: collapse; min-width: 860px; }
.lines th { text-align: left; font-weight: 500; font-size: 13px; color: var(--muted); padding: 8px 6px; white-space: nowrap; }
.lines td { padding: 8px 6px; border-top: 1px solid var(--line); vertical-align: top; }
.lines .n { text-align: right; }
.lines input, .lines select, .lines textarea {
  width: 100%; font: inherit; font-size: 14px; border: 1.5px solid transparent; border-radius: 12px; background: var(--frame); padding: 9px 10px; color: var(--ink);
}
.lines input:focus, .lines select:focus, .lines textarea:focus { outline: none; background: var(--surface); border-color: var(--night); }
.lines textarea { resize: vertical; min-width: 260px; line-height: 1.4; }
.lines .qty { width: 64px; text-align: right; }
.lines .unit { width: 72px; }
.lines .price { width: 120px; text-align: right; font-variant-numeric: tabular-nums; }
.pct { display: inline-flex; align-items: center; gap: 4px; color: var(--muted); }
.pct input { width: 58px; text-align: right; }
.lines select { width: 96px; }
.lines .total { white-space: nowrap; font-variant-numeric: tabular-nums; padding-top: 18px; font-weight: 500; }
.tools { display: flex; gap: 2px; }
.tools .icon-btn { width: 32px; height: 32px; border-radius: 10px; }
.tools .icon-btn:disabled { opacity: .3; cursor: default; }
.add-line { margin-top: 12px; gap: 6px; }
.totals { margin: 18px 0 0 auto; max-width: 380px; display: grid; gap: 6px; font-variant-numeric: tabular-nums; }
.totals div { display: flex; justify-content: space-between; gap: 20px; font-size: 14px; color: var(--muted); }
.totals dd { color: var(--ink); }
.totals .ttc { background: var(--night); color: #fff; border-radius: 14px; padding: 12px 14px; margin-top: 6px; font-weight: 600; font-size: 16px; }
.totals .ttc dt, .totals .ttc dd { color: #fff; }
.sticky { position: sticky; bottom: 12px; background: var(--frame); padding: 12px; border-radius: 18px; }
.sticky .btn { text-decoration: none; }
@media (max-width: 760px) {
  .grid { grid-template-columns: 1fr; }
}
</style>
