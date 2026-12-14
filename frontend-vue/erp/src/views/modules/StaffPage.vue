<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { api, ApiError, roleLabels, type Role } from '../../api'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import { contracts, fmtDate, fmtTime, initials, nullify, todayIso } from '../../labels'
import { currentUser } from '../../session'
import '../app/workspace.css'
import './modules.css'

interface Staff {
  id: string
  full_name: string
  email: string
  role: Role
  is_active: boolean
  job_title: string | null
  department: string | null
  phone: string | null
  contract: string | null
  start_date: string | null
  end_date: string | null
  initials: string | null
  open_tasks: number
  checked_in_at: string | null
  checked_out_at: string | null
}

const isAdmin = computed(() => currentUser.value!.role === 'admin')
const staff = ref<Staff[]>([])
const loading = ref(true)
const error = ref('')
const notice = ref('')
const filter = ref<'tous' | 'employes' | 'stagiaires'>('tous')

async function load() {
  try {
    staff.value = (await api<{ staff: Staff[] }>('/staff')).staff
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    loading.value = false
  }
}
onMounted(load)

const active = computed(() => staff.value.filter((s) => s.is_active))
const shown = computed(() =>
  active.value.filter((s) => (filter.value === 'tous' ? true : filter.value === 'stagiaires' ? s.role === 'stagiaire' : s.role !== 'stagiaire')),
)
const present = computed(() => active.value.filter((s) => s.checked_in_at && !s.checked_out_at).length)
const interns = computed(() => active.value.filter((s) => s.role === 'stagiaire').length)
const endingSoon = computed(() => {
  const limit = new Date(Date.now() + 30 * 864e5).toISOString().slice(0, 10)
  return active.value.filter((s) => s.end_date && s.end_date >= todayIso() && s.end_date <= limit).length
})

function today(s: Staff): [string, string] {
  if (s.checked_out_at) return [`Parti à ${fmtTime(s.checked_out_at)}`, 'off']
  if (s.checked_in_at) return [`Arrivé à ${fmtTime(s.checked_in_at)}`, 'ok']
  return ['Pas encore pointé', 'warn']
}

// Modification (administrateur).
const open = ref(false)
const editing = ref<Staff | null>(null)
const saving = ref(false)
const formError = ref('')
const form = ref({ full_name: '', role: 'employe' as Role, job_title: '', department: '', phone: '', contract: '', start_date: '', end_date: '', initials: '' })
function edit(s: Staff) {
  editing.value = s
  form.value = {
    full_name: s.full_name, role: s.role, job_title: s.job_title ?? '', department: s.department ?? '', phone: s.phone ?? '',
    contract: s.contract ?? '', start_date: s.start_date ?? '', end_date: s.end_date ?? '', initials: s.initials ?? '',
  }
  formError.value = ''
  open.value = true
}
async function save() {
  const s = editing.value!
  if (form.value.role !== s.role && !confirm(`Changer le rôle de ${s.full_name} ? Ses sessions seront fermées et la personne devra se reconnecter.`)) return
  saving.value = true
  formError.value = ''
  try {
    await api(`/staff/${s.id}`, { method: 'PUT', body: nullify(form.value) })
    notice.value = `Fiche de ${form.value.full_name} mise à jour.`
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
        <h1>Personnel</h1>
        <p>
          L’équipe CIACEMS : postes, contrats, périodes de stage et présence du jour.
          <template v-if="isAdmin"> Les nouveaux comptes se créent depuis <RouterLink to="/comptes">Comptes</RouterLink>.</template>
        </p>
      </div>
    </header>

    <div class="kpis rise d2">
      <div class="kpi lead"><span class="k-icon"><Icon name="users" :size="26" /></span><strong>{{ active.length }}</strong><span>Personnes actives</span></div>
      <div class="kpi"><span class="k-icon"><Icon name="clock" :size="26" /></span><strong>{{ present }}</strong><span>Au bureau en ce moment</span></div>
      <div class="kpi"><span class="k-icon"><Icon name="user" :size="26" /></span><strong>{{ interns }}</strong><span>Stagiaires</span></div>
      <div class="kpi"><span class="k-icon"><Icon name="calendar" :size="26" /></span><strong>{{ endingSoon }}</strong><span>Contrats ou stages finissant sous 30 jours</span></div>
    </div>

    <div class="toolbar rise d3" style="margin-top: 24px">
      <div class="pills" role="group" aria-label="Filtrer le personnel">
        <button type="button" :aria-pressed="filter === 'tous'" @click="filter = 'tous'">Tout le monde</button>
        <button type="button" :aria-pressed="filter === 'employes'" @click="filter = 'employes'">Employés</button>
        <button type="button" :aria-pressed="filter === 'stagiaires'" @click="filter = 'stagiaires'">Stagiaires</button>
      </div>
    </div>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <div class="card table-wrap rise d4">
      <p v-if="loading" class="empty">Chargement…</p>
      <table v-else class="data">
        <thead><tr><th>Personne</th><th>Poste</th><th>Contrat</th><th>Période</th><th>Aujourd’hui</th><th class="num">Tâches ouvertes</th><th v-if="isAdmin"><span class="sr">Actions</span></th></tr></thead>
        <tbody>
          <tr v-for="s in shown" :key="s.id">
            <td><div class="person"><span class="av">{{ initials(s.full_name) }}</span><div><strong>{{ s.full_name }}</strong><small>{{ s.email }}</small></div></div></td>
            <td><strong>{{ s.job_title ?? roleLabels[s.role] }}</strong><small>{{ s.department ?? roleLabels[s.role] }}</small></td>
            <td>{{ s.contract ? contracts[s.contract] : '—' }}</td>
            <td><small>{{ s.start_date ? `Depuis le ${fmtDate(s.start_date, true)}` : '—' }}</small><br v-if="s.end_date" /><small v-if="s.end_date">Jusqu’au {{ fmtDate(s.end_date, true) }}</small></td>
            <td><span class="status" :class="today(s)[1]">{{ today(s)[0] }}</span></td>
            <td class="num">{{ s.open_tasks }}</td>
            <td v-if="isAdmin"><div class="row-actions"><button class="icon-btn" type="button" :title="`Modifier la fiche de ${s.full_name}`" @click="edit(s)"><Icon name="pen" :size="16" /></button></div></td>
          </tr>
        </tbody>
      </table>
    </div>

    <Modal :open="open" :title="editing ? `Fiche de ${editing.full_name}` : ''" wide @close="open = false">
      <form class="form-grid" novalidate @submit.prevent="save">
        <label class="field"><span>Nom complet</span><input v-model.trim="form.full_name" required maxlength="120" /></label>
        <label class="field">
          <span>Rôle dans l’ERP</span>
          <select v-model="form.role" :disabled="editing?.id === currentUser!.id">
            <option v-for="(v, k) in roleLabels" :key="k" :value="k">{{ v }}</option>
          </select>
        </label>
        <label class="field"><span>Poste</span><input v-model.trim="form.job_title" maxlength="120" placeholder="Développeur web, comptable…" /></label>
        <label class="field"><span>Service</span><input v-model.trim="form.department" maxlength="120" placeholder="Technique, administration…" /></label>
        <label class="field"><span>Téléphone</span><input v-model.trim="form.phone" type="tel" maxlength="40" placeholder="+225 …" /></label>
        <label class="field">
          <span>Contrat</span>
          <select v-model="form.contract"><option value="">Non renseigné</option><option v-for="(v, k) in contracts" :key="k" :value="k">{{ v }}</option></select>
        </label>
        <label class="field"><span>Date d’entrée</span><input v-model="form.start_date" type="date" /></label>
        <label class="field"><span>Date de fin (CDD, stage)</span><input v-model="form.end_date" type="date" /></label>
        <label class="field">
          <span>Initiales <em>(numéros des ordres de dépense)</em></span>
          <input v-model.trim="form.initials" maxlength="4" placeholder="MK" style="text-transform: uppercase" @blur="form.initials = form.initials.toUpperCase()" />
        </label>
        <p v-if="formError" class="notice error full" role="alert">{{ formError }}</p>
        <div class="form-actions full">
          <button class="btn ghost" type="button" @click="open = false">Annuler</button>
          <button class="btn" type="submit" :disabled="saving || !form.full_name">{{ saving ? 'Enregistrement…' : 'Enregistrer' }}</button>
        </div>
      </form>
    </Modal>
  </section>
</template>
