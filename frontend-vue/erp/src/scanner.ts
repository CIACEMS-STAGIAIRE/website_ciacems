// Scanner du bureau : il n'existe que dans l'application de bureau CIACEMS ERP,
// qui parle à l'imprimante (eSCL) et garde les pages jusqu'à l'envoi.

export interface SourceCaps {
  resolutions: number[]
  color_modes: string[]
}

export interface PrinterStatus {
  state: string
  adf_state: string | null
}

export interface Check {
  capabilities: { make_and_model: string; platen: SourceCaps | null; feeder: SourceCaps | null }
  status: PrinterStatus
}

export type Invoke = <T>(cmd: string, args?: Record<string, unknown> | Uint8Array, options?: { headers?: Record<string, string> }) => Promise<T>

/** La passerelle de l'application de bureau, absente dans un navigateur. */
export function desktopInvoke(w: unknown = globalThis): Invoke | null {
  const tauri = (w as { __TAURI__?: { core?: { invoke?: Invoke } } }).__TAURI__
  return tauri?.core?.invoke ?? null
}

/** Même plafond que le dépôt de documents. */
export const MAX_UPLOAD = 25 * 1024 * 1024

export const tooHeavy = (bytes: number) => bytes > MAX_UPLOAD

/** 200 dpi suffisent pour un courrier lisible et léger ; sinon la plus proche. */
export function defaultDpi(resolutions: number[]): number | null {
  if (!resolutions.length) return null
  return resolutions.reduce((best, r) => (Math.abs(r - 200) < Math.abs(best - 200) ? r : best))
}

const states: Record<string, string> = { Idle: 'Prête', Processing: 'Occupée', Testing: 'Occupée', Stopped: 'Arrêtée', Down: 'Hors service' }
const adf: Record<string, string> = {
  ScannerAdfLoaded: 'feuilles dans le chargeur',
  ScannerAdfEmpty: 'chargeur vide',
  ScannerAdfJam: 'bourrage papier dans le chargeur',
  ScannerAdfHatchOpen: 'capot du chargeur ouvert',
  ScannerAdfMispick: 'feuille mal engagée dans le chargeur',
}

export function printerState(s: PrinterStatus): string {
  const extra = s.adf_state ? adf[s.adf_state] : undefined
  return [states[s.state] ?? s.state, extra].filter(Boolean).join(' · ')
}
