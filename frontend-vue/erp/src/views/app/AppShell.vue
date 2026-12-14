<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { roleLabels } from '../../api'
import Icon from '../../components/Icon.vue'
import NotificationBell from '../../components/NotificationBell.vue'
import PrintDialog from '../../components/PrintDialog.vue'
import { navFor } from '../../nav'
import { currentUser, homeFor, signOut } from '../../session'

const router = useRouter()
const route = useRoute()

// Un lien avec filtre (/documents?vue=courrier) n'est actif que sur ce filtre ;
// un lien simple l'est sur sa page et ses sous-pages (/projets/…), sauf quand un
// lien filtré du menu correspond exactement à l'adresse.
function isActive(to: string): boolean {
  const [path, query] = to.split('?')
  if (query) return route.fullPath === to
  const filtered = groups.value.some((g) => g.items.some((it) => it.to?.includes('?') && it.to === route.fullPath))
  const matches = (p: string) => route.path === p || route.path.startsWith(`${p}/`)
  // The most specific item wins: /conges/demandes lights « Demandes », not « Mes congés ».
  const longer = groups.value.some((g) => g.items.some((it) => it.to && !it.to.includes('?') && it.to.length > path!.length && it.to.startsWith(path!) && matches(it.to)))
  return matches(path!) && !filtered && !longer
}
const user = computed(() => currentUser.value!)
const groups = computed(() => navFor(user.value.role))
const initials = computed(() =>
  user.value.full_name.split(/\s+/).filter(Boolean).slice(0, 2).map((w) => w[0]!.toUpperCase()).join(''),
)

const mini = ref(localStorage.getItem('erp.menu') === 'mini')
watch(mini, (v) => localStorage.setItem('erp.menu', v ? 'mini' : 'full'))
const mobileOpen = ref(false)
watch(() => route.fullPath, () => (mobileOpen.value = false))

const menuOpen = ref(false)
const menuRef = ref<HTMLElement>()
function onDoc(e: MouseEvent) {
  if (menuOpen.value && menuRef.value && !menuRef.value.contains(e.target as Node)) menuOpen.value = false
}
onMounted(() => document.addEventListener('click', onDoc))
onBeforeUnmount(() => document.removeEventListener('click', onDoc))

async function logout() {
  await signOut().catch(() => {})
  await router.replace('/connexion')
}
</script>

<template>
  <div class="page">
    <div class="frame" :class="{ mini }">
      <aside class="side" :class="{ open: mobileOpen }">
        <div class="brand">
          <RouterLink :to="homeFor(user.role)" class="brand-link" aria-label="CIACEMS, accueil">
            <img src="/logo-mark.png" alt="" width="40" height="26" />
            <span class="lbl"><b>CIACEMS</b><small>Espace interne</small></span>
          </RouterLink>
          <button class="burger" type="button" :aria-expanded="mobileOpen" aria-label="Menu" @click="mobileOpen = !mobileOpen">
            <Icon :name="mobileOpen ? 'close' : 'menu'" :size="22" />
          </button>
        </div>
        <button class="collapse" type="button" :aria-label="mini ? 'Déplier le menu' : 'Replier le menu'" @click="mini = !mini">
          <Icon :name="mini ? 'right' : 'left'" :size="16" />
        </button>

        <nav class="nav" aria-label="Navigation principale">
          <template v-for="g in groups" :key="g.title">
            <span class="group lbl">{{ g.title }}</span>
            <template v-for="it in g.items" :key="it.label">
              <RouterLink
                v-if="it.to" :to="it.to" class="item" :class="{ on: isActive(it.to) }" active-class="" exact-active-class=""
                :aria-current="isActive(it.to) ? 'page' : undefined" :title="mini ? it.label : undefined"
              >
                <Icon :name="it.icon" /><span class="lbl">{{ it.label }}</span>
              </RouterLink>
              <span v-else class="item soon" :title="`${it.label} : bientôt disponible`" aria-disabled="true">
                <Icon :name="it.icon" /><span class="lbl">{{ it.label }}</span><span class="tag lbl">Bientôt</span>
              </span>
            </template>
          </template>
        </nav>

        <div class="me">
          <span class="avatar">{{ initials }}</span>
          <span class="lbl"><b>{{ user.full_name }}</b><small>{{ roleLabels[user.role] }}</small></span>
        </div>
      </aside>

      <section class="main">
        <header class="top">
          <div class="actions">
            <RouterLink v-if="['admin', 'direction', 'assistante'].includes(user.role)" to="/agenda" class="ibtn" title="Agenda du DG" aria-label="Agenda du DG"><Icon name="calendar" /></RouterLink>
            <NotificationBell />
            <div ref="menuRef" class="who">
              <button class="who-btn" type="button" :aria-expanded="menuOpen" aria-haspopup="menu" @click="menuOpen = !menuOpen">
                <span class="avatar big">{{ initials }}</span>
                <Icon name="down" :size="18" />
              </button>
              <Transition name="pop">
                <div v-if="menuOpen" class="menu" role="menu">
                  <div class="menu-head"><b>{{ user.full_name }}</b><small>{{ user.email }}</small></div>
                  <RouterLink to="/mon-compte" role="menuitem" @click="menuOpen = false"><Icon name="lock" :size="18" /> Mot de passe et sécurité</RouterLink>
                  <button type="button" role="menuitem" @click="logout"><Icon name="logout" :size="18" /> Se déconnecter</button>
                </div>
              </Transition>
            </div>
          </div>
        </header>
        <RouterView v-slot="{ Component }">
          <Transition name="page" mode="out-in"><component :is="Component" /></Transition>
        </RouterView>
      </section>
    </div>
    <PrintDialog />
  </div>
</template>

<style scoped>
/* Pleine page : pas de marge ni de cadre autour (ceux des maquettes ne servaient qu'à la présentation). */
.page { min-height: 100dvh; background: var(--frame); }
.frame {
  min-height: 100dvh; background: var(--frame);
  padding: 20px; display: grid; grid-template-columns: 264px minmax(0, 1fr); gap: 32px; transition: grid-template-columns .35s var(--ease);
}
.frame.mini { grid-template-columns: 92px minmax(0, 1fr); }

.side {
  position: sticky; top: 20px; align-self: start; height: calc(100dvh - 40px);
  background: var(--night); color: #a9bdd0; border-radius: 28px; padding: 26px 16px 18px; display: flex; flex-direction: column;
}
.brand { display: flex; align-items: center; justify-content: space-between; padding: 0 8px; }
.brand-link { display: flex; align-items: center; gap: 12px; text-decoration: none; color: #fff; min-width: 0; }
.brand-link img { width: 40px; height: auto; flex: none; }
.lbl { min-width: 0; }
.brand-link b { display: block; font-size: 18px; font-weight: 700; letter-spacing: .02em; }
.brand-link small { display: block; font-size: 12px; color: #7f97ad; }
.burger { display: none; }
.collapse {
  position: absolute; top: 86px; right: -18px; width: 36px; height: 36px; border-radius: 50%; border: 4px solid var(--frame);
  background: #fff; color: var(--night); display: grid; place-items: center; cursor: pointer; padding: 0; z-index: 2;
  transition: transform .2s var(--ease);
}
.collapse:hover { transform: scale(1.08); }

.nav { display: flex; flex-direction: column; gap: 2px; margin-top: 40px; overflow-y: auto; scrollbar-width: thin; scrollbar-color: rgba(255, 255, 255, .15) transparent; min-height: 0; flex: 0 1 auto; }
.group { font-size: 12px; color: #61809b; padding: 16px 14px 8px; }
.group:first-child { padding-top: 0; }
.item {
  position: relative; display: flex; align-items: center; gap: 14px; min-height: 48px; padding: 0 14px; border-radius: 14px;
  color: #a9bdd0; text-decoration: none; font-size: 15px; font-weight: 500; transition: background .2s, color .2s;
}
.item svg { flex: none; }
a.item:hover { background: rgba(255, 255, 255, .06); color: #fff; }
a.item.on { color: #fff; background: rgba(255, 255, 255, .08); }
a.item.on::before {
  content: ''; position: absolute; left: -16px; top: 10px; bottom: 10px; width: 4px; border-radius: 0 4px 4px 0; background: #fff;
}
.item.soon { color: #5f7a93; cursor: default; }
.tag { margin-left: auto; font-size: 11px; color: #8aa3b9; border: 1px solid #23435f; border-radius: 999px; padding: 2px 8px; }

.me { flex: none; margin-top: auto; padding: 14px 8px 0; display: flex; align-items: center; gap: 12px; border-top: 1px solid rgba(255, 255, 255, .08); }
.me b { display: block; font-size: 14px; color: #fff; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.me small { display: block; font-size: 12px; color: #7f97ad; }
.avatar {
  width: 40px; height: 40px; border-radius: 50%; background: var(--blue); color: #fff; display: grid; place-items: center;
  font-weight: 600; font-size: 14px; flex: none; box-shadow: 0 0 0 2px rgba(237, 168, 3, .9);
}
.avatar.big { width: 52px; height: 52px; font-size: 16px; }

.mini .lbl { display: none; }
.mini .item { justify-content: center; padding: 0; }
.mini .brand { justify-content: center; padding: 0; }
.mini .me { justify-content: center; padding-inline: 0; }

.main { min-width: 0; padding: 4px 4px 24px; position: relative; }
.top { position: absolute; right: 4px; top: 4px; z-index: 5; }
.actions { display: flex; align-items: center; gap: 6px; }
.ibtn { width: 46px; height: 46px; border-radius: 14px; display: grid; place-items: center; color: var(--ink); opacity: .5; }
a.ibtn { opacity: .8; }
a.ibtn:hover { opacity: 1; background: var(--tile); }
.who { position: relative; margin-left: 10px; }
.who-btn { display: flex; align-items: center; gap: 8px; background: none; border: 0; padding: 0; cursor: pointer; color: var(--ink); }
.menu {
  position: absolute; right: 0; top: calc(100% + 10px); width: 280px; background: #fff; border-radius: 20px; padding: 8px;
  box-shadow: 0 20px 50px rgba(2, 31, 53, .16); display: grid;
}
.menu-head { padding: 12px 12px 14px; border-bottom: 1px solid var(--line); margin-bottom: 6px; }
.menu-head b { display: block; font-size: 15px; }
.menu-head small { color: var(--muted); font-size: 13px; }
.menu a, .menu button {
  display: flex; align-items: center; gap: 12px; padding: 12px; border-radius: 12px; border: 0; background: none;
  color: var(--ink); text-decoration: none; font-size: 14px; font-weight: 500; cursor: pointer; text-align: left;
}
.menu a:hover, .menu button:hover { background: var(--frame); }
.pop-enter-active, .pop-leave-active { transition: opacity .18s, transform .18s var(--ease); transform-origin: top right; }
.pop-enter-from, .pop-leave-to { opacity: 0; transform: scale(.96) translateY(-4px); }
.page-enter-active, .page-leave-active { transition: opacity .22s var(--ease), transform .22s var(--ease); }
.page-enter-from { opacity: 0; transform: translateY(8px); }
.page-leave-to { opacity: 0; }

@media (max-width: 960px) {
  .page { padding: 0; }
  .frame, .frame.mini { grid-template-columns: 1fr; border-radius: 0; padding: 12px; gap: 16px; min-height: 100dvh; }
  .side { position: sticky; top: 12px; height: auto; min-height: 0; padding: 14px 16px; z-index: 10; border-radius: 22px; }
  .collapse { display: none; }
  .burger { display: grid; background: none; border: 0; color: #fff; padding: 6px; cursor: pointer; }
  .nav, .me { display: none; }
  .side.open .nav { display: flex; margin-top: 18px; }
  .side.open .me { display: flex; margin-top: 12px; }
  .mini .lbl { display: initial; }
  .top { position: static; display: flex; justify-content: flex-end; margin-bottom: 8px; }
  .ibtn { display: none; }
}
/* Écrans peu hauts : menu plus serré pour que tout tienne sans défiler. */
@media (min-width: 961px) and (max-height: 980px) {
  .nav { margin-top: 26px; }
  .group { padding: 12px 14px 6px; }
  .group:first-child { padding-top: 0; }
  .item { min-height: 41px; }
}
</style>
