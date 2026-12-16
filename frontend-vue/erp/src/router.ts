import { createRouter, createWebHistory, type RouteRecordRaw } from 'vue-router'
import type { Role } from './api'
import { currentUser, homeFor, loadUser } from './session'

declare module 'vue-router' {
  interface RouteMeta {
    public?: boolean
    roles?: Role[]
    title?: string
  }
}

const routes: RouteRecordRaw[] = [
  {
    path: '/',
    component: () => import('./views/auth/AuthLayout.vue'),
    meta: { public: true },
    children: [
      // « / » seul : ce cadre est déclaré en premier et l'emporterait, vide. On envoie à
      // l'accueil de la personne connectée, sinon à la connexion (le garde fait le reste).
      { path: '', redirect: () => (currentUser.value ? homeFor(currentUser.value.role) : '/connexion') },
      { path: 'connexion', component: () => import('./views/auth/SignIn.vue'), meta: { public: true, title: 'Connexion' } },
      { path: 'mot-de-passe-oublie', component: () => import('./views/auth/ForgotPassword.vue'), meta: { public: true, title: 'Mot de passe oublié' } },
      { path: 'bienvenue', component: () => import('./views/auth/SetPassword.vue'), props: { mode: 'invite' }, meta: { public: true, title: 'Bienvenue' } },
      { path: 'confidentialite', component: () => import('./views/auth/LegalPage.vue'), props: { kind: 'confidentialite' }, meta: { public: true, title: 'Règles de confidentialité' } },
      { path: 'conditions', component: () => import('./views/auth/LegalPage.vue'), props: { kind: 'conditions' }, meta: { public: true, title: "Conditions d'utilisation" } },
      { path: 'reinitialiser', component: () => import('./views/auth/SetPassword.vue'), props: { mode: 'reset' }, meta: { public: true, title: 'Nouveau mot de passe' } },
    ],
  },
  // Accueil de la direction : page pleine, sans menu latéral (le tableau de bord, lui, est dans l'espace avec menu).
  { path: '/direction', component: () => import('./views/app/HomeDG.vue'), meta: { roles: ['admin', 'direction'], title: 'Accueil' } },
  {
    path: '/',
    component: () => import('./views/app/AppShell.vue'),
    children: [
      { path: 'tableau-de-bord', component: () => import('./views/app/DirectionHome.vue'), meta: { roles: ['admin', 'direction'], title: 'Tableau de bord' } },
      { path: 'bureau', component: () => import('./views/app/AssistantDesk.vue'), meta: { roles: ['assistante'], title: 'Mon bureau' } },
      { path: 'mon-espace', component: () => import('./views/app/StaffHome.vue'), meta: { roles: ['employe', 'stagiaire'], title: 'Mon espace' } },
      { path: 'projets', component: () => import('./views/modules/ProjectsPage.vue'), meta: { title: 'Projets' } },
      { path: 'projets/:id', component: () => import('./views/modules/ProjectDetail.vue'), props: true, meta: { title: 'Projet' } },
      { path: 'mes-taches', component: () => import('./views/modules/MyTasks.vue'), meta: { title: 'Mes tâches' } },
      { path: 'clients', component: () => import('./views/modules/ClientsPage.vue'), meta: { roles: ['admin', 'direction', 'assistante'], title: 'Clients' } },
      { path: 'ventes', component: () => import('./views/modules/SalesPage.vue'), meta: { roles: ['admin', 'direction', 'assistante'], title: 'Ventes' } },
      { path: 'ventes/nouveau', component: () => import('./views/modules/SaleEditor.vue'), meta: { roles: ['admin', 'direction', 'assistante'], title: 'Nouvelle pièce' } },
      { path: 'ventes/parametres', component: () => import('./views/modules/SalesSettings.vue'), meta: { roles: ['admin', 'direction'], title: 'Paramètres de facturation' } },
      { path: 'ventes/:id', component: () => import('./views/modules/SaleDetail.vue'), props: true, meta: { roles: ['admin', 'direction', 'assistante'], title: 'Pièce de vente' } },
      { path: 'ventes/:id/modifier', component: () => import('./views/modules/SaleEditor.vue'), props: true, meta: { roles: ['admin', 'direction', 'assistante'], title: 'Modifier la pièce' } },
      { path: 'depenses', component: () => import('./views/modules/ExpensesPage.vue'), meta: { roles: ['direction', 'assistante'], title: 'Dépenses' } },
      { path: 'depenses/parametres', component: () => import('./views/modules/ExpenseSettings.vue'), meta: { roles: ['admin'], title: 'Paramètres des dépenses' } },
      { path: 'depenses/nouveau', component: () => import('./views/modules/ExpenseEditor.vue'), meta: { roles: ['assistante'], title: 'Nouvel ordre de dépense' } },
      { path: 'depenses/:id', component: () => import('./views/modules/ExpenseEditor.vue'), props: true, meta: { roles: ['direction', 'assistante'], title: 'Ordre de dépense' } },
      { path: 'agenda', component: () => import('./views/modules/AgendaPage.vue'), meta: { roles: ['admin', 'direction', 'assistante'], title: 'Agenda du DG' } },
      { path: 'modeles', component: () => import('./views/modules/LettersPage.vue'), meta: { roles: ['admin', 'direction', 'assistante'], title: 'Nouveau document' } },
      { path: 'imprimer', component: () => import('./views/modules/PrinterPage.vue'), meta: { roles: ['admin', 'direction', 'assistante'], title: 'Imprimer' } },
      { path: 'scanner', component: () => import('./views/modules/ScannerPage.vue'), meta: { roles: ['admin', 'direction', 'assistante'], title: 'Scanner' } },
      { path: 'modeles/:id', component: () => import('./views/modules/LetterEditor.vue'), props: true, meta: { roles: ['admin', 'direction', 'assistante'], title: 'Document' } },
      { path: 'personnel', component: () => import('./views/modules/StaffPage.vue'), meta: { roles: ['admin', 'direction', 'assistante'], title: 'Personnel' } },
      { path: 'pointages', component: () => import('./views/modules/AttendancePage.vue'), meta: { title: 'Pointages' } },
      { path: 'conges', component: () => import('./views/modules/LeavesPage.vue'), meta: { title: 'Mes congés' } },
      { path: 'conges/demandes', component: () => import('./views/modules/LeaveDecisions.vue'), meta: { roles: ['admin', 'direction'], title: 'Demandes de congé' } },
      { path: 'conges/calendrier', component: () => import('./views/modules/LeaveCalendar.vue'), meta: { roles: ['admin', 'direction'], title: 'Calendrier des absences' } },
      { path: 'conges/soldes', component: () => import('./views/modules/LeaveBalances.vue'), meta: { roles: ['admin', 'direction'], title: 'Soldes de congés' } },
      { path: 'rapports', component: () => import('./views/modules/ReportsPage.vue'), meta: { title: 'Rapports d’activité' } },
      { path: 'documents', component: () => import('./views/modules/DocumentsPage.vue'), meta: { title: 'Documents' } },
      { path: 'espace', component: () => import('./views/modules/MySpace.vue'), meta: { roles: ['admin', 'direction'], title: 'Mes applications' } },
      { path: 'parapheur', component: () => import('./views/modules/ParapheurPage.vue'), meta: { roles: ['admin', 'direction', 'assistante'], title: 'Parapheur' } },
      { path: 'coffre', component: () => import('./views/modules/VaultPage.vue'), meta: { roles: ['admin', 'direction'], title: 'Coffre-fort' } },
      { path: 'comptes', component: () => import('./views/app/AdminUsers.vue'), meta: { roles: ['admin'], title: 'Comptes' } },
      { path: 'journal', component: () => import('./views/app/JournalPage.vue'), meta: { roles: ['admin'], title: 'Journal' } },
      { path: 'sauvegardes', component: () => import('./views/app/BackupsPage.vue'), meta: { roles: ['admin'], title: 'Sauvegardes' } },
      { path: 'sauvegardes/google', component: () => import('./views/app/GoogleReturn.vue'), meta: { roles: ['admin'], title: 'Sauvegardes' } },
      { path: 'mon-compte', component: () => import('./views/app/MyAccount.vue'), meta: { title: 'Mon compte' } },
    ],
  },
  { path: '/:rest(.*)*', redirect: '/' },
]

export const router = createRouter({ history: createWebHistory(), routes })

router.beforeEach(async (to) => {
  const user = await loadUser().catch(() => null)
  if (to.meta.public) {
    // Already signed in: the sign-in page is skipped (links in emails still open).
    if (user && to.path === '/connexion') return homeFor(user.role)
    return true
  }
  if (!user) return { path: '/connexion', query: to.fullPath !== '/' ? { suite: to.fullPath } : {} }
  if (to.meta.roles && !to.meta.roles.includes(user.role)) return homeFor(user.role)
  return true
})

router.afterEach((to) => {
  document.title = to.meta.title ? `${to.meta.title} · CIACEMS ERP` : 'CIACEMS ERP'
})
