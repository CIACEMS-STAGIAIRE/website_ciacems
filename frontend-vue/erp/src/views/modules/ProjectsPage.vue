<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import { fmtDate, nullify, projectStatus } from '../../labels'
import { currentUser } from '../../session'
import type { Person, Project } from '../../types'
import '../app/workspace.css'
import './modules.css'


const router = useRouter()
const isManager = computed(() => ['admin', 'direction'].includes(currentUser.value!.role))
const projects = ref<Project[]>([])
const loading = ref(true)
const error = ref('')
const filter = ref<'actifs' | 'tous' | 'termines'>('actifs')

const shown = computed(() =>
  projects.value.filter((p) =>
    filter.value === 'tous' ? true : filter.value === 'termines' ? ['termine', 'annule'].includes(p.status) : !['termine', 'annule'].includes(p.status),
  ),
)

async function load() {
  try {
    projects.value = (await api<{ projects: Project[] }>('/projects')).projects
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    loading.value = false
  }
}
onMounted(load)

// Création (direction uniquement).
const open = ref(false)
const saving = ref(false)
const formError = ref('')
const clients = ref<{ id: string; name: string }[]>([])
const people = ref<Person[]>([])
const blank = () => ({ name: '', description: '', status: 'en_cours', client_id: '', manager_id: '', start_date: '', due_date: '' })
const form = ref(blank())

async function openCreate() {
  form.value = blank()
  formError.value = ''
  open.value = true
  const [c, p] = await Promise.all([
    api<{ clients: { id: string; name: string }[] }>('/clients').catch(() => ({ clients: [] })),
    api<{ people: typeof people.value }>('/people').catch(() => ({ people: [] })),
  ])
  clients.value = c.clients
  people.value = p.people
}

async function create() {
  saving.value = true
  formError.value = ''
  try {
    const { id } = await api<{ id: string }>('/projects', { body: nullify(form.value) })
    open.value = false
    router.push(`/projets/${id}`)
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    saving.value = false
  }
}

const pct = (p: Project) => (p.task_count ? Math.round((p.done_count / p.task_count) * 100) : 0)
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Projets</h1>
        <p v-if="isManager">Tous les projets de CIACEMS, leur avancement et leurs échéances.</p>
        <p v-else>Les projets que vous pilotez ou sur lesquels une tâche vous est confiée.</p>
      </div>
      <button v-if="isManager" class="btn" type="button" @click="openCreate"><Icon name="plus" :size="18" /> Nouveau projet</button>
    </header>

    <div class="toolbar rise d2">
      <div class="pills" role="group" aria-label="Filtrer les projets">
        <button type="button" :aria-pressed="filter === 'actifs'" @click="filter = 'actifs'">En cours et à venir</button>
        <button type="button" :aria-pressed="filter === 'termines'" @click="filter = 'termines'">Terminés</button>
        <button type="button" :aria-pressed="filter === 'tous'" @click="filter = 'tous'">Tous</button>
      </div>
      <small class="muted">{{ shown.length }} projet(s)</small>
    </div>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="loading" class="empty">Chargement…</p>
    <p v-else-if="!shown.length" class="empty">
      {{ isManager ? 'Aucun projet ici pour le moment. Créez le premier avec « Nouveau projet ».' : 'Aucun projet ne vous est encore associé.' }}
    </p>

    <div class="grid">
      <RouterLink v-for="(p, i) in shown" :key="p.id" :to="`/projets/${p.id}`" class="project rise" :class="`d${Math.min(i + 2, 5)}`">
        <div class="p-top">
          <span class="p-icon"><Icon name="folder" /></span>
          <span class="status" :class="projectStatus[p.status]?.[1]">{{ projectStatus[p.status]?.[0] }}</span>
        </div>
        <div class="p-body">
          <b>{{ p.name }}</b>
          <small>{{ p.client_name ?? 'Projet interne' }}</small>
        </div>
        <div class="p-progress">
          <div class="progress" :aria-label="`${pct(p)} % des tâches terminées`"><i :style="{ width: `${pct(p)}%` }" /></div>
          <div class="p-meta">
            <span>{{ p.done_count }}/{{ p.task_count }} tâches</span>
            <span v-if="p.overdue_count" class="danger-text">{{ p.overdue_count }} en retard</span>
            <span v-else-if="p.due_date">Échéance {{ fmtDate(p.due_date) }}</span>
          </div>
        </div>
        <div v-if="p.manager_name" class="p-lead"><Icon name="user" :size="14" /> {{ p.manager_name }}</div>
      </RouterLink>
    </div>

    <Modal :open="open" title="Nouveau projet" @close="open = false">
      <form class="form-grid" novalidate @submit.prevent="create">
        <label class="field full"><span>Nom du projet</span><input v-model.trim="form.name" required maxlength="160" /></label>
        <label class="field">
          <span>Client</span>
          <select v-model="form.client_id"><option value="">Projet interne</option><option v-for="c in clients" :key="c.id" :value="c.id">{{ c.name }}</option></select>
        </label>
        <label class="field">
          <span>Chef de projet</span>
          <select v-model="form.manager_id"><option value="">À désigner</option><option v-for="u in people" :key="u.id" :value="u.id">{{ u.full_name }}</option></select>
        </label>
        <label class="field">
          <span>Statut</span>
          <select v-model="form.status"><option v-for="(v, k) in projectStatus" :key="k" :value="k">{{ v[0] }}</option></select>
        </label>
        <span />
        <label class="field"><span>Début</span><input v-model="form.start_date" type="date" /></label>
        <label class="field"><span>Échéance</span><input v-model="form.due_date" type="date" /></label>
        <label class="field full"><span>Description</span><textarea v-model="form.description" maxlength="4000" /></label>
        <p v-if="formError" class="notice error full" role="alert">{{ formError }}</p>
        <div class="form-actions full">
          <button class="btn ghost" type="button" @click="open = false">Annuler</button>
          <button class="btn" type="submit" :disabled="saving || !form.name">{{ saving ? 'Création…' : 'Créer le projet' }}</button>
        </div>
      </form>
    </Modal>
  </section>
</template>

<style scoped>
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 16px; }
.project {
  background: var(--tile); border-radius: 26px; padding: 22px; display: grid; gap: 18px; text-decoration: none; color: var(--ink);
  transition: transform .25s var(--ease), box-shadow .25s; min-height: 230px; align-content: space-between;
}
.project:hover { transform: translateY(-3px); box-shadow: 0 16px 34px rgba(2, 31, 53, .08); }
.p-top { display: flex; justify-content: space-between; align-items: flex-start; }
.p-icon { width: 52px; height: 52px; border-radius: 16px; background: var(--surface); display: grid; place-items: center; }
.p-body b { display: block; font-size: 18px; font-weight: 650; letter-spacing: -.01em; }
.p-body small { color: var(--muted); font-size: 14px; }
.p-progress { display: grid; gap: 8px; }
.p-progress .progress { background: var(--surface); }
.p-meta { display: flex; justify-content: space-between; font-size: 13px; color: var(--muted); gap: 8px; }
.p-lead { display: flex; align-items: center; gap: 6px; font-size: 13px; color: var(--muted); }
</style>
