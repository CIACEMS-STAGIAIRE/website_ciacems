<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import { docCategories, fmtDate, fmtSize, initials, nullify, priorities, projectStatus, taskStatus } from '../../labels'
import { currentUser } from '../../session'
import type { Doc, Person, Project, Task } from '../../types'
import '../app/workspace.css'
import './modules.css'

const props = defineProps<{ id: string }>()
const router = useRouter()
const me = computed(() => currentUser.value!)
const isManager = computed(() => ['admin', 'direction'].includes(me.value.role))

const project = ref<Project | null>(null)
const tasks = ref<Task[]>([])
const canManage = ref(false)
const error = ref('')
const notice = ref('')
const people = ref<Person[]>([])
const showDone = ref(true)

function fail(e: unknown) {
  error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
}

async function load() {
  try {
    const r = await api<{ project: Project; tasks: Task[]; can_manage: boolean }>(`/projects/${props.id}`)
    project.value = r.project
    tasks.value = r.tasks
    canManage.value = r.can_manage
    if (r.can_manage && !people.value.length) people.value = (await api<{ people: Person[] }>('/people')).people
  } catch (e) {
    if (e instanceof ApiError && e.status === 404) error.value = 'Ce projet n’existe pas ou ne vous est pas accessible.'
    else fail(e)
  }
}
onMounted(load)

const docs = ref<Doc[]>([])
onMounted(async () => {
  docs.value = (await api<{ documents: Doc[] }>(`/documents?project_id=${props.id}`).catch(() => ({ documents: [] }))).documents
})

const roots = computed(() => tasks.value.filter((t) => !t.parent_id && (showDone.value || t.status !== 'termine')))
const childrenOf = (id: string) => tasks.value.filter((t) => t.parent_id === id)
const done = computed(() => tasks.value.filter((t) => t.status === 'termine').length)
const pct = computed(() => (tasks.value.length ? Math.round((done.value / tasks.value.length) * 100) : 0))
const canStatus = (t: Task) => canManage.value || t.assignee_id === me.value.id

async function setStatus(t: Task, status: string) {
  error.value = ''
  const before = t.status
  t.status = status
  try {
    await api(`/tasks/${t.id}/status`, { body: { status } })
    await load()
  } catch (e) {
    t.status = before
    fail(e)
  }
}

// Tâche : création, décomposition (sous-tâche) et modification.
const taskOpen = ref(false)
const editing = ref<Task | null>(null)
const parent = ref<Task | null>(null)
const saving = ref(false)
const formError = ref('')
const blankTask = () => ({ title: '', description: '', status: 'a_faire', priority: 'normale', assignee_id: '', due_date: '' })
const taskForm = ref(blankTask())

function newTask(p: Task | null = null) {
  editing.value = null
  parent.value = p
  taskForm.value = { ...blankTask(), assignee_id: p?.assignee_id ?? '', due_date: p?.due_date ?? '' }
  formError.value = ''
  taskOpen.value = true
}
function editTask(t: Task) {
  editing.value = t
  parent.value = null
  taskForm.value = {
    title: t.title, description: t.description ?? '', status: t.status, priority: t.priority,
    assignee_id: t.assignee_id ?? '', due_date: t.due_date ?? '',
  }
  formError.value = ''
  taskOpen.value = true
}
async function saveTask() {
  saving.value = true
  formError.value = ''
  try {
    const body = nullify(taskForm.value)
    if (editing.value) await api(`/tasks/${editing.value.id}`, { method: 'PUT', body })
    else await api(`/projects/${props.id}/tasks`, { body: { ...body, parent_id: parent.value?.id ?? null } })
    taskOpen.value = false
    await load()
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    saving.value = false
  }
}
async function removeTask(t: Task) {
  const subs = childrenOf(t.id).length
  if (!confirm(`Supprimer « ${t.title} »${subs ? ` et ses ${subs} sous-tâche(s)` : ''} ?`)) return
  try {
    await api(`/tasks/${t.id}`, { method: 'DELETE' })
    await load()
  } catch (e) {
    fail(e)
  }
}

// Projet : modification (direction) et suppression (administrateur).
const projOpen = ref(false)
const clients = ref<{ id: string; name: string }[]>([])
const projForm = ref({ name: '', description: '', status: '', client_id: '', manager_id: '', start_date: '', due_date: '' })
async function editProject() {
  const p = project.value!
  projForm.value = {
    name: p.name, description: p.description ?? '', status: p.status, client_id: p.client_id ?? '',
    manager_id: p.manager_id ?? '', start_date: p.start_date ?? '', due_date: p.due_date ?? '',
  }
  formError.value = ''
  projOpen.value = true
  clients.value = (await api<{ clients: { id: string; name: string }[] }>('/clients').catch(() => ({ clients: [] }))).clients
}
async function saveProject() {
  saving.value = true
  formError.value = ''
  try {
    await api(`/projects/${props.id}`, { method: 'PUT', body: nullify(projForm.value) })
    projOpen.value = false
    notice.value = 'Projet mis à jour.'
    await load()
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    saving.value = false
  }
}
async function removeProject() {
  if (!confirm(`Supprimer définitivement le projet « ${project.value!.name} » et toutes ses tâches ?`)) return
  try {
    await api(`/projects/${props.id}`, { method: 'DELETE' })
    router.push('/projets')
  } catch (e) {
    fail(e)
  }
}
</script>

<template>
  <section>
    <RouterLink to="/projets" class="back rise d1"><Icon name="left" :size="16" /> Projets</RouterLink>
    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <template v-if="project">
      <header class="page-head rise d1">
        <div>
          <h1>{{ project.name }}</h1>
          <p>
            {{ project.client_name ?? 'Projet interne' }}
            <template v-if="project.manager_name"> · piloté par {{ project.manager_name }}</template>
          </p>
        </div>
        <div class="row-actions">
          <button v-if="isManager" class="btn ghost" type="button" @click="editProject"><Icon name="pen" :size="16" /> Modifier</button>
          <button v-if="canManage" class="btn" type="button" @click="newTask()"><Icon name="plus" :size="18" /> Nouvelle tâche</button>
        </div>
      </header>

      <div class="ws-layout">
        <div class="ws-main">
          <section class="card rise d2">
            <div class="card-head">
              <div><h2>Tâches</h2><p>{{ done }} terminée(s) sur {{ tasks.length }}</p></div>
              <label class="toggle"><input v-model="showDone" type="checkbox" /> Afficher les tâches terminées</label>
            </div>
            <p v-if="!tasks.length" class="empty">
              {{ canManage ? 'Aucune tâche. Ajoutez-en une, puis décomposez-la en sous-tâches si besoin.' : 'Aucune tâche pour le moment.' }}
            </p>
            <ul class="tasks">
              <li v-for="t in roots" :key="t.id">
                <div class="task" :class="{ done: t.status === 'termine' }">
                  <div class="t-main">
                    <b>{{ t.title }}</b>
                    <small>
                      <span class="status" :class="priorities[t.priority]?.[1]">{{ priorities[t.priority]?.[0] }}</span>
                      <span v-if="t.due_date" :class="{ 'danger-text': t.overdue }">{{ t.overdue ? 'En retard · ' : '' }}{{ fmtDate(t.due_date) }}</span>
                      <span v-if="childrenOf(t.id).length">{{ childrenOf(t.id).filter((c) => c.status === 'termine').length }}/{{ childrenOf(t.id).length }} sous-tâches</span>
                    </small>
                  </div>
                  <span class="av" :title="t.assignee_name ?? 'Non assignée'">{{ t.assignee_name ? initials(t.assignee_name) : '—' }}</span>
                  <select
                    v-if="canStatus(t)" class="inline-select" :class="taskStatus[t.status]?.[1]" :value="t.status"
                    :aria-label="`Statut de ${t.title}`" @change="setStatus(t, ($event.target as HTMLSelectElement).value)"
                  >
                    <option v-for="(v, k) in taskStatus" :key="k" :value="k">{{ v[0] }}</option>
                  </select>
                  <span v-else class="status" :class="taskStatus[t.status]?.[1]">{{ taskStatus[t.status]?.[0] }}</span>
                  <div v-if="canManage" class="row-actions">
                    <button class="icon-btn" type="button" title="Décomposer en sous-tâches" @click="newTask(t)"><Icon name="plus" :size="16" /></button>
                    <button class="icon-btn" type="button" title="Modifier" @click="editTask(t)"><Icon name="pen" :size="16" /></button>
                    <button class="icon-btn danger" type="button" title="Supprimer" @click="removeTask(t)"><Icon name="close" :size="16" /></button>
                  </div>
                </div>
                <ul v-if="childrenOf(t.id).length" class="subtasks">
                  <li v-for="c in childrenOf(t.id)" :key="c.id" class="task sub" :class="{ done: c.status === 'termine' }">
                    <div class="t-main">
                      <b>{{ c.title }}</b>
                      <small>
                        <span v-if="c.due_date" :class="{ 'danger-text': c.overdue }">{{ c.overdue ? 'En retard · ' : '' }}{{ fmtDate(c.due_date) }}</span>
                      </small>
                    </div>
                    <span class="av" :title="c.assignee_name ?? 'Non assignée'">{{ c.assignee_name ? initials(c.assignee_name) : '—' }}</span>
                    <select
                      v-if="canStatus(c)" class="inline-select" :class="taskStatus[c.status]?.[1]" :value="c.status"
                      :aria-label="`Statut de ${c.title}`" @change="setStatus(c, ($event.target as HTMLSelectElement).value)"
                    >
                      <option v-for="(v, k) in taskStatus" :key="k" :value="k">{{ v[0] }}</option>
                    </select>
                    <span v-else class="status" :class="taskStatus[c.status]?.[1]">{{ taskStatus[c.status]?.[0] }}</span>
                    <div v-if="canManage" class="row-actions">
                      <button class="icon-btn" type="button" title="Modifier" @click="editTask(c)"><Icon name="pen" :size="16" /></button>
                      <button class="icon-btn danger" type="button" title="Supprimer" @click="removeTask(c)"><Icon name="close" :size="16" /></button>
                    </div>
                  </li>
                </ul>
              </li>
            </ul>
          </section>
        </div>

        <aside class="ws-aside">
          <section class="dark rise d3">
            <div><h2>Avancement</h2><p>Part des tâches terminées</p></div>
            <strong class="big">{{ pct }} %</strong>
            <div class="progress dark-bar"><i :style="{ width: `${pct}%` }" /></div>
            <dl class="facts">
              <div><dt>Statut</dt><dd>{{ projectStatus[project.status]?.[0] }}</dd></div>
              <div><dt>Début</dt><dd>{{ fmtDate(project.start_date, true) }}</dd></div>
              <div><dt>Échéance</dt><dd>{{ fmtDate(project.due_date, true) }}</dd></div>
              <div><dt>En retard</dt><dd>{{ project.overdue_count }} tâche(s)</dd></div>
            </dl>
          </section>
          <section v-if="project.description" class="card rise d4">
            <div class="card-head"><h2>Description</h2></div>
            <p class="desc">{{ project.description }}</p>
          </section>
          <section class="card rise d4">
            <div class="card-head"><div><h2>Documents</h2><p>{{ docs.length }} lié(s) au projet</p></div></div>
            <p v-if="!docs.length" class="empty">Aucun document. Lors du dépôt d’un document, choisissez ce projet pour le retrouver ici.</p>
            <div class="modules">
              <a v-for="d in docs" :key="d.id" :href="`/api/documents/${d.id}/file`" target="_blank" rel="noopener" class="module" style="text-decoration: none; color: inherit">
                <span class="m-icon"><Icon name="file" /></span>
                <div><b>{{ d.title }}</b><small>{{ docCategories[d.category] }} · {{ fmtSize(d.size_bytes) }}</small></div>
              </a>
            </div>
          </section>
          <button v-if="me.role === 'admin'" class="btn ghost del rise d5" type="button" @click="removeProject">Supprimer le projet</button>
        </aside>
      </div>
    </template>

    <Modal :open="taskOpen" :title="editing ? 'Modifier la tâche' : parent ? 'Nouvelle sous-tâche' : 'Nouvelle tâche'" @close="taskOpen = false">
      <p v-if="parent" class="muted">Décomposition de « {{ parent.title }} »</p>
      <form class="form-grid" novalidate @submit.prevent="saveTask">
        <label class="field full"><span>Titre</span><input v-model.trim="taskForm.title" required maxlength="200" /></label>
        <label class="field">
          <span>Assignée à</span>
          <select v-model="taskForm.assignee_id"><option value="">Personne</option><option v-for="u in people" :key="u.id" :value="u.id">{{ u.full_name }}</option></select>
        </label>
        <label class="field"><span>Échéance</span><input v-model="taskForm.due_date" type="date" /></label>
        <label class="field">
          <span>Priorité</span>
          <select v-model="taskForm.priority"><option v-for="(v, k) in priorities" :key="k" :value="k">{{ v[0] }}</option></select>
        </label>
        <label class="field">
          <span>Statut</span>
          <select v-model="taskForm.status"><option v-for="(v, k) in taskStatus" :key="k" :value="k">{{ v[0] }}</option></select>
        </label>
        <label class="field full"><span>Description</span><textarea v-model="taskForm.description" maxlength="4000" /></label>
        <p v-if="formError" class="notice error full" role="alert">{{ formError }}</p>
        <div class="form-actions full">
          <button class="btn ghost" type="button" @click="taskOpen = false">Annuler</button>
          <button class="btn" type="submit" :disabled="saving || !taskForm.title">{{ saving ? 'Enregistrement…' : 'Enregistrer' }}</button>
        </div>
      </form>
    </Modal>

    <Modal :open="projOpen" title="Modifier le projet" @close="projOpen = false">
      <form class="form-grid" novalidate @submit.prevent="saveProject">
        <label class="field full"><span>Nom du projet</span><input v-model.trim="projForm.name" required maxlength="160" /></label>
        <label class="field">
          <span>Client</span>
          <select v-model="projForm.client_id"><option value="">Projet interne</option><option v-for="c in clients" :key="c.id" :value="c.id">{{ c.name }}</option></select>
        </label>
        <label class="field">
          <span>Chef de projet</span>
          <select v-model="projForm.manager_id"><option value="">À désigner</option><option v-for="u in people" :key="u.id" :value="u.id">{{ u.full_name }}</option></select>
        </label>
        <label class="field">
          <span>Statut</span>
          <select v-model="projForm.status"><option v-for="(v, k) in projectStatus" :key="k" :value="k">{{ v[0] }}</option></select>
        </label>
        <span />
        <label class="field"><span>Début</span><input v-model="projForm.start_date" type="date" /></label>
        <label class="field"><span>Échéance</span><input v-model="projForm.due_date" type="date" /></label>
        <label class="field full"><span>Description</span><textarea v-model="projForm.description" maxlength="4000" /></label>
        <p v-if="formError" class="notice error full" role="alert">{{ formError }}</p>
        <div class="form-actions full">
          <button class="btn ghost" type="button" @click="projOpen = false">Annuler</button>
          <button class="btn" type="submit" :disabled="saving || !projForm.name">{{ saving ? 'Enregistrement…' : 'Enregistrer' }}</button>
        </div>
      </form>
    </Modal>
  </section>
</template>

<style scoped>
.toggle { display: flex; align-items: center; gap: 8px; font-size: 13px; color: var(--muted); cursor: pointer; white-space: nowrap; }
.tasks, .subtasks { list-style: none; display: grid; gap: 4px; padding: 0; margin: 0; }
.tasks > li { border-top: 1px solid var(--line); padding: 6px 0; }
.tasks > li:first-child { border-top: 0; }
.task { display: flex; align-items: center; gap: 14px; padding: 10px; border-radius: 16px; transition: background .2s; }
.task:hover { background: var(--frame); }
.task.done b { color: var(--muted); text-decoration: line-through; }
.t-main { flex: 1; min-width: 0; display: grid; gap: 6px; }
.t-main b { font-size: 15px; font-weight: 600; }
.t-main small { display: flex; gap: 10px; align-items: center; flex-wrap: wrap; font-size: 13px; color: var(--muted); }
.subtasks { margin-left: 28px; padding-left: 14px; border-left: 2px solid var(--tile); }
.task.sub b { font-weight: 500; font-size: 14px; }
.big { font-size: 48px; font-weight: 700; letter-spacing: -.04em; line-height: 1; }
.dark-bar { background: rgba(255, 255, 255, .12); }
.dark-bar i { background: var(--gold); }
.facts { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; margin: 0; }
.facts dt { font-size: 13px; color: #a9bdd0; }
.facts dd { margin: 2px 0 0; font-weight: 600; }
.del { color: var(--red); }
.desc { white-space: pre-line; line-height: 1.6; color: var(--ink); font-size: 15px; }
@media (max-width: 640px) { .task { flex-wrap: wrap; } .task .row-actions { width: 100%; } }
</style>
