<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

// Heure d'Abidjan en direct : l'écran d'accueil de l'« OS » de l'entreprise.
const now = ref(new Date())
let timer: number | undefined
onMounted(() => (timer = window.setInterval(() => (now.value = new Date()), 1000)))
onBeforeUnmount(() => window.clearInterval(timer))

const time = (d: Date) => d.toLocaleTimeString('fr-FR', { timeZone: 'Africa/Abidjan', hour: '2-digit', minute: '2-digit' })
const date = (d: Date) =>
  d.toLocaleDateString('fr-FR', { timeZone: 'Africa/Abidjan', weekday: 'long', day: 'numeric', month: 'long' })
</script>

<template>
  <div class="auth">
    <aside class="panel">
      <div class="brand">CIA<span>CEMS</span></div>
      <div class="clock" aria-label="Heure à Abidjan">
        <time class="time">{{ time(now) }}</time>
        <p class="date">{{ date(now) }}, Abidjan</p>
      </div>
      <p class="note">Espace de travail interne. Les comptes sont créés par l'administrateur&nbsp;: aucune inscription n'est possible.</p>
    </aside>
    <main class="side">
      <div class="form-wrap">
        <RouterView v-slot="{ Component }">
          <Transition name="swap" mode="out-in">
            <component :is="Component" />
          </Transition>
        </RouterView>
      </div>
    </main>
  </div>
</template>

<style scoped>
.auth { min-height: 100dvh; display: grid; grid-template-columns: minmax(320px, 5fr) 7fr; }
.panel {
  background: var(--night); color: #e9f0f6; padding: 40px 48px; display: flex; flex-direction: column;
  justify-content: space-between; gap: 40px; position: relative; overflow: hidden;
}
.panel::after {
  content: ''; position: absolute; right: -30%; bottom: -35%; width: 90%; aspect-ratio: 1; border-radius: 50%;
  border: 1px solid var(--night-line); box-shadow: 0 0 0 60px rgba(74, 142, 196, .05), 0 0 0 140px rgba(74, 142, 196, .03);
  pointer-events: none;
}
.brand { font-size: 26px; letter-spacing: .16em; font-weight: 600; color: var(--blue); }
.brand span { color: var(--gold); }
.time { display: block; font-size: clamp(72px, 9vw, 132px); font-weight: 300; letter-spacing: -.04em; line-height: .9; font-variant-numeric: tabular-nums; }
.date { margin-top: 16px; font-size: 18px; color: #a9bccd; }
.date::first-letter { text-transform: uppercase; }
.note { max-width: 34ch; font-size: 14px; line-height: 1.6; color: #8ea6ba; position: relative; z-index: 1; }
.side { display: grid; place-items: center; padding: 48px 24px; }
.form-wrap { width: min(400px, 100%); }
.swap-enter-active, .swap-leave-active { transition: opacity .2s ease, transform .2s ease; }
.swap-enter-from { opacity: 0; transform: translateX(12px); }
.swap-leave-to { opacity: 0; transform: translateX(-12px); }
@media (max-width: 820px) {
  .auth { grid-template-columns: 1fr; grid-template-rows: auto 1fr; }
  .panel { padding: 24px; flex-direction: row; align-items: center; }
  .clock .date, .note, .panel::after { display: none; }
  .time { font-size: 32px; font-weight: 400; }
}
</style>
