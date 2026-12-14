<script setup lang="ts">
// Les rendez-vous du jour de la direction, pour les pages d’accueil du DG et de l’assistante.
import { onMounted, ref } from 'vue'
import { api } from '../api'
import { type AgendaEvent } from '../agenda'
import { fmtTime, todayIso } from '../labels'
import Icon from './Icon.vue'

defineProps<{ title?: string }>()
const events = ref<AgendaEvent[] | null>(null)
const now = Date.now()
onMounted(async () => {
  const d = todayIso()
  events.value = (await api<{ events: AgendaEvent[] }>(`/agenda?from=${d}&to=${d}`).catch(() => ({ events: [] }))).events
})
const past = (e: AgendaEvent) => !e.all_day && Date.parse(e.ends_at) < now
</script>

<template>
  <section class="card today-agenda">
    <div class="ta-head">
      <h2>{{ title ?? 'Agenda du jour' }}</h2>
      <RouterLink to="/agenda" class="link">Ouvrir l’agenda</RouterLink>
    </div>
    <p v-if="events && !events.length" class="calm"><Icon name="calendar" :size="18" /> Aucun rendez-vous aujourd’hui.</p>
    <ul v-else-if="events" class="ta-list">
      <li v-for="e in events" :key="e.id" :class="[e.kind ?? 'busy', { past: past(e) }]">
        <span class="when">{{ e.all_day ? 'Journée' : fmtTime(e.starts_at) }}</span>
        <span class="what"><b>{{ e.title }}</b><small v-if="e.location">{{ e.location }}</small></span>
      </li>
    </ul>
    <p v-else class="calm">Chargement…</p>
  </section>
</template>

<style scoped>
.today-agenda { padding: 22px 22px 16px; }
.ta-head { display: flex; justify-content: space-between; align-items: baseline; gap: 12px; margin-bottom: 10px; }
.ta-head h2 { margin: 0; font-size: 18px; }
.link { color: var(--blue); font-size: 14px; font-weight: 600; text-decoration: none; }
.calm { display: flex; gap: 8px; align-items: center; color: var(--muted); font-size: 14px; margin: 6px 0; }
.ta-list { list-style: none; margin: 0; padding: 0; display: grid; gap: 6px; }
.ta-list li { display: flex; gap: 12px; padding: 9px 12px; border-radius: 12px; background: #dcebf8; border-left: 4px solid var(--blue); }
.ta-list li.reunion { background: #e7e2f8; border-left-color: #6b4fc9; }
.ta-list li.deplacement { background: #fdf1d4; border-left-color: var(--gold); }
.ta-list li.autre, .ta-list li.busy { background: var(--tile); border-left-color: var(--night-3); }
.ta-list li.past { opacity: .55; }
.when { font-family: var(--mono); font-size: 13px; color: var(--muted); min-width: 58px; padding-top: 1px; }
.what { display: flex; flex-direction: column; min-width: 0; }
.what b { font-size: 14px; font-weight: 650; }
.what small { font-size: 13px; color: var(--muted); }
</style>
