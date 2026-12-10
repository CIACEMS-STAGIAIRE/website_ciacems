<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { roleLabels } from '../../api'
import { currentUser, homeFor, signOut } from '../../session'

const router = useRouter()
const menuOpen = ref(false)
const user = computed(() => currentUser.value!)
const initials = computed(() =>
  user.value.full_name.split(/\s+/).filter(Boolean).slice(0, 2).map((w) => w[0]!.toUpperCase()).join(''),
)
const links = computed(() => {
  const home = homeFor(user.value.role)
  const items = [{ to: home, label: home === '/bureau' ? 'Mon bureau' : home === '/direction' ? 'Tableau de bord' : 'Mon espace' }]
  if (user.value.role === 'admin') items.push({ to: '/comptes', label: 'Comptes' })
  items.push({ to: '/mon-compte', label: 'Mon compte' })
  return items
})

async function logout() {
  await signOut().catch(() => {})
  await router.replace('/connexion')
}
</script>

<template>
  <div class="shell" :class="{ open: menuOpen }">
    <aside class="sidebar">
      <div class="top">
        <RouterLink class="brand" :to="homeFor(user.role)">CIA<span>CEMS</span></RouterLink>
        <button class="burger" type="button" :aria-expanded="menuOpen" aria-label="Menu" @click="menuOpen = !menuOpen">
          <span /><span />
        </button>
      </div>
      <nav @click="menuOpen = false">
        <RouterLink v-for="l in links" :key="l.to" :to="l.to">{{ l.label }}</RouterLink>
      </nav>
      <div class="me">
        <span class="avatar" aria-hidden="true">{{ initials }}</span>
        <div>
          <strong>{{ user.full_name }}</strong>
          <small>{{ roleLabels[user.role] }}</small>
        </div>
        <button class="logout" type="button" @click="logout">Se déconnecter</button>
      </div>
    </aside>
    <main class="content">
      <RouterView v-slot="{ Component }">
        <Transition name="page" mode="out-in"><component :is="Component" /></Transition>
      </RouterView>
    </main>
  </div>
</template>

<style scoped>
.shell { min-height: 100dvh; display: grid; grid-template-columns: 248px 1fr; }
.sidebar {
  position: sticky; top: 0; height: 100dvh; background: var(--night); color: #dbe6ef;
  display: flex; flex-direction: column; padding: 24px 16px;
}
.top { display: flex; justify-content: space-between; align-items: center; padding: 0 8px 28px; }
.brand { font-size: 20px; letter-spacing: .16em; font-weight: 600; color: var(--blue); text-decoration: none; }
.brand span { color: var(--gold); }
.burger { display: none; }
nav { display: grid; gap: 2px; }
nav a {
  padding: 10px 12px; border-radius: 8px; color: #b6c7d6; text-decoration: none; font-size: 15px;
  border-left: 3px solid transparent; transition: background .15s, color .15s;
}
nav a:hover { background: var(--night-2); color: #fff; }
nav a.router-link-active { background: var(--night-2); color: #fff; border-left-color: var(--gold); }
.me {
  margin-top: auto; display: grid; grid-template-columns: auto 1fr; gap: 4px 12px; align-items: center;
  padding: 16px 8px 0; border-top: 1px solid var(--night-line);
}
.avatar { width: 38px; height: 38px; border-radius: 50%; background: var(--blue); color: #fff; display: grid; place-items: center; font-weight: 600; font-size: 14px; }
.me strong { display: block; font-size: 14px; font-weight: 600; color: #fff; }
.me small { font-size: 12px; color: #8ea6ba; }
.logout { grid-column: 1 / -1; margin-top: 12px; background: none; border: 1px solid var(--night-line); color: #c4d3df; border-radius: 8px; padding: 8px; cursor: pointer; }
.logout:hover { border-color: #8ea6ba; color: #fff; }
.content { padding: 40px clamp(20px, 4vw, 56px); min-width: 0; }
.page-enter-active, .page-leave-active { transition: opacity .18s ease, transform .18s ease; }
.page-enter-from { opacity: 0; transform: translateY(6px); }
.page-leave-to { opacity: 0; }
@media (max-width: 860px) {
  .shell { grid-template-columns: 1fr; }
  .sidebar { position: sticky; height: auto; padding: 14px 16px; z-index: 10; }
  .top { padding: 0; }
  .burger { display: grid; gap: 6px; background: none; border: 0; padding: 10px; cursor: pointer; }
  .burger span { display: block; width: 22px; height: 2px; background: #fff; }
  nav, .me { display: none; }
  .open nav { display: grid; padding-top: 16px; }
  .open .me { display: grid; }
  .content { padding: 24px 16px; }
}
</style>
