<script setup lang="ts">
// La cloche : ce qui attend la personne. Rechargée chaque minute et à chaque changement de page.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api } from '../api'
import { badge, isNew, type Notice } from '../notifications'
import { currentUser } from '../session'
import Icon, { type IconName } from './Icon.vue'

defineProps<{ dark?: boolean }>()
const route = useRoute()
const router = useRouter()
const items = ref<Notice[]>([])
const open = ref(false)
const root = ref<HTMLElement>()
const key = computed(() => `erp.notifications.vu.${currentUser.value?.id ?? ''}`)
const seenAt = ref<string | null>(localStorage.getItem(key.value))
const count = computed(() => badge(items.value, seenAt.value))

async function load() {
  const r = await api<{ items: Notice[] }>('/notifications').catch(() => null)
  if (r) items.value = r.items
}

function toggle() {
  open.value = !open.value
  if (open.value) {
    load()
  } else markSeen()
}
// Les nouvelles affichées sont « vues » à la fermeture : elles restent en évidence pendant la lecture.
function markSeen() {
  const now = new Date().toISOString()
  seenAt.value = now
  localStorage.setItem(key.value, now)
}
function go(n: Notice) {
  open.value = false
  markSeen()
  if (n.to) router.push(n.to)
}
function onDoc(e: MouseEvent) {
  if (open.value && root.value && !root.value.contains(e.target as Node)) {
    open.value = false
    markSeen()
  }
}
function onKey(e: KeyboardEvent) {
  if (e.key === 'Escape' && open.value) {
    open.value = false
    markSeen()
  }
}

let timer: number | undefined
onMounted(() => {
  load()
  timer = window.setInterval(() => document.visibilityState === 'visible' && load(), 60_000)
  document.addEventListener('click', onDoc)
  document.addEventListener('keydown', onKey)
})
onBeforeUnmount(() => {
  clearInterval(timer)
  document.removeEventListener('click', onDoc)
  document.removeEventListener('keydown', onKey)
})
watch(() => route.fullPath, load)

const icons: Record<string, IconName> = {
  a_signer: 'pen',
  parapheur_refuse: 'pen',
  parapheur_signe: 'tick',
  conges_a_traiter: 'calendar',
  conge_decide: 'calendar',
  rapports_a_lire: 'note',
  rapport_a_revoir: 'note',
  taches_en_retard: 'check',
  agenda: 'clock',
}
const actions = computed(() => items.value.filter((n) => n.action))
const news = computed(() => items.value.filter((n) => !n.action))
const label = computed(() => (count.value ? `Notifications : ${count.value} en attente` : 'Notifications'))
</script>

<template>
  <div ref="root" class="bell" :class="{ dark }">
    <button type="button" class="bell-btn" :aria-label="label" :title="label" :aria-expanded="open" aria-haspopup="true" @click="toggle">
      <Icon name="bell" />
      <span v-if="count" class="dot" aria-hidden="true">{{ count > 9 ? '9+' : count }}</span>
    </button>
    <Transition name="pop">
      <div v-if="open" class="panel" role="dialog" aria-label="Notifications">
        <div class="p-head"><b>Notifications</b><small v-if="actions.length">{{ actions.length }} à traiter</small></div>
        <p v-if="!items.length" class="calm"><Icon name="tick" :size="18" /> Rien ne vous attend. Bonne journée !</p>
        <template v-if="actions.length">
          <h3>À faire</h3>
          <button v-for="(n, i) in actions" :key="`a${i}`" type="button" class="it" :class="{ urgent: n.urgent }" @click="go(n)">
            <span class="ic"><Icon :name="icons[n.kind] ?? 'bell'" :size="16" /></span>
            <span class="tx"><b>{{ n.title }}<em v-if="n.urgent" class="status danger">Urgent</em></b><small v-if="n.detail">{{ n.detail }}</small></span>
          </button>
        </template>
        <template v-if="news.length">
          <h3>Pour information</h3>
          <button v-for="(n, i) in news" :key="`n${i}`" type="button" class="it" :class="{ fresh: isNew(n, seenAt) }" @click="go(n)">
            <span class="ic"><Icon :name="icons[n.kind] ?? 'bell'" :size="16" /></span>
            <span class="tx"><b>{{ n.title }}</b><small v-if="n.detail">{{ n.detail }}</small></span>
          </button>
        </template>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.bell { position: relative; }
.bell-btn { position: relative; width: 46px; height: 46px; border-radius: 14px; display: grid; place-items: center; color: var(--ink); background: none; border: 0; cursor: pointer; opacity: .8; }
.bell-btn:hover, .bell-btn[aria-expanded='true'] { opacity: 1; background: var(--tile); }
.dot { position: absolute; top: 6px; right: 5px; min-width: 18px; height: 18px; padding: 0 5px; border-radius: 9px; background: var(--red); color: #fff; font-size: 11px; font-weight: 700; display: grid; place-items: center; box-shadow: 0 0 0 2px var(--frame); }
.panel {
  position: absolute; right: 0; top: calc(100% + 10px); width: 380px; max-width: calc(100vw - 32px); max-height: min(70vh, 560px); overflow-y: auto;
  background: #fff; border-radius: 20px; padding: 8px; box-shadow: 0 20px 50px rgba(2, 31, 53, .16); z-index: 30; text-align: left;
}
.p-head { display: flex; justify-content: space-between; align-items: baseline; padding: 10px 12px 8px; }
.p-head b { font-size: 16px; color: var(--ink); }
.p-head small { color: var(--muted); font-size: 13px; }
h3 { margin: 8px 12px 4px; font-size: 12px; font-weight: 600; color: var(--soft); text-transform: uppercase; letter-spacing: .04em; }
.calm { display: flex; gap: 8px; align-items: center; color: var(--muted); font-size: 14px; margin: 6px 12px 12px; }
.it { display: flex; gap: 12px; width: 100%; border: 0; background: none; text-align: left; font: inherit; color: var(--ink); padding: 10px 12px; border-radius: 14px; cursor: pointer; }
.it:hover { background: var(--frame); }
.ic { flex: none; width: 32px; height: 32px; border-radius: 10px; background: var(--tile); display: grid; place-items: center; color: var(--night); }
.it.urgent .ic { background: #fde2e0; color: var(--red); }
.it.fresh .ic { background: #dcebf8; color: var(--blue); }
.it.fresh b::after { content: ''; display: inline-block; width: 7px; height: 7px; border-radius: 50%; background: var(--blue); margin-left: 6px; vertical-align: middle; }
.tx { display: grid; gap: 2px; min-width: 0; }
.tx b { font-size: 14px; font-weight: 600; line-height: 1.35; }
.tx b .status { margin-left: 6px; font-style: normal; vertical-align: 1px; }
.tx small { color: var(--muted); font-size: 13px; line-height: 1.4; overflow-wrap: anywhere; }
@media (max-width: 640px) {
  .panel { position: fixed; left: 12px; right: 12px; top: 72px; width: auto; max-width: none; max-height: calc(100vh - 96px); }
}
.pop-enter-active, .pop-leave-active { transition: opacity .18s, transform .18s var(--ease); transform-origin: top right; }
.pop-enter-from, .pop-leave-to { opacity: 0; transform: scale(.96) translateY(-4px); }
</style>
