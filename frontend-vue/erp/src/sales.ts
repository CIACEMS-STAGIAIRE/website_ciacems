// Devis, factures et avoirs : types, libellés et calculs d'aperçu.
// Les montants font foi côté serveur ; ici on ne calcule que l'aperçu pendant la saisie.

export type SaleKind = 'devis' | 'facture' | 'avoir'

export interface SaleLine {
  id?: string
  description: string
  /** Centièmes : 150 = 1,5. */
  quantity: number
  unit: string | null
  unit_price: number
  discount_pct: number
  tva_rate: number
  total_ht?: number
}

export interface SaleSummary {
  id: string
  kind: SaleKind
  number: string | null
  status: 'brouillon' | 'emis' | 'accepte' | 'refuse'
  client_id: string
  client_name: string
  subject: string | null
  issue_date: string | null
  due_date: string | null
  total_ht: number
  total_ttc: number
  paid: number
  credited: number
  remaining: number | null
  payment_status: 'non_payee' | 'partielle' | 'payee' | 'annulee' | null
  fne_status: 'a_certifier' | 'certifiee' | null
  overdue: boolean
  expired: boolean
  source_id: string | null
  source_number: string | null
  created_at: string
}

export interface Company {
  company_name: string
  legal_name: string | null
  legal_form: string | null
  share_capital: string | null
  signatory_name: string | null
  signatory_title: string | null
  address: string | null
  phone: string | null
  email: string | null
  website: string | null
  rccm: string | null
  tax_id: string | null
  tax_regime: string | null
  tax_office: string | null
  bank_name: string | null
  bank_account: string | null
  default_terms: string | null
  default_notes: string | null
  payment_days: number
  quote_validity_days: number
}

export interface SaleDocument extends SaleSummary {
  project_id: string | null
  project_name: string | null
  total_tva: number
  terms: string | null
  notes: string | null
  fne_reference: string | null
  client: { name: string; contact_name: string | null; email: string | null; phone: string | null; city: string | null; address: string | null; tax_id: string | null }
  company: Company
}

export interface RateTotal {
  rate: number
  base: number
  tva: number
}

export interface SaleDetail {
  document: SaleDocument
  lines: SaleLine[]
  totals: { ht: number; tva: number; ttc: number; by_rate: RateTotal[] }
  amount_in_words: string
  payments: { id: string; paid_on: string; amount: number; method: string; note: string | null; by: string | null }[]
  events: { action: string; detail: string | null; at: string; by: string | null }[]
  credit_notes: SaleSummary[]
  invoices: SaleSummary[]
}

export const kindLabel: Record<SaleKind, string> = { devis: 'Devis', facture: 'Facture', avoir: 'Avoir' }

export const TVA_RATES = [18, 9, 0]
export const tvaLabel: Record<number, string> = { 18: '18 %', 9: '9 %', 0: 'Exonéré' }

export const methods: Record<string, string> = {
  virement: 'Virement',
  cheque: 'Chèque',
  especes: 'Espèces',
  mobile_money: 'Mobile money',
  autre: 'Autre',
}

/** Libellé et couleur de l'état d'une pièce, tel qu'on le lit dans une liste. */
export function saleState(d: SaleSummary): [string, string] {
  if (d.status === 'brouillon') return ['Brouillon', 'off']
  if (d.kind === 'devis') {
    if (d.status === 'accepte') return ['Accepté', 'ok']
    if (d.status === 'refuse') return ['Refusé', 'danger']
    return d.expired ? ['Expiré', 'warn'] : ['En attente', 'next']
  }
  if (d.kind === 'avoir') return ['Émis', 'next']
  switch (d.payment_status) {
    case 'payee':
      return ['Payée', 'ok']
    case 'annulee':
      return ['Annulée par avoir', 'off']
    case 'partielle':
      return d.overdue ? ['En retard (partielle)', 'danger'] : ['Payée en partie', 'warn']
    default:
      return d.overdue ? ['En retard', 'danger'] : ['À encaisser', 'next']
  }
}

export const eventLabel: Record<string, string> = {
  creee: 'Brouillon créé',
  modifiee: 'Brouillon modifié',
  emise: 'Émise',
  statut_emis: 'Remis en attente',
  statut_accepte: 'Marqué accepté',
  statut_refuse: 'Marqué refusé',
  facturee: 'Transformé en facture',
  paiement: 'Paiement enregistré',
  paiement_supprime: 'Paiement supprimé',
  fne: 'Référence FNE saisie',
  fne_retiree: 'Référence FNE retirée',
}

/** « 1 250 000 FCFA ». */
export function fcfa(n: number | null | undefined): string {
  return `${group(n ?? 0)} FCFA`
}
export function group(n: number): string {
  return Math.round(n).toLocaleString('fr-FR').replace(/[\s  ]/g, ' ')
}

/** Centièmes → « 1,5 ». */
export function qtyText(q: number): string {
  return (q / 100).toLocaleString('fr-FR', { maximumFractionDigits: 2 })
}
/** « 1,5 » → 150 ; NaN si illisible. */
export function parseQty(s: string): number {
  const v = Number(s.replace(/\s/g, '').replace(',', '.'))
  return Number.isFinite(v) ? Math.round(v * 100) : NaN
}
/** « 150 000 » → 150000 ; NaN si illisible. */
export function parseAmount(s: string): number {
  const v = Number(s.replace(/[\s  ]/g, '').replace(',', '.'))
  return Number.isFinite(v) ? Math.round(v) : NaN
}

/** Même arrondi que le serveur (au franc le plus proche, demi vers le haut). */
export function lineHt(l: Pick<SaleLine, 'quantity' | 'unit_price' | 'discount_pct'>): number {
  const num = l.quantity * l.unit_price * (100 - l.discount_pct)
  return Math.round(num / 10000)
}

export function previewTotals(lines: SaleLine[]): { ht: number; tva: number; ttc: number; by_rate: RateTotal[] } {
  const by_rate: RateTotal[] = []
  for (const rate of TVA_RATES) {
    const ls = lines.filter((l) => l.tva_rate === rate)
    if (!ls.length) continue
    const base = ls.reduce((s, l) => s + lineHt(l), 0)
    by_rate.push({ rate, base, tva: Math.round((base * rate) / 100) })
  }
  const ht = by_rate.reduce((s, r) => s + r.base, 0)
  const tva = by_rate.reduce((s, r) => s + r.tva, 0)
  return { ht, tva, ttc: ht + tva, by_rate }
}
