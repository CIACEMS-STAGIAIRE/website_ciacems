<script setup lang="ts">
// Agenda du DG : tenu par le DG et l’assistante ; l’administrateur ne voit que les créneaux occupés.
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError } from '../../api'
import { dayLayout, eventKinds, mondayOf, splitIso, toIso, weekDays, type AgendaEvent } from '../../agenda'
import Icon from '../../components/Icon.vue'
import Modal from '../../components/Modal.vue'
import { addDays, fmtTime, longDay, todayIso } from '../../labels'
import { currentUser } from '../../session'
import '../app/workspace.css'
import './modules.css'

const route = useRoute()
const router = useRouter()
const role = computed(() => currentUser.value!.role)
const canWrite = computed(() => role.value === 'direction' || role.value === 'assistante')
const isDg = computed(() => role.value === 'direction')

const monday = computed(() => mondayOf(typeof route.query.semaine === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(route.query.semaine) ? route.query.semaine : todayIso()))
const days = computed(() => weekDays(monday.value))
const isCurrent = computed(() => monday.value === mondayOf(todayIso()))
const title = computed(() => {
  const a = new Date(`${days.value[0]}T12:00:00Z`)
  const b = new Date(`${days.value[6]}T12:00:00Z`)
  const o = { timeZone: 'UTC', day: 'numeric', month: 'long' } as const
  return `Du ${a.toLocaleDateString('fr-FR', a.getUTCMonth() === b.getUTCMonth() ? { timeZone: 'UTC', day: 'numeric' } : o)} au ${b.toLocaleDateString('fr-FR', { ...o, year: 'numeric' })}`
})
const shift = (weeks: number) => router.replace({ query: { ...route.query, semaine: addDays(monday.value, weeks * 7) } })

const events = ref<AgendaEvent[]>([])
const loading = ref(true)
const error = ref('')
const notice = ref('')
const warn = ref('')

async function load() {
  error.value = ''
  try {
    events.value = (await api<{ events: AgendaEvent[] }>(`/agenda?from=${days.value[0]}&to=${days.value[6]}`)).events
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    loading.value = false
  }
}
onMounted(load)
watch(monday, load)

const layouts = computed(() => days.value.map((d) => ({ day: d, ...dayLayout(events.value, d) })))
// Heures affichées : 7 h – 20 h, élargies si un rendez-vous déborde.
const hours = computed(() => {
  let first = 7
  let last = 20
  for (const l of layouts.value)
    for (const t of l.timed) {
      first = Math.min(first, Math.floor(t.top / 60))
      last = Math.max(last, Math.ceil((t.top + t.height) / 60))
    }
  return { first, last, list: Array.from({ length: last - first }, (_, i) => first + i) }
})
const HOUR = 52 // px
const pos = (t: { top: number; height: number; col: number; cols: number }) => ({
  top: `${((t.top - hours.value.first * 60) / 60) * HOUR}px`,
  height: `${Math.max((t.height / 60) * HOUR, 22)}px`,
  left: `calc(${(t.col / t.cols) * 100}% + 2px)`,
  width: `calc(${100 / t.cols}% - 4px)`,
})
const nowLine = computed(() => {
  const n = new Date()
  const minutes = n.getUTCHours() * 60 + n.getUTCMinutes()
  return minutes >= hours.value.first * 60 && minutes <= hours.value.last * 60 ? `${((minutes - hours.value.first * 60) / 60) * HOUR}px` : null
})
const span = (e: AgendaEvent) => (e.all_day ? 'Journée entière' : `${fmtTime(e.starts_at)} – ${fmtTime(e.ends_at)}`)

// ---------------------------------------------------------------- formulaire
const open = ref(false)
const viewing = ref<AgendaEvent | null>(null)
const editingId = ref<string | null>(null)
const saving = ref(false)
const formError = ref('')
const blank = () => ({ title: '', kind: 'rendez_vous', date: todayIso(), start: '09:00', end: '10:00', end_date: todayIso(), all_day: false, location: '', attendees: '', notes: '', private: false })
const form = ref(blank())

function openNew(day?: string, hour?: number) {
  editingId.value = null
  const h = hour ?? 9
  form.value = { ...blank(), date: day ?? (isCurrent.value ? todayIso() : days.value[0]!), end_date: day ?? todayIso(), start: `${String(h).padStart(2, '0')}:00`, end: `${String(Math.min(h + 1, 23)).padStart(2, '0')}:00` }
  form.value.end_date = form.value.date
  formError.value = ''
  open.value = true
}
function openEvent(e: AgendaEvent) {
  if (!canWrite.value || e.busy_only) {
    viewing.value = e
    return
  }
  editingId.value = e.id
  const s = splitIso(e.starts_at)
  const f = splitIso(e.ends_at)
  form.value = { title: e.title, kind: e.kind ?? 'rendez_vous', date: s.date, start: s.time, end: f.time, end_date: f.date, all_day: e.all_day, location: e.location ?? '', attendees: e.attendees ?? '', notes: e.notes ?? '', private: e.private }
  formError.value = ''
  viewing.value = null
  open.value = true
}

async function save() {
  formError.value = ''
  const f = form.value
  const body = {
    title: f.title,
    kind: f.kind,
    all_day: f.all_day,
    // Sur plusieurs jours : de la date de début à la date de fin ; sinon le même jour.
    starts_at: f.all_day ? toIso(f.date, '00:00') : toIso(f.date, f.start),
    ends_at: f.all_day ? toIso(f.end_date < f.date ? f.date : f.end_date, '00:00') : toIso(f.end_date < f.date ? f.date : f.end_date, f.end),
    location: f.location || null,
    attendees: f.attendees || null,
    notes: f.notes || null,
    private: f.private,
  }
  saving.value = true
  try {
    const r = await api<{ event: AgendaEvent; overlaps: AgendaEvent[] }>(editingId.value ? `/agenda/${editingId.value}` : '/agenda', { method: editingId.value ? 'PUT' : 'POST', body })
    open.value = false
    notice.value = editingId.value ? 'Rendez-vous modifié.' : 'Rendez-vous ajouté à l’agenda.'
    warn.value = r.overlaps.length ? `Attention : même créneau que ${r.overlaps.map((o) => `« ${o.title} » (${span(o)})`).join(', ')}.` : ''
    await load()
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    saving.value = false
  }
}

async function remove() {
  if (!editingId.value || !confirm('Supprimer ce rendez-vous de l’agenda ?')) return
  try {
    await api(`/agenda/${editingId.value}`, { method: 'DELETE' })
    open.value = false
    notice.value = 'Rendez-vous supprimé.'
    warn.value = ''
    await load()
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  }
}

// ---------------------------------------------------------------- abonnement (téléphone du DG)
const feedOpen = ref(false)
const feed = ref<{ active: boolean; created_at: string | null } | null>(null)
const feedUrl = ref('')
const copied = ref(false)
async function openFeed() {
  feedUrl.value = ''
  copied.value = false
  feedOpen.value = true
  feed.value = await api<{ active: boolean; created_at: string | null }>('/agenda/feed').catch(() => null)
}
async function newFeed() {
  if (feed.value?.active && !confirm('Le lien actuel cessera de fonctionner : il faudra réabonner le téléphone. Continuer ?')) return
  try {
    feedUrl.value = (await api<{ url: string }>('/agenda/feed', { method: 'POST' })).url
    feed.value = { active: true, created_at: new Date().toISOString() }
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  }
}
async function copy() {
  await navigator.clipboard.writeText(feedUrl.value)
  copied.value = true
}
const webcal = computed(() => feedUrl.value.replace(/^https?:/, 'webcal:'))
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Agenda du DG</h1>
        <p v-if="canWrite">Rendez-vous, réunions et déplacements de la direction. Cliquez sur un créneau libre pour ajouter un rendez-vous.</p>
        <p v-else>Créneaux occupés de la direction (sans le détail des rendez-vous).</p>
      </div>
      <div class="head-actions">
        <button v-if="isDg" class="btn ghost small" type="button" @click="openFeed"><Icon name="calendar" :size="16" /> Sur mon téléphone</button>
        <button v-if="canWrite" class="btn" type="button" @click="openNew()"><Icon name="plus" :size="18" /> Nouveau rendez-vous</button>
      </div>
    </header>

    <div class="weekbar rise d2">
      <button class="icon-btn" type="button" aria-label="Semaine précédente" @click="shift(-1)"><Icon name="left" /></button>
      <b>{{ title }}</b>
      <button class="icon-btn" type="button" aria-label="Semaine suivante" @click="shift(1)"><Icon name="right" /></button>
      <button v-if="!isCurrent" class="btn ghost small" type="button" @click="router.replace({ query: { ...route.query, semaine: undefined } })">Cette semaine</button>
      <span class="count">{{ loading ? 'Chargement…' : events.length ? `${events.length} rendez-vous` : 'Semaine libre' }}</span>
    </div>

    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>
    <p v-if="warn" class="notice warn" role="status">{{ warn }}</p>

    <!-- Grand écran : la semaine heure par heure -->
    <section class="card week rise d3" aria-label="Semaine">
      <div class="cols head">
        <span class="gutter" />
        <div v-for="l in layouts" :key="l.day" class="dh" :class="{ today: l.day === todayIso() }">
          <small>{{ new Date(`${l.day}T12:00:00Z`).toLocaleDateString('fr-FR', { timeZone: 'UTC', weekday: 'short' }) }}</small>
          <b>{{ Number(l.day.slice(8)) }}</b>
        </div>
      </div>
      <div v-if="layouts.some((l) => l.allDay.length)" class="cols allday">
        <span class="gutter"><small>Journée</small></span>
        <div v-for="l in layouts" :key="l.day" class="ad">
          <button v-for="e in l.allDay" :key="e.id" type="button" class="ev" :class="[e.kind ?? 'busy', { busy: e.busy_only, priv: e.private }]" @click="openEvent(e)">{{ e.title }}</button>
        </div>
      </div>
      <div class="cols body" :style="{ height: `${hours.list.length * HOUR}px` }">
        <div class="gutter">
          <span v-for="h in hours.list" :key="h" :style="{ height: `${HOUR}px` }">{{ h }} h</span>
        </div>
        <div v-for="l in layouts" :key="l.day" class="day" :class="{ today: l.day === todayIso() }">
          <button
            v-for="h in hours.list" :key="h" type="button" class="slot" :style="{ height: `${HOUR}px` }" :disabled="!canWrite"
            :aria-label="canWrite ? `Ajouter un rendez-vous le ${longDay(l.day)} à ${h} h` : undefined" @click="openNew(l.day, h)"
          />
          <i v-if="l.day === todayIso() && nowLine" class="now" :style="{ top: nowLine }" />
          <button
            v-for="t in l.timed" :key="t.event.id" type="button" class="ev" :class="[t.event.kind ?? 'busy', { busy: t.event.busy_only, priv: t.event.private, short: t.height < 45, tall: t.height >= 90, narrow: t.cols > 2 }]"
            :style="pos(t)" :title="`${span(t.event)} · ${t.event.title}${t.event.location ? ' · ' + t.event.location : ''}`" @click="openEvent(t.event)"
          >
            <b>{{ t.event.title }}</b>
            <small>{{ fmtTime(t.event.starts_at) }}<template v-if="t.event.location"> · {{ t.event.location }}</template></small>
          </button>
        </div>
      </div>
    </section>

    <!-- Téléphone : la semaine jour par jour -->
    <section class="card list rise d3" aria-label="Rendez-vous de la semaine">
      <div v-for="l in layouts" :key="l.day" class="lday" :class="{ today: l.day === todayIso() }">
        <h3>{{ longDay(l.day) }}<span v-if="l.day === todayIso()" class="status ok">Aujourd’hui</span></h3>
        <p v-if="!l.allDay.length && !l.timed.length" class="free">Libre</p>
        <button v-for="e in [...l.allDay, ...l.timed.map((t) => t.event)]" :key="e.id" type="button" class="row" :class="[e.kind ?? 'busy', { busy: e.busy_only }]" @click="openEvent(e)">
          <span class="when">{{ span(e) }}</span>
          <span class="what"><b>{{ e.title }}</b><small v-if="e.location">{{ e.location }}</small></span>
        </button>
        <button v-if="canWrite" type="button" class="add-row" @click="openNew(l.day)"><Icon name="plus" :size="14" /> Ajouter</button>
      </div>
    </section>

    <Modal :open="open" :title="editingId ? 'Modifier le rendez-vous' : 'Nouveau rendez-vous'" wide @close="open = false">
      <form class="form-grid" novalidate @submit.prevent="save">
        <label class="field full"><span>Objet</span><input v-model.trim="form.title" required maxlength="200" placeholder="Ex. Rendez-vous avec le directeur de la SODECI" /></label>
        <label class="field"><span>Type</span><select v-model="form.kind"><option v-for="(v, k) in eventKinds" :key="k" :value="k">{{ v }}</option></select></label>
        <label class="check"><input v-model="form.all_day" type="checkbox" /> Journée entière</label>
        <label class="field"><span>{{ form.all_day ? 'Du' : 'Date' }}</span><input v-model="form.date" type="date" required @change="form.end_date < form.date && (form.end_date = form.date)" /></label>
        <label v-if="form.all_day" class="field"><span>Au (inclus)</span><input v-model="form.end_date" type="date" :min="form.date" required /></label>
        <div v-else class="times">
          <label class="field"><span>De</span><input v-model="form.start" type="time" step="300" required /></label>
          <label class="field"><span>À</span><input v-model="form.end" type="time" step="300" required /></label>
        </div>
        <label v-if="!form.all_day && form.end_date !== form.date" class="field"><span>Fin le</span><input v-model="form.end_date" type="date" :min="form.date" /></label>
        <label class="field"><span>Lieu</span><input v-model.trim="form.location" maxlength="200" placeholder="Bureau du DG, salle de réunion, adresse…" /></label>
        <label class="field"><span>Participants</span><input v-model.trim="form.attendees" maxlength="500" placeholder="Noms, structures" /></label>
        <label class="field full"><span>Notes</span><textarea v-model="form.notes" maxlength="4000" placeholder="Ordre du jour, documents à préparer, numéro à appeler…" /></label>
        <div v-if="!form.all_day && form.end_date === form.date" class="full"><button type="button" class="btn ghost small" @click="form.end_date = addDays(form.date, 1)">Se termine un autre jour</button></div>
        <label v-if="isDg" class="check full"><input v-model="form.private" type="checkbox" /> Privé : l’assistante ne voit qu’un créneau « Occupé (privé) »</label>
        <p v-if="formError" class="notice error full" role="alert">{{ formError }}</p>
        <div class="form-actions full">
          <button v-if="editingId" class="btn ghost danger-text" type="button" @click="remove">Supprimer</button>
          <span class="spacer" />
          <button class="btn ghost" type="button" @click="open = false">Annuler</button>
          <button class="btn" type="submit" :disabled="saving || !form.title">{{ saving ? 'Enregistrement…' : 'Enregistrer' }}</button>
        </div>
      </form>
    </Modal>

    <Modal :open="!!viewing" :title="viewing?.title ?? ''" @close="viewing = null">
      <template v-if="viewing">
        <dl class="facts">
          <div><dt>Quand</dt><dd>{{ longDay(viewing.starts_at.slice(0, 10)) }} · {{ span(viewing) }}</dd></div>
          <div v-if="viewing.kind"><dt>Type</dt><dd>{{ eventKinds[viewing.kind] }}</dd></div>
          <div v-if="viewing.location"><dt>Lieu</dt><dd>{{ viewing.location }}</dd></div>
          <div v-if="viewing.attendees"><dt>Participants</dt><dd>{{ viewing.attendees }}</dd></div>
          <div v-if="viewing.notes"><dt>Notes</dt><dd class="pre">{{ viewing.notes }}</dd></div>
        </dl>
        <p v-if="viewing.busy_only" class="hint">Le détail de ce rendez-vous n’est visible que par la direction{{ viewing.private ? '' : ' et l’assistante' }}.</p>
      </template>
    </Modal>

    <Modal :open="feedOpen" title="L’agenda sur votre téléphone" @close="feedOpen = false">
      <div class="feed">
        <p>Abonnez l’application Calendrier de votre téléphone à cet agenda : les rendez-vous saisis ici, par vous ou par l’assistante, y apparaissent seuls (mise à jour toutes les 15 minutes à quelques heures selon le téléphone). Le téléphone ne peut que lire : on modifie l’agenda ici.</p>
        <p class="hint">Ce lien est personnel et secret : quiconque le possède voit vos rendez-vous. Ne le transmettez pas ; en cas de doute, créez-en un nouveau, l’ancien cessera aussitôt de fonctionner.</p>
        <template v-if="feedUrl">
          <div class="url"><code>{{ feedUrl }}</code></div>
          <div class="form-actions">
            <a class="btn ghost" :href="webcal">Ouvrir sur ce téléphone</a>
            <button class="btn" type="button" @click="copy"><Icon :name="copied ? 'tick' : 'copy'" :size="16" /> {{ copied ? 'Copié' : 'Copier le lien' }}</button>
          </div>
          <ul class="how">
            <li><b>iPhone</b> : Réglages → Calendrier → Comptes → Ajouter un compte → Autre → Ajouter un calendrier avec abonnement, puis coller le lien.</li>
            <li><b>Android</b> : sur ordinateur, Google Agenda → Autres agendas → « + » → À partir de l’URL, puis coller le lien ; il apparaît sur le téléphone.</li>
          </ul>
        </template>
        <template v-else>
          <p v-if="feed?.active" class="status-line">Un lien est actif depuis le {{ new Date(feed.created_at!).toLocaleDateString('fr-FR', { timeZone: 'Africa/Abidjan', day: 'numeric', month: 'long', year: 'numeric' }) }}. Pour des raisons de sécurité, il ne peut pas être réaffiché.</p>
          <div class="form-actions">
            <button class="btn" type="button" @click="newFeed">{{ feed?.active ? 'Créer un nouveau lien (remplace l’ancien)' : 'Créer mon lien d’abonnement' }}</button>
          </div>
        </template>
      </div>
    </Modal>
  </section>
</template>

<style scoped>
.weekbar { display: flex; align-items: center; gap: 12px; margin-bottom: 20px; background: var(--tile); border-radius: 22px; padding: 10px 14px; flex-wrap: wrap; }
.weekbar b { font-size: 17px; font-weight: 650; min-width: 230px; text-align: center; }
.weekbar .icon-btn { background: var(--surface); }
.weekbar .count { color: var(--muted); font-size: 14px; margin-left: auto; }
.notice.warn { background: #fdf1d4; color: #8a5a00; }

.week { padding: 14px 16px 18px; overflow-x: auto; }
.cols { display: grid; grid-template-columns: 52px repeat(7, minmax(110px, 1fr)); min-width: 830px; }
.gutter { color: var(--soft); font-size: 12px; text-align: right; padding-right: 8px; }
.gutter span { display: block; transform: translateY(-7px); }
.dh { text-align: center; padding: 4px 0 10px; color: var(--muted); }
.dh small { display: block; font-size: 12px; text-transform: capitalize; }
.dh b { font-size: 20px; font-weight: 650; color: var(--ink); display: inline-grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; }
.dh.today b { background: var(--night); color: #fff; }
.allday { border-top: 1px solid var(--line); padding: 6px 0; }
.allday .gutter { align-self: center; }
.ad { display: grid; gap: 4px; padding: 0 2px; }
.ad .ev { position: static; padding: 4px 8px; font-size: 13px; font-weight: 600; text-align: left; }
.body { position: relative; border-top: 1px solid var(--line); }
.day { position: relative; border-left: 1px solid var(--line); }
.day.today { background: color-mix(in srgb, var(--blue) 4%, transparent); }
.slot { display: block; width: 100%; border: 0; border-bottom: 1px solid var(--line); background: transparent; cursor: pointer; padding: 0; }
.slot:disabled { cursor: default; }
.slot:not(:disabled):hover { background: color-mix(in srgb, var(--blue) 8%, transparent); }
.now { position: absolute; left: 0; right: 0; height: 2px; background: var(--red); pointer-events: none; z-index: 2; }
.now::before { content: ''; position: absolute; left: -4px; top: -3px; width: 8px; height: 8px; border-radius: 50%; background: var(--red); }

.ev { position: absolute; z-index: 1; border: 0; border-radius: 10px; padding: 5px 8px; text-align: left; cursor: pointer; overflow: hidden; display: flex; flex-direction: column; gap: 1px; font: inherit; color: var(--ink); background: #dcebf8; border-left: 4px solid var(--blue); }
.ev b { font-size: 13px; font-weight: 650; line-height: 1.25; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.ev.tall b { white-space: normal; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; }
.ev.narrow { padding: 4px 5px; }
.ev.narrow small { display: none; }
.ev small { font-size: 12px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.ev.short { flex-direction: row; align-items: center; gap: 6px; padding-top: 2px; padding-bottom: 2px; }
.ev.short b { white-space: nowrap; }
.ev.reunion { background: #e7e2f8; border-left-color: #6b4fc9; }
.ev.deplacement { background: #fdf1d4; border-left-color: var(--gold); }
.ev.autre { background: var(--tile); border-left-color: var(--soft); }
.ev.busy { background: repeating-linear-gradient(135deg, var(--tile) 0 6px, var(--tile-2) 6px 12px); border-left-color: var(--night-3); }
.ev.priv:not(.busy) { box-shadow: inset 0 0 0 1px var(--night-3); }
.ev:hover { filter: brightness(.97); }

.list { display: none; padding: 8px 18px 14px; }
.lday { padding: 12px 0; border-bottom: 1px solid var(--line); }
.lday:last-child { border-bottom: 0; }
.lday h3 { margin: 0 0 8px; font-size: 15px; display: flex; gap: 8px; align-items: center; }
.free { margin: 0; color: var(--soft); font-size: 14px; }
.row { display: flex; gap: 12px; width: 100%; border: 0; text-align: left; font: inherit; color: inherit; background: #dcebf8; border-left: 4px solid var(--blue); border-radius: 12px; padding: 10px 12px; margin-bottom: 6px; cursor: pointer; }
.row.reunion { background: #e7e2f8; border-left-color: #6b4fc9; }
.row.deplacement { background: #fdf1d4; border-left-color: var(--gold); }
.row.autre { background: var(--tile); border-left-color: var(--soft); }
.row.busy { background: var(--tile); border-left-color: var(--night-3); }
.when { font-size: 13px; color: var(--muted); min-width: 96px; }
.what { display: flex; flex-direction: column; }
.what small { color: var(--muted); font-size: 13px; }
.add-row { border: 0; background: none; color: var(--blue); font: inherit; font-size: 14px; display: inline-flex; gap: 4px; align-items: center; cursor: pointer; padding: 4px 0; }

.check { display: flex; gap: 10px; align-items: center; font-size: 15px; cursor: pointer; align-self: end; padding-bottom: 12px; }
.check input { width: 18px; height: 18px; accent-color: var(--night); }
.times { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
.spacer { flex: 1; }
.danger-text { color: var(--red); }
.form-actions { display: flex; gap: 10px; align-items: center; flex-wrap: wrap; }

.facts { display: grid; gap: 14px; margin: 0; background: var(--tile); border-radius: 20px; padding: 18px; }
.facts dt { font-size: 13px; color: var(--muted); }
.facts dd { margin: 3px 0 0; font-weight: 600; overflow-wrap: anywhere; }
.pre { white-space: pre-wrap; font-weight: 500 !important; }
.hint { color: var(--muted); font-size: 14px; line-height: 1.55; }
.feed p { line-height: 1.6; margin: 0 0 12px; }
.url { background: var(--tile); border-radius: 14px; padding: 12px 14px; overflow-wrap: anywhere; margin-bottom: 12px; }
.url code { font-family: var(--mono); font-size: 13px; }
.how { margin: 16px 0 0; padding-left: 18px; color: var(--muted); font-size: 14px; line-height: 1.6; }
.status-line { background: var(--tile); border-radius: 14px; padding: 12px 14px; font-size: 14px; }

@media (max-width: 760px) {
  .week { display: none; }
  .list { display: block; }
  .weekbar b { min-width: 0; flex: 1; }
}
</style>
