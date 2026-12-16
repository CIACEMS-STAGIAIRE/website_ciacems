import type { Role } from './api'

/** Who sees a document: its author alone, chosen people, direction and assistant, whole team. */
export type Visibility = 'prive' | 'personnes' | 'direction' | 'equipe'

export const visibilityLabels: Record<Visibility, string> = {
  prive: 'Privé',
  personnes: 'Personnes choisies',
  direction: 'Direction et assistante',
  equipe: "Toute l'équipe",
}

/** Short label shown on each line of the list. */
export function badge(v: Visibility, shared: number): string {
  switch (v) {
    case 'prive':
      return 'Privé'
    case 'personnes':
      return `${shared} personne${shared > 1 ? 's' : ''}`
    case 'direction':
      return 'Direction'
    case 'equipe':
      return 'Équipe'
  }
}

/** Employees and interns file privately unless they choose otherwise; the office files for the team. */
export function defaultVisibility(role: Role): Visibility {
  return role === 'employe' || role === 'stagiaire' ? 'prive' : 'equipe'
}
