// Apparence des raccourcis d'applications : initiales sur une pastille de couleur douce.

const palette: [string, string][] = [
  ['#fde5d4', '#8a3c0c'], // pêche
  ['#d8f1e4', '#145c3a'], // menthe
  ['#e1e5fd', '#2f3d99'], // lavande
  ['#fbe0e0', '#8f2424'], // rose
  ['#e4e9ef', '#26384b'], // gris
  ['#fdefd3', '#7a5300'], // sable
  ['#d9ecf8', '#1d5f93'], // ciel
]

export function appTone(label: string): { background: string; color: string } {
  let h = 0
  for (const c of label) h = (h * 31 + c.charCodeAt(0)) >>> 0
  const [background, color] = palette[h % palette.length]!
  return { background, color }
}

export function appInitials(label: string): string {
  const words = label.replace(/[^\p{L}\p{N} ]/gu, ' ').split(/\s+/).filter(Boolean)
  return ((words[0]?.[0] ?? '') + (words[1]?.[0] ?? words[0]?.[1] ?? '')).toUpperCase()
}

export function appHost(url: string): string {
  try {
    return new URL(url).host.replace(/^www\./, '')
  } catch {
    return url
  }
}

export interface AppShortcut {
  id: string
  label: string
  url: string
  position?: number
  has_icon: boolean
  icon_version: number | null
}

/**
 * Le serveur cherche le logo d'un nouveau raccourci en arrière-plan : on redemande la liste
 * quelques secondes plus tard pour l'afficher dès qu'il est trouvé.
 */
export async function awaitIcon(id: string, load: () => Promise<AppShortcut[]>): Promise<AppShortcut | null> {
  for (const delay of [1500, 3000, 6000]) {
    await new Promise((r) => setTimeout(r, delay))
    const s = (await load().catch(() => [])).find((x) => x.id === id)
    if (!s) return null
    if (s.has_icon) return s
  }
  return null
}
