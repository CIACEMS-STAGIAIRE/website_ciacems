export interface PublicFormation {
  id: number
  titre: string
  description: string
  prix: string
  catalogue: { nom: string; url: string } | null
}

export interface PublicFormationsPage {
  total: number
  page: number
  page_size: number
  total_pages: number
  items: PublicFormation[]
}

// Separate from VITE_API_URL, which configures the existing contact API.
const base = (import.meta.env.VITE_FORMATIONS_API_URL || '/api').replace(/\/+$/, '')

export async function listPublicFormations(signal?: AbortSignal): Promise<PublicFormation[]> {
  const items: PublicFormation[] = []
  let page = 1
  let totalPages = 1
  do {
    const result = await getFormations(page, signal)
    items.push(...result.items)
    totalPages = result.total_pages
    page += 1
  } while (page <= totalPages && page <= 20)
  return items
}

export async function getFormations(page = 1, signal?: AbortSignal): Promise<PublicFormationsPage> {
  const response = await fetch(`${base}/public/formations/?page=${page}&page_size=12`, {
    signal, credentials: 'omit', headers: { Accept: 'application/json' }, cache: 'no-store',
  })
  if (!response.ok) throw new Error('Impossible de charger les formations pour le moment.')
  const result = await response.json()
  if (!result || !Array.isArray(result.items) || !Number.isInteger(result.total_pages)) {
    throw new Error('La réponse du catalogue est indisponible.')
  }
  return result
}

export async function downloadCatalogue(formation: PublicFormation) {
  if (!formation.catalogue) throw new Error('Ce catalogue n’est pas encore disponible.')
  const response = await fetch(`${base}/public/formations/${formation.id}/catalogue`, {
    credentials: 'omit', cache: 'no-store',
  })
  if (!response.ok) throw new Error('Ce catalogue est indisponible. Veuillez réessayer plus tard.')
  const blob = await response.blob()
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = formation.catalogue.nom
  document.body.append(link)
  link.click()
  link.remove()
  window.setTimeout(() => URL.revokeObjectURL(url), 1000)
}
