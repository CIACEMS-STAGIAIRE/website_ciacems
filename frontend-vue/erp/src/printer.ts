// Imprimante du bureau : adresse partagée avec le scanner, état, encres et envoi
// d'un document. L'envoi ne fonctionne que dans l'application de bureau.
import { ref } from 'vue'

const ADDRESS_KEY = 'erp.imprimante.adresse'
export const DEFAULT_ADDRESS = '192.168.1.4'

export function loadAddress(): string {
  return localStorage.getItem(ADDRESS_KEY) ?? DEFAULT_ADDRESS
}

export function saveAddress(address: string) {
  localStorage.setItem(ADDRESS_KEY, address.trim())
}

export interface Ink {
  name: string
  level: number
  color: string
}

export interface PrinterInfo {
  make_and_model: string
  state: string
  reasons: string[]
  accepting: boolean
  formats: string[]
  color: boolean
  duplex: boolean
  inks: Ink[]
}

export interface PrintOptions {
  copies: number
  color: boolean
  duplex: boolean
  title: string
}

/** Une cartouche trois couleurs se décrit `#00FFFF#FF00FF#FFFF00`. */
export function inkColors(color: string): string[] {
  const all = color.match(/#[0-9a-fA-F]{6}/g)
  return all?.length ? all : ['#8a94a6']
}

const inkNames: Record<string, string> = { 'black ink': 'Noir', 'tri-color ink': 'Couleur', 'color ink': 'Couleur', black: 'Noir' }
export const inkName = (name: string) => inkNames[name.toLowerCase()] ?? name

/** Comment un PDF part vers l'imprimante : tel quel, converti en images par l'application, ou pas du tout. */
export function pdfRoute(formats: string[]): 'direct' | 'converted' | 'none' {
  if (formats.includes('application/pdf')) return 'direct'
  return formats.includes('image/pwg-raster') ? 'converted' : 'none'
}

/** Niveau négatif : l'imprimante ne le communique pas (la HP du bureau répond -2). */
export const inkLevel = (level: number) => (level >= 0 ? `${level} %` : 'niveau non communiqué')

const reasons: Record<string, string> = {
  'media-empty': 'Plus de papier',
  'media-needed': 'Plus de papier',
  'media-jam': 'Bourrage papier',
  'door-open': 'Capot ouvert',
  'cover-open': 'Capot ouvert',
  'marker-supply-low': 'Encre faible',
  'marker-supply-empty': 'Cartouche vide',
  'marker-supply-missing': 'Cartouche absente',
  offline: 'Hors ligne',
  paused: 'En pause',
}

/** Les raisons d'état connues, en clair ; les autres sont tues. */
export function reasonsText(list: string[]): string[] {
  const out = list.map((r) => reasons[r.replace(/-(error|warning|report)$/, '')]).filter((r): r is string => !!r)
  return [...new Set(out)]
}

export const printable = (mime: string) => mime === 'application/pdf' || mime === 'image/jpeg'

export const encodeHeader = (value: unknown) => encodeURIComponent(typeof value === 'string' ? value : JSON.stringify(value))

/** Ce qu'il faut imprimer : un fichier de l'ERP (adresse) ou un fichier du poste. */
export interface PrintJob {
  title: string
  url?: string
  file?: File
}

/** Un seul dialogue d'impression, monté dans le cadre de l'application. */
export const printJob = ref<PrintJob | null>(null)
export const openPrint = (job: PrintJob) => (printJob.value = job)

/** Étape de l'impression en cours, telle que l'application de bureau la donne. */
export type PrintStep = { etape: 'pages'; fait: number; total: number } | { etape: 'envoi' }

/** Texte et part de la barre (0 à 1) pour l'étape en cours. */
export function progressText(step: PrintStep | null): { text: string; share: number } {
  if (step?.etape === 'envoi') return { text: 'Envoi à l’imprimante…', share: 1 }
  if (step?.etape === 'pages' && step.total > 0) return { text: `Préparation des pages : ${step.fait} / ${step.total}`, share: step.fait / step.total }
  return { text: 'Préparation…', share: 0 }
}
