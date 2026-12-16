<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { api, ApiError } from '../api'
import { visibilityLabels, type Visibility } from '../visibility'

interface Recipient { id: string; full_name: string; job_title: string | null }

const visibility = defineModel<Visibility>('visibility', { required: true })
const shared = defineModel<string[]>('shared', { required: true })
/** Hides « Privé » and « Personnes choisies » when someone edits a document that is not theirs. */
const props = defineProps<{ authorOnly?: boolean }>()

const choices = computed(() =>
  (Object.keys(visibilityLabels) as Visibility[]).filter((v) => !props.authorOnly || v === 'equipe' || v === 'direction'),
)
const hints: Record<Visibility, string> = {
  prive: 'Vous seul.',
  personnes: 'Vous et les personnes cochées.',
  direction: 'L’administrateur, le DG et l’assistante.',
  equipe: 'Tous les comptes.',
}

// The list of people is loaded once, the first time « Personnes choisies » is picked.
const people = ref<Recipient[] | null>(null)
const loadError = ref('')
const search = ref('')
watch(
  visibility,
  async (v) => {
    if (v !== 'personnes' || people.value) return
    try {
      people.value = (await api<{ people: Recipient[] }>('/documents/destinataires')).people
    } catch (e) {
      loadError.value = e instanceof ApiError ? e.message : 'Impossible de charger la liste des personnes.'
    }
  },
  { immediate: true },
)
const fold = (s: string) => s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase()
const shown = computed(() => {
  const q = fold(search.value.trim())
  return (people.value ?? []).filter((p) => !q || fold(`${p.full_name} ${p.job_title ?? ''}`).includes(q))
})
function toggle(id: string, on: boolean) {
  shared.value = on ? [...shared.value, id] : shared.value.filter((x) => x !== id)
}
</script>

<template>
  <fieldset class="vis full">
    <legend>Visible par</legend>
    <div class="vis-choices">
      <label v-for="v in choices" :key="v" class="vis-choice" :class="{ on: visibility === v }">
        <input v-model="visibility" type="radio" name="visibility" :value="v" />
        <span><b>{{ visibilityLabels[v] }}</b><small>{{ hints[v] }}</small></span>
      </label>
    </div>
    <div v-if="visibility === 'personnes'" class="vis-people">
      <div class="vis-people-head">
        <label class="field"><span class="sr">Rechercher une personne</span><input v-model="search" type="search" placeholder="Rechercher une personne…" /></label>
        <small>{{ shared.length }} sélectionnée{{ shared.length > 1 ? 's' : '' }}</small>
      </div>
      <p v-if="loadError" class="notice error" role="alert">{{ loadError }}</p>
      <p v-else-if="!people" class="muted">Chargement…</p>
      <ul v-else class="vis-list">
        <li v-for="p in shown" :key="p.id">
          <label>
            <input type="checkbox" :checked="shared.includes(p.id)" @change="toggle(p.id, ($event.target as HTMLInputElement).checked)" />
            <span>{{ p.full_name }}<small v-if="p.job_title"> · {{ p.job_title }}</small></span>
          </label>
        </li>
        <li v-if="!shown.length" class="muted">Personne ne correspond.</li>
      </ul>
    </div>
  </fieldset>
</template>

<style scoped>
.vis { border: 0; padding: 0; margin: 0; display: grid; gap: 10px; min-width: 0; }
.vis legend { font-size: 14px; font-weight: 500; margin-bottom: 8px; padding: 0; }
.vis-choices { display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: 8px; }
.vis-choice { display: flex; gap: 10px; align-items: flex-start; padding: 12px 14px; border-radius: 16px; background: var(--tile); cursor: pointer; border: 2px solid transparent; transition: border-color .2s, background .2s; }
.vis-choice.on { border-color: var(--blue); background: #e7f0f8; }
.vis-choice input { margin-top: 3px; }
.vis-choice span { display: grid; gap: 2px; }
.vis-choice b { font-size: 14px; font-weight: 600; }
.vis-choice small { color: var(--muted); font-size: 12.5px; }
.vis-people { display: grid; gap: 8px; }
.vis-people-head { display: flex; gap: 10px; align-items: center; }
.vis-people-head .field { flex: 1; }
.vis-people-head small { color: var(--muted); white-space: nowrap; }
.vis-list { list-style: none; margin: 0; padding: 6px; max-height: 220px; overflow: auto; border-radius: 14px; background: var(--tile); }
.vis-list li { padding: 2px 0; }
.vis-list label { display: flex; gap: 10px; align-items: center; padding: 7px 10px; border-radius: 10px; cursor: pointer; }
.vis-list label:hover { background: var(--surface); }
.vis-list small { color: var(--muted); }
.vis-list .muted { padding: 8px 10px; }
</style>
