<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import { fmtDate, priorities, taskStatus } from '../../labels'
import type { MyTask } from '../../types'
import '../app/workspace.css'
import './modules.css'

const tasks = ref<MyTask[]>([])
const loading = ref(true)
const error = ref('')
const notice = ref('')

async function load() {
  try {
    tasks.value = (await api<{ tasks: MyTask[] }>('/tasks/mine')).tasks
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    loading.value = false
  }
}
onMounted(load)

const overdue = computed(() => tasks.value.filter((t) => t.overdue))
const groups = computed(() => [
  { key: 'en_cours', title: 'En cours', items: tasks.value.filter((t) => t.status === 'en_cours') },
  { key: 'a_faire', title: 'À faire', items: tasks.value.filter((t) => t.status === 'a_faire') },
  { key: 'en_revue', title: 'En revue', items: tasks.value.filter((t) => t.status === 'en_revue') },
])

async function setStatus(t: MyTask, status: string) {
  error.value = ''
  notice.value = ''
  try {
    await api(`/tasks/${t.id}/status`, { body: { status } })
    if (status === 'termine') notice.value = `« ${t.title} » est terminée. Bravo !`
    await load()
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  }
}
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Mes tâches</h1>
        <p>
          {{ tasks.length }} tâche(s) ouverte(s)
          <template v-if="overdue.length"> · <span class="danger-text">{{ overdue.length }} en retard</span></template>.
          Changez le statut au fil de l’avancement : la direction le voit aussitôt.
        </p>
      </div>
    </header>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>
    <p v-if="loading" class="empty">Chargement…</p>
    <p v-else-if="!tasks.length" class="empty">Aucune tâche ouverte ne vous est assignée. Profitez-en pour avancer sur vos dossiers en cours.</p>

    <div class="cols">
      <section v-for="(g, gi) in groups" :key="g.key" class="col rise" :class="`d${gi + 2}`">
        <div class="aside-title"><h2>{{ g.title }}</h2><small>{{ g.items.length }}</small></div>
        <p v-if="!g.items.length" class="empty">Rien ici.</p>
        <article v-for="t in g.items" :key="t.id" class="mt">
          <div class="mt-top">
            <span class="status" :class="priorities[t.priority]?.[1]">{{ priorities[t.priority]?.[0] }}</span>
            <small v-if="t.due_date" :class="{ 'danger-text': t.overdue }">{{ t.overdue ? 'En retard · ' : '' }}{{ fmtDate(t.due_date) }}</small>
          </div>
          <b>{{ t.title }}</b>
          <RouterLink :to="`/projets/${t.project_id}`" class="mt-proj"><Icon name="folder" :size="14" /> {{ t.project_name }}</RouterLink>
          <div class="mt-actions">
            <select class="inline-select" :class="taskStatus[t.status]?.[1]" :value="t.status" :aria-label="`Statut de ${t.title}`"
              @change="setStatus(t, ($event.target as HTMLSelectElement).value)">
              <option v-for="(v, k) in taskStatus" :key="k" :value="k">{{ v[0] }}</option>
            </select>
            <button class="btn small" type="button" @click="setStatus(t, 'termine')"><Icon name="check" :size="14" /> Terminer</button>
          </div>
        </article>
      </section>
    </div>
  </section>
</template>

<style scoped>
.cols { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 20px; align-items: start; }
.col { background: var(--tile); border-radius: 26px; padding: 20px; display: grid; gap: 12px; }
.col .empty { background: transparent; padding: 6px 0; }
.mt { background: var(--surface); border-radius: 20px; padding: 16px; display: grid; gap: 10px; transition: transform .2s var(--ease), box-shadow .2s; }
.mt:hover { transform: translateY(-2px); box-shadow: 0 12px 26px rgba(2, 31, 53, .07); }
.mt-top { display: flex; justify-content: space-between; align-items: center; gap: 8px; font-size: 13px; color: var(--muted); }
.mt b { font-size: 15px; font-weight: 600; line-height: 1.35; }
.mt-proj { display: inline-flex; align-items: center; gap: 6px; font-size: 13px; color: var(--muted); text-decoration: none; }
.mt-proj:hover { color: var(--ink); }
.mt-actions { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
.mt-actions .btn { gap: 6px; }
@media (max-width: 1100px) { .cols { grid-template-columns: 1fr; } }
</style>
