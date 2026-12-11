<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { api, roleLabels, type Role } from '../../api'
import HoursChart from '../../components/HoursChart.vue'
import Icon, { type IconName } from '../../components/Icon.vue'
import SecurityCard from '../../components/SecurityCard.vue'
import { fmtDate, priorities } from '../../labels'
import { currentUser } from '../../session'
import type { MyTask } from '../../types'
import { greeting, today } from './greeting'
import './workspace.css'

interface Dashboard {
  staff_total: number
  present_today: number
  late_today: number
  projects_active: number
  tasks_open: number
  tasks_overdue: number
  clients_active: number
  hours: { day: string; hours: number; people: number }[]
  my_tasks: MyTask[]
  reports_pending: number
  documents_recent: number
  leaves_to_decide: number
  on_leave_today: number
}
interface Account {
  id: string
  full_name: string
  role: Role
  is_active: boolean
  has_password: boolean
  locked_until: string | null
}

const isAdmin = computed(() => currentUser.value!.role === 'admin')
const dash = ref<Dashboard | null>(null)
const accounts = ref<Account[]>([])

onMounted(async () => {
  const [d, a] = await Promise.all([
    api<Dashboard>('/dashboard').catch(() => null),
    isAdmin.value ? api<{ users: Account[] }>('/admin/users').catch(() => ({ users: [] })) : { users: [] },
  ])
  dash.value = d
  accounts.value = a.users
})

const pending = computed(() => accounts.value.filter((a) => a.is_active && !a.has_password))
const locked = computed(() => accounts.value.filter((a) => a.is_active && a.locked_until))
const attention = computed(() => (dash.value?.tasks_overdue ?? 0) + (dash.value?.reports_pending ?? 0) + (dash.value?.leaves_to_decide ?? 0) + pending.value.length + locked.value.length)

const kpis = computed<{ icon: IconName; value: string; label: string; to: string; warn?: boolean }[]>(() => {
  const d = dash.value
  const v = (n?: number) => (d ? String(n) : '…')
  return [
    { icon: 'users', value: d ? `${d.present_today}/${d.staff_total}` : '…', label: d?.late_today ? `Présents aujourd’hui, dont ${d.late_today} en retard` : 'Présents aujourd’hui', to: '/pointages' },
    { icon: 'folder', value: v(d?.projects_active), label: 'Projets en cours', to: '/projets' },
    { icon: 'check', value: v(d?.tasks_overdue), label: `Tâches en retard sur ${d?.tasks_open ?? '…'} ouvertes`, to: '/projets', warn: !!d?.tasks_overdue },
    { icon: 'briefcase', value: v(d?.clients_active), label: 'Clients actifs', to: '/clients' },
  ]
})
const totalHours = computed(() => Math.round((dash.value?.hours ?? []).reduce((n, h) => n + h.hours, 0)))

const modules: { icon: IconName; name: string; text: string; to?: string }[] = [
  { icon: 'folder', name: 'Projets et tâches', text: 'Avancement, échéances, sous-tâches et assignations', to: '/projets' },
  { icon: 'briefcase', name: 'Clients', text: 'Fiches, contacts et projets liés', to: '/clients' },
  { icon: 'users', name: 'Personnel', text: 'Postes, contrats, périodes de stage', to: '/personnel' },
  { icon: 'clock', name: 'Pointages', text: 'Arrivées, départs et retards', to: '/pointages' },
  { icon: 'chart', name: 'Rapports d’activité', text: 'Rapports hebdomadaires remis par l’équipe', to: '/rapports' },
  { icon: 'file', name: 'Documents', text: 'Courriers, contrats, devis, factures et archives', to: '/documents' },
  { icon: 'pen', name: 'Parapheur', text: 'Documents à signer, préparés par l’assistante', to: '/parapheur' },
  { icon: 'lock', name: 'Applications et coffre-fort', text: 'Vos raccourcis et vos codes d’accès chiffrés', to: '/espace' },
]
</script>

<template>
  <section>
    <header class="ws-head rise d1">
      <h1>{{ greeting(currentUser!.full_name) }}</h1>
      <p>
        {{ today() }}
        <template v-if="dash"> · <strong>{{ attention }} élément(s)</strong> demandent votre attention</template>
      </p>
      <RouterLink v-if="dash?.leaves_to_decide" to="/conges/demandes" class="leave-link">
        <Icon name="calendar" :size="16" /> {{ dash.leaves_to_decide }} congé{{ dash.leaves_to_decide > 1 ? 's' : '' }} à traiter <Icon name="right" :size="14" />
      </RouterLink>
    </header>

    <div class="ws-layout">
      <div class="ws-main">
        <div class="kpis">
          <RouterLink
            v-for="(k, i) in kpis" :key="k.label" :to="k.to" class="kpi rise" :class="[`d${i + 1}`, { lead: i === 0 }]"
            style="text-decoration: none; color: inherit"
          >
            <span class="k-icon"><Icon :name="k.icon" :size="26" /></span>
            <span class="k-dots"><Icon name="dots" :size="18" /></span>
            <strong :style="k.warn ? { color: 'var(--red)' } : undefined">{{ k.value }}</strong>
            <span>{{ k.label }}</span>
          </RouterLink>
        </div>

        <section class="card rise d4">
          <div class="card-head">
            <div><h2>Heures pointées par jour</h2><p>14 derniers jours · {{ totalHours }} h au total</p></div>
          </div>
          <HoursChart v-if="dash" :data="dash.hours" />
          <p v-else class="empty">Chargement…</p>
        </section>

        <section class="card rise d5">
          <div class="card-head"><div><h2>Modules</h2><p>Tous les modules de l’ERP interne.</p></div></div>
          <div class="modules">
            <component :is="m.to ? 'RouterLink' : 'div'" v-for="m in modules" :key="m.name" :to="m.to" class="module" style="text-decoration: none; color: inherit">
              <span class="m-icon"><Icon :name="m.icon" /></span>
              <div><b>{{ m.name }}</b><small>{{ m.text }}</small></div>
              <span class="status" :class="m.to ? 'ok' : 'next'">{{ m.to ? 'En service' : 'Prochain lot' }}</span>
            </component>
          </div>
        </section>
      </div>

      <aside class="ws-aside">
        <section class="rise d3" style="display: grid; gap: 16px">
          <div class="aside-title"><h2>À faire</h2><RouterLink to="/mes-taches" class="muted" style="font-size: 13px">Toutes mes tâches</RouterLink></div>
          <div v-if="dash && !dash.my_tasks.length && !dash.reports_pending && !pending.length && !locked.length" class="empty">Rien en attente pour vous.</div>
          <div class="todos">
            <RouterLink v-for="a in locked" :key="a.id" to="/comptes" class="todo">
              <span class="sq"><Icon name="unlock" /></span>
              <div><b>Débloquer {{ a.full_name }}</b><small class="warn">Compte verrouillé après plusieurs échecs</small></div>
            </RouterLink>
            <RouterLink v-if="dash?.reports_pending" to="/rapports" class="todo">
              <span class="sq"><Icon name="chart" /></span>
              <div><b>{{ dash.reports_pending }} rapport(s) d’activité à lire</b><small>Remis par l’équipe, en attente de validation</small></div>
            </RouterLink>
            <RouterLink v-for="t in dash?.my_tasks ?? []" :key="t.id" :to="`/projets/${t.project_id}`" class="todo">
              <span class="sq"><Icon name="check" /></span>
              <div>
                <b>{{ t.title }}</b>
                <small :class="{ warn: t.overdue }">{{ t.project_name }} · {{ t.due_date ? (t.overdue ? 'en retard, ' : '') + fmtDate(t.due_date) : priorities[t.priority]?.[0] }}</small>
              </div>
            </RouterLink>
            <RouterLink v-for="a in pending" :key="a.id" to="/comptes" class="todo">
              <span class="sq"><Icon name="mail" /></span>
              <div><b>{{ a.full_name }}</b><small>{{ roleLabels[a.role] }} · invitation non utilisée</small></div>
            </RouterLink>
          </div>
        </section>
        <SecurityCard />
      </aside>
    </div>
  </section>
</template>

<style scoped>
.leave-link { display: inline-flex; align-items: center; gap: 6px; margin-top: 10px; padding: 6px 12px; border-radius: 999px; background: #fdf1d4; color: #8a5a00; font-size: 14px; font-weight: 600; text-decoration: none; }
.leave-link:hover { background: #fbe6b3; }
</style>
