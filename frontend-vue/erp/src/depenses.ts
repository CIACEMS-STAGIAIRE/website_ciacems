// Dépenses et caisse : ordres de dépense (OD) préparés par l’assistante, signés par le DG au parapheur.
export { fcfa, parseAmount } from './sales.ts'

export type Etat = 'brouillon' | 'au_parapheur' | 'refuse' | 'a_payer' | 'paye' | 'annule'
export type PaymentMode = 'especes' | 'mobile_money' | 'virement'

export interface Choice {
  id: string
  name: string
  active: boolean
}

export interface ExpenseSettings {
  structures: Choice[]
  categories: Choice[]
  next_number: { year: number; n: number }
}

export interface OrderLine {
  label: string
  structure_id: string
  structure?: string
  category_id: string
  category?: string
  amount: number
}

export interface OrderAttachment {
  id: string
  file_name: string
  mime: string
  size_bytes: number
}

export interface Order {
  id: string
  status: string
  etat: Etat
  number: string | null
  subject: string
  beneficiary: string
  payment_mode: PaymentMode
  advanced_by: string | null
  advanced_by_name: string | null
  urgent: boolean
  numbered_on: string | null
  total: number
  structures: string[]
  lines?: OrderLine[]
  attachments?: OrderAttachment[]
  signature_request_id: string | null
  signature_reference: string | null
  decision_comment: string | null
  signed_document_id: string | null
  cancel_reason: string | null
  created_by_name: string | null
  created_at: string
  updated_at: string
}

export const etatLabel: Record<Etat, string> = {
  brouillon: 'Brouillon',
  au_parapheur: 'Au parapheur',
  refuse: 'Refusé',
  a_payer: 'À payer',
  paye: 'Payé',
  annule: 'Annulé',
}

export const modeLabel: Record<PaymentMode, string> = { especes: 'Espèces', mobile_money: 'Mobile Money', virement: 'Virement' }

export const totalOf = (lines: { amount: number }[]): number => lines.reduce((s, l) => s + (Number.isFinite(l.amount) ? l.amount : 0), 0)

/** Un brouillon, ou un ordre que le DG a refusé, se corrige encore. */
export const editable = (e: Etat): boolean => e === 'brouillon' || e === 'refuse'

/** Un ordre numéroté s’annule (avec un motif) ; un brouillon se supprime. */
export const cancellable = (e: Etat): boolean => e === 'au_parapheur' || e === 'refuse' || e === 'a_payer'
