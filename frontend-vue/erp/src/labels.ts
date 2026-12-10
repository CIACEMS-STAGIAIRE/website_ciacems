// Libellés, couleurs de statut et formats partagés par les écrans.

export const projectStatus: Record<string, [string, string]> = {
  prospect: ['Prospect', 'off'],
  en_cours: ['En cours', 'next'],
  en_pause: ['En pause', 'warn'],
  termine: ['Terminé', 'ok'],
  annule: ['Annulé', 'off'],
}

export const taskStatus: Record<string, [string, string]> = {
  a_faire: ['À faire', 'off'],
  en_cours: ['En cours', 'next'],
  en_revue: ['En revue', 'warn'],
  termine: ['Terminée', 'ok'],
}

export const priorities: Record<string, [string, string]> = {
  urgente: ['Urgente', 'danger'],
  haute: ['Haute', 'warn'],
  normale: ['Normale', 'off'],
  basse: ['Basse', 'off'],
}

export const clientKinds: Record<string, string> = {
  entreprise: 'Entreprise',
  administration: 'Administration',
  ong: 'ONG / association',
  particulier: 'Particulier',
}

export const contracts: Record<string, string> = {
  cdi: 'CDI',
  cdd: 'CDD',
  stage: 'Stage',
  consultant: 'Consultant',
}

export const reportStatus: Record<string, [string, string]> = {
  brouillon: ['Brouillon', 'off'],
  soumis: ['Remis', 'next'],
  a_revoir: ['À revoir', 'warn'],
  valide: ['Validé', 'ok'],
}

export const docCategories: Record<string, string> = {
  courrier_entrant: 'Courrier reçu',
  courrier_sortant: 'Courrier envoyé',
  contrat: 'Contrat',
  devis: 'Devis',
  facture: 'Facture',
  administratif: 'Administratif',
  rh: 'Ressources humaines',
  technique: 'Technique',
  autre: 'Autre',
}

export function fmtSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} o`
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} Ko`
  return `${(bytes / 1024 / 1024).toFixed(1).replace('.', ',')} Mo`
}

/** « du 7 au 13 déc. » for the week starting on `monday` (YYYY-MM-DD). */
export function weekLabel(monday: string): string {
  const start = new Date(`${monday}T12:00:00Z`)
  const end = new Date(start.getTime() + 6 * 864e5)
  const opts = { timeZone: 'UTC', day: 'numeric', month: 'short' } as const
  const sameMonth = start.getUTCMonth() === end.getUTCMonth()
  const a = start.toLocaleDateString('fr-FR', sameMonth ? { timeZone: 'UTC', day: 'numeric' } : opts)
  return `du ${a} au ${end.toLocaleDateString('fr-FR', opts)}`
}

export function addDays(iso: string, days: number): string {
  return new Date(new Date(`${iso}T12:00:00Z`).getTime() + days * 864e5).toISOString().slice(0, 10)
}

const TZ = 'Africa/Abidjan'

export function fmtDate(d?: string | null, withYear = false): string {
  if (!d) return '—'
  const date = new Date(d.length === 10 ? `${d}T12:00:00Z` : d)
  return date.toLocaleDateString('fr-FR', { timeZone: TZ, day: 'numeric', month: 'short', ...(withYear ? { year: 'numeric' } : {}) })
}

export function fmtTime(d?: string | null): string {
  if (!d) return '—'
  return new Date(d).toLocaleTimeString('fr-FR', { timeZone: TZ, hour: '2-digit', minute: '2-digit' })
}

export function fmtDuration(minutes?: number | null): string {
  if (minutes == null) return '—'
  const h = Math.floor(minutes / 60)
  const m = minutes % 60
  return `${h} h ${String(m).padStart(2, '0')}`
}

export function initials(name: string): string {
  return name.split(/\s+/).filter(Boolean).slice(0, 2).map((w) => w[0]!.toUpperCase()).join('')
}

/** Today in Abidjan, as YYYY-MM-DD. */
export function todayIso(): string {
  return new Date().toLocaleDateString('en-CA', { timeZone: TZ })
}

/** Empty strings become null before being sent to the API. */
export function nullify<T extends Record<string, unknown>>(o: T): T {
  const out: Record<string, unknown> = {}
  for (const [k, v] of Object.entries(o)) out[k] = v === '' ? null : v
  return out as T
}

export const signatureStatus: Record<string, [string, string]> = {
  en_attente: ['À signer', 'warn'],
  signe: ['Signé', 'ok'],
  refuse: ['Refusé', 'danger'],
  annule: ['Retiré', 'off'],
}
