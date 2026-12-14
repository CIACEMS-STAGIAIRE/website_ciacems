<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { api, ApiError } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import { clientKinds, fmtDate, initials, nullify, projectStatus } from '../../labels'
import type { Client, Project } from '../../types'
import '../app/workspace.css'
import './modules.css'

const clients = ref<Client[]>([])
const archived = ref(false)
const loading = ref(true)
const error = ref('')
const notice = ref('')
const search = ref('')

function fail(e: unknown) {
  error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
}
async function load() {
  loading.value = true
  try {
    clients.value = (await api<{ clients: Client[] }>(`/clients${archived.value ? '?archived=true' : ''}`)).clients
  } catch (e) {
    fail(e)
  } finally {
    loading.value = false
  }
}
onMounted(load)
watch(archived, load)

const matches = (c: Client) => {
  const q = search.value.trim().toLowerCase()
  return !q || [c.name, c.contact_name, c.city, c.email].some((v) => v?.toLowerCase().includes(q))
}

// Fiche client (lecture + projets liés).
const detail = ref<{ client: Client; projects: Project[] } | null>(null)
async function openDetail(c: Client) {
  try {
    detail.value = await api(`/clients/${c.id}`)
  } catch (e) {
    fail(e)
  }
}

// Création / modification.
const open = ref(false)
const editingId = ref<string | null>(null)
const saving = ref(false)
const formError = ref('')
const blank = () => ({ name: '', kind: 'entreprise', contact_name: '', email: '', phone: '', city: 'Abidjan', address: '', notes: '', tax_id: '', is_archived: false })
const form = ref(blank())

function openForm(c: Client | null) {
  editingId.value = c?.id ?? null
  form.value = c
    ? { name: c.name, kind: c.kind, contact_name: c.contact_name ?? '', email: c.email ?? '', phone: c.phone ?? '', city: c.city ?? '', address: c.address ?? '', notes: c.notes ?? '', tax_id: c.tax_id ?? '', is_archived: c.is_archived }
    : blank()
  formError.value = ''
  detail.value = null
  open.value = true
}
async function save() {
  saving.value = true
  formError.value = ''
  try {
    if (editingId.value) await api(`/clients/${editingId.value}`, { method: 'PUT', body: nullify(form.value) })
    else await api('/clients', { body: nullify(form.value) })
    notice.value = editingId.value ? `Fiche de ${form.value.name} mise à jour.` : `${form.value.name} ajouté aux clients.`
    open.value = false
    await load()
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Clients</h1>
        <p>Les entreprises, administrations et particuliers pour qui CIACEMS travaille, avec leurs projets.</p>
      </div>
      <button class="btn" type="button" @click="openForm(null)"><Icon name="plus" :size="18" /> Nouveau client</button>
    </header>

    <div class="toolbar rise d2">
      <div class="pills" role="group" aria-label="Clients affichés">
        <button type="button" :aria-pressed="!archived" @click="archived = false">Actifs</button>
        <button type="button" :aria-pressed="archived" @click="archived = true">Archivés</button>
      </div>
      <label class="field search"><span class="sr">Rechercher</span><input v-model="search" type="search" placeholder="Rechercher un client, un contact, une ville…" /></label>
    </div>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <div class="card table-wrap rise d3">
      <p v-if="loading" class="empty">Chargement…</p>
      <p v-else-if="!clients.length" class="empty">{{ archived ? 'Aucun client archivé.' : 'Aucun client pour le moment. Ajoutez le premier avec « Nouveau client ».' }}</p>
      <table v-else class="data">
        <thead><tr><th>Client</th><th>Type</th><th>Contact</th><th>Ville</th><th class="num">Projets en cours</th><th><span class="sr">Actions</span></th></tr></thead>
        <tbody>
          <tr v-for="c in clients.filter(matches)" :key="c.id" class="clickable" @click="openDetail(c)">
            <td><div class="person"><span class="av">{{ initials(c.name) }}</span><div><strong>{{ c.name }}</strong><small>{{ c.email ?? '' }}</small></div></div></td>
            <td>{{ clientKinds[c.kind] }}</td>
            <td><strong>{{ c.contact_name ?? '—' }}</strong><small>{{ c.phone ?? '' }}</small></td>
            <td>{{ c.city ?? '—' }}</td>
            <td class="num">{{ c.active_projects }} <small>/ {{ c.project_count }}</small></td>
            <td><div class="row-actions"><button class="icon-btn" type="button" title="Modifier" @click.stop="openForm(c)"><Icon name="pen" :size="16" /></button></div></td>
          </tr>
        </tbody>
      </table>
    </div>

    <Modal :open="!!detail" :title="detail?.client.name ?? ''" wide @close="detail = null">
      <template v-if="detail">
        <dl class="facts">
          <div><dt>Type</dt><dd>{{ clientKinds[detail.client.kind] }}</dd></div>
          <div><dt>Contact</dt><dd>{{ detail.client.contact_name ?? '—' }}</dd></div>
          <div><dt>Téléphone</dt><dd>{{ detail.client.phone ?? '—' }}</dd></div>
          <div><dt>Email</dt><dd>{{ detail.client.email ?? '—' }}</dd></div>
          <div class="full"><dt>Adresse</dt><dd>{{ [detail.client.address, detail.client.city].filter(Boolean).join(', ') || '—' }}</dd></div>
          <div v-if="detail.client.notes" class="full"><dt>Notes</dt><dd class="pre">{{ detail.client.notes }}</dd></div>
        </dl>
        <div>
          <h3 class="sub-title">Projets ({{ detail.projects.length }})</h3>
          <p v-if="!detail.projects.length" class="empty">Aucun projet lié à ce client.</p>
          <div class="modules">
            <RouterLink v-for="p in detail.projects" :key="p.id" :to="`/projets/${p.id}`" class="module" style="text-decoration: none; color: inherit">
              <span class="m-icon"><Icon name="folder" /></span>
              <div><b>{{ p.name }}</b><small>{{ p.done_count }}/{{ p.task_count }} tâches · échéance {{ fmtDate(p.due_date, true) }}</small></div>
              <span class="status" :class="projectStatus[p.status]?.[1]">{{ projectStatus[p.status]?.[0] }}</span>
            </RouterLink>
          </div>
        </div>
        <div class="form-actions"><button class="btn ghost" type="button" @click="openForm(detail.client)"><Icon name="pen" :size="16" /> Modifier la fiche</button></div>
      </template>
    </Modal>

    <Modal :open="open" :title="editingId ? 'Modifier le client' : 'Nouveau client'" wide @close="open = false">
      <form class="form-grid" novalidate @submit.prevent="save">
        <label class="field"><span>Nom</span><input v-model.trim="form.name" required maxlength="160" /></label>
        <label class="field"><span>Type</span><select v-model="form.kind"><option v-for="(v, k) in clientKinds" :key="k" :value="k">{{ v }}</option></select></label>
        <label class="field"><span>Personne à contacter</span><input v-model.trim="form.contact_name" maxlength="120" /></label>
        <label class="field"><span>Téléphone</span><input v-model.trim="form.phone" type="tel" maxlength="40" placeholder="+225 …" /></label>
        <label class="field"><span>Email</span><input v-model.trim="form.email" type="email" maxlength="200" /></label>
        <label class="field"><span>Ville</span><input v-model.trim="form.city" maxlength="80" /></label>
        <label class="field"><span>Compte contribuable</span><input v-model.trim="form.tax_id" maxlength="40" placeholder="Ex. 1234567 A" /><small>Imprimé sur les factures.</small></label>
        <label class="field full"><span>Adresse</span><input v-model.trim="form.address" maxlength="300" /></label>
        <label class="field full"><span>Notes</span><textarea v-model="form.notes" maxlength="4000" /></label>
        <label v-if="editingId" class="check full"><input v-model="form.is_archived" type="checkbox" /> Client archivé (masqué de la liste et des nouveaux projets)</label>
        <p v-if="formError" class="notice error full" role="alert">{{ formError }}</p>
        <div class="form-actions full">
          <button class="btn ghost" type="button" @click="open = false">Annuler</button>
          <button class="btn" type="submit" :disabled="saving || !form.name">{{ saving ? 'Enregistrement…' : 'Enregistrer' }}</button>
        </div>
      </form>
    </Modal>
  </section>
</template>

<style scoped>
.search { width: 360px; max-width: 100%; }
.search input { background: var(--surface); }
.facts { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; margin: 0; background: var(--tile); border-radius: 20px; padding: 18px; }
.facts .full { grid-column: 1 / -1; }
.facts dt { font-size: 13px; color: var(--muted); }
.facts dd { margin: 3px 0 0; font-weight: 600; overflow-wrap: anywhere; }
.pre { white-space: pre-line; font-weight: 400 !important; line-height: 1.55; }
.sub-title { font-size: 17px; font-weight: 650; margin-bottom: 8px; }
.check { display: flex; gap: 10px; align-items: center; font-size: 14px; }
</style>
