// Page Sauvegardes : formats et libellés.

export interface BackupLine {
  id: string
  trigger: 'nuit' | 'manuel'
  status: 'en_cours' | 'reussie' | 'echouee'
  started_at: string
  finished_at: string | null
  size_bytes: number | null
  file_name: string | null
  error: string | null
  on_drive: boolean
}

export interface BackupPage {
  missing: string[]
  drive: { email: string; connected_at: string } | null
  running: boolean
  last_success: { finished_at: string; size_bytes: number | null } | null
  drive_used_bytes: number
  backups: BackupLine[]
}

/** « 850 Ko », « 412 Mo », « 1,2 Go » (base 1024, comme le serveur). */
export function fmtSize(bytes: number | null | undefined): string {
  if (bytes == null) return '—'
  const k = 1024
  if (bytes < k * k) return `${Math.round(bytes / k)} Ko`
  if (bytes < k * k * k) return `${Math.round(bytes / k / k)} Mo`
  return `${(bytes / k / k / k).toFixed(1).replace('.', ',')} Go`
}

export function statusLabel(s: string): string {
  return ({ en_cours: 'En cours', reussie: 'Réussie', echouee: 'Échouée' } as Record<string, string>)[s] ?? s
}

export function triggerLabel(t: string): string {
  return ({ nuit: 'Nuit', manuel: 'Manuel' } as Record<string, string>)[t] ?? t
}

/** Plus de 48 h sans sauvegarde réussie (ou aucune). */
export function isStale(lastSuccessIso: string | null, now: Date = new Date()): boolean {
  if (!lastSuccessIso) return true
  return now.getTime() - new Date(lastSuccessIso).getTime() > 48 * 3600 * 1000
}

/** Au-delà, le Drive gratuit (15 Go partagés avec Gmail) risque de se remplir. */
export const DRIVE_WARNING_BYTES = 8 * 1024 * 1024 * 1024
