<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { api, roleLabels, type Role } from '../../api'
import Icon, { type IconName } from '../../components/Icon.vue'
import SecurityCard from '../../components/SecurityCard.vue'
import { currentUser } from '../../session'
import { greeting, today } from './greeting'
import './workspace.css'

interface Account {
  id: string
  full_name: string
  role: Role
  is_active: boolean
  has_password: boolean
  locked_until: string | null
}

const isAdmin = computed(() => currentUser.value!.role === 'admin')
const accounts = ref<Account[] | null>(null)

onMounted(async () => {
  if (!isAdmin.value) return
  try {
    accounts.value = (await api<{ users: Account[] }>('/admin/users')).users
  } catch {
    accounts.value = []
  }
})

const pending = computed(() => (accounts.value ?? []).filter((a) => a.is_active && !a.has_password))
const locked = computed(() => (accounts.value ?? []).filter((a) => a.is_active && a.locked_until))
const kpis = computed<{ icon: IconName; value: number | string; label: string }[]>(() => {
  const list = accounts.value
  const n = (f: (a: Account) => boolean) => (list ? list.filter(f).length : '…')
  return [
    { icon: 'users', value: n((a) => a.is_active && a.has_password), label: 'Comptes actifs' },
    { icon: 'mail', value: n((a) => a.is_active && !a.has_password), label: 'Invitations en attente' },
    { icon: 'lock', value: n((a) => a.is_active && !!a.locked_until), label: 'Comptes verrouillés' },
    { icon: 'archive', value: n((a) => !a.is_active), label: 'Comptes désactivés' },
  ]
})

const modules: { icon: IconName; name: string; text: string; ready?: boolean }[] = [
  { icon: 'shield', name: 'Comptes et sécurité', text: 'Connexion par code email, comptes créés par l’administrateur', ready: true },
  { icon: 'folder', name: 'Projets et tâches', text: 'Avancement, échéances, tâches de chaque personne' },
  { icon: 'briefcase', name: 'Clients', text: 'Fiches, contacts, projets et factures liés' },
  { icon: 'users', name: 'Personnel', text: 'Employés, stagiaires, contrats et périodes de stage' },
  { icon: 'clock', name: 'Pointages', text: 'Arrivées, départs, retards et absences' },
  { icon: 'chart', name: 'Rapports d’activité', text: 'Rapports hebdomadaires remis par l’équipe' },
  { icon: 'file', name: 'Documents', text: 'Courriers, contrats et archives de l’assistante' },
]
</script>

<template>
  <section>
    <header class="ws-head rise d1">
      <h1>{{ greeting(currentUser!.full_name) }}</h1>
      <p>
        {{ today() }}
        <template v-if="isAdmin && accounts">
          · <strong>{{ pending.length + locked.length }} élément(s)</strong> demandent votre attention
        </template>
      </p>
    </header>

    <div class="ws-layout">
      <div class="ws-main">
        <div v-if="isAdmin" class="kpis">
          <RouterLink
            v-for="(k, i) in kpis"
            :key="k.label"
            to="/comptes"
            class="kpi rise"
            :class="[`d${i + 1}`, { lead: i === 0 }]"
            style="text-decoration: none; color: inherit"
          >
            <span class="k-icon"><Icon :name="k.icon" :size="26" /></span>
            <span class="k-dots"><Icon name="dots" :size="18" /></span>
            <strong>{{ k.value }}</strong>
            <span>{{ k.label }}</span>
          </RouterLink>
        </div>

        <section class="card rise d4">
          <div class="card-head">
            <div>
              <h2>Modules de l’ERP</h2>
              <p>Ils s’ajoutent au menu au fur et à mesure de leur mise en service.</p>
            </div>
          </div>
          <div class="modules">
            <div v-for="m in modules" :key="m.name" class="module">
              <span class="m-icon"><Icon :name="m.icon" /></span>
              <div><b>{{ m.name }}</b><small>{{ m.text }}</small></div>
              <span class="status" :class="m.ready ? 'ok' : 'next'">{{ m.ready ? 'En service' : 'Prochain lot' }}</span>
            </div>
          </div>
        </section>
      </div>

      <aside class="ws-aside">
        <SecurityCard />
        <section v-if="isAdmin" class="rise d4" style="display: grid; gap: 16px">
          <div class="aside-title"><h2>À faire</h2><small>{{ pending.length + locked.length }} en attente</small></div>
          <div v-if="accounts && !pending.length && !locked.length" class="empty">Rien en attente : tous les comptes sont actifs.</div>
          <div class="todos">
            <RouterLink v-for="a in locked" :key="a.id" to="/comptes" class="todo">
              <span class="sq"><Icon name="unlock" /></span>
              <div><b>Débloquer {{ a.full_name }}</b><small class="warn">Compte verrouillé après plusieurs échecs</small></div>
            </RouterLink>
            <RouterLink v-for="a in pending" :key="a.id" to="/comptes" class="todo">
              <span class="sq"><Icon name="mail" /></span>
              <div><b>{{ a.full_name }}</b><small>{{ roleLabels[a.role] }} · invitation non utilisée</small></div>
            </RouterLink>
          </div>
        </section>
      </aside>
    </div>
  </section>
</template>
