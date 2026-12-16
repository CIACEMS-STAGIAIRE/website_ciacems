import type { Role } from './api'
import type { IconName } from './components/Icon.vue'

export interface NavItem {
  label: string
  icon: IconName
  to?: string
  /** Module prévu, pas encore disponible. */
  soon?: boolean
}

export function navFor(role: Role): { title: string; items: NavItem[] }[] {
  const account: NavItem = { label: 'Mon compte', icon: 'user', to: '/mon-compte' }
  if (role === 'admin' || role === 'direction') {
    const admin: NavItem[] =
      role === 'admin'
        ? [
            { label: 'Comptes', icon: 'key', to: '/comptes' },
            { label: 'Journal', icon: 'note', to: '/journal' },
            { label: 'Sauvegardes', icon: 'lock', to: '/sauvegardes' },
            { label: 'Paramètres des dépenses', icon: 'invoice', to: '/depenses/parametres' },
          ]
        : []
    return [
      {
        title: 'Pilotage',
        items: [
          { label: 'Accueil', icon: 'home', to: '/direction' },
          { label: 'Tableau de bord', icon: 'chart', to: '/tableau-de-bord' },
          { label: 'Projets', icon: 'folder', to: '/projets' },
          { label: 'Agenda', icon: 'calendar', to: '/agenda' },
          { label: 'Mes tâches', icon: 'check', to: '/mes-taches' },
          { label: 'Clients', icon: 'briefcase', to: '/clients' },
          { label: 'Ventes', icon: 'invoice', to: '/ventes' },
          ...(role === 'direction' ? [{ label: 'Dépenses', icon: 'invoice' as const, to: '/depenses' }] : []),
          { label: 'Personnel', icon: 'users', to: '/personnel' },
          { label: 'Pointages', icon: 'clock', to: '/pointages' },
          { label: 'Rapports', icon: 'note', to: '/rapports' },
          { label: 'Documents', icon: 'file', to: '/documents' },
          { label: 'Nouveau document', icon: 'note', to: '/modeles' },
        ],
      },
      {
        title: 'Congés',
        items: [
          { label: 'Demandes de congé', icon: 'note', to: '/conges/demandes' },
          { label: 'Calendrier', icon: 'calendar', to: '/conges/calendrier' },
          { label: 'Soldes', icon: 'chart', to: '/conges/soldes' },
        ],
      },
      {
        title: 'Mon espace',
        items: [
          { label: 'Mes congés', icon: 'calendar', to: '/conges' },
          { label: 'Parapheur', icon: 'pen', to: '/parapheur' },
          { label: 'Mes applications', icon: 'grid', to: '/espace' },
          { label: 'Coffre-fort', icon: 'lock', to: '/coffre' },
        ],
      },
      { title: 'Administration', items: [...admin, account] },
    ]
  }
  if (role === 'assistante') {
    return [
      {
        title: 'Bureau',
        items: [
          { label: 'Mon bureau', icon: 'home', to: '/bureau' },
          { label: 'Agenda du DG', icon: 'calendar', to: '/agenda' },
          { label: 'Clients', icon: 'briefcase', to: '/clients' },
          { label: 'Devis et factures', icon: 'invoice', to: '/ventes' },
          { label: 'Dépenses', icon: 'invoice', to: '/depenses' },
          { label: 'Personnel', icon: 'users', to: '/personnel' },
          { label: 'Pointages', icon: 'clock', to: '/pointages' },
          { label: 'Mes tâches', icon: 'check', to: '/mes-taches' },
          { label: 'Mes congés', icon: 'calendar', to: '/conges' },
          { label: 'Parapheur', icon: 'pen', to: '/parapheur' },
          { label: 'Documents', icon: 'file', to: '/documents' },
          { label: 'Nouveau document', icon: 'note', to: '/modeles' },
          { label: 'Scanner', icon: 'scan', to: '/scanner' },
          { label: 'Imprimer', icon: 'printer', to: '/imprimer' },
          { label: 'Courrier', icon: 'mail', to: '/documents?vue=courrier' },
          { label: 'Archives', icon: 'archive', to: '/documents?vue=archives' },
          { label: 'Rapport d’activité', icon: 'chart', to: '/rapports' },
        ],
      },
      { title: 'Compte', items: [account] },
    ]
  }
  return [
    {
      title: 'Mon travail',
      items: [
        { label: 'Mon espace', icon: 'home', to: '/mon-espace' },
        { label: 'Mes tâches', icon: 'check', to: '/mes-taches' },
        { label: 'Projets', icon: 'folder', to: '/projets' },
        { label: 'Pointage', icon: 'clock', to: '/pointages' },
        { label: 'Congés', icon: 'calendar', to: '/conges' },
        { label: 'Rapport d’activité', icon: 'chart', to: '/rapports' },
        { label: 'Documents', icon: 'file', to: '/documents' },
      ],
    },
    { title: 'Compte', items: [account] },
  ]
}
