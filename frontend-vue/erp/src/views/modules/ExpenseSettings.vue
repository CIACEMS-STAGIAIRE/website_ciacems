<script setup lang="ts">
// Paramètres des dépenses (administrateur) : structures, catégories, numéro de départ de l’année.
import { onMounted, ref } from 'vue'
import { api, ApiError } from '../../api'
import type { Choice, ExpenseSettings } from '../../depenses'
import '../app/workspace.css'
import './modules.css'

const settings = ref<ExpenseSettings | null>(null)
const error = ref('')
const notice = ref('')
const next = ref<number | null>(null)
const added = ref<Record<'structures' | 'categories', string>>({ structures: '', categories: '' })

const why = (e: unknown) => (e instanceof ApiError ? e.message : 'Une erreur est survenue.')

async function load() {
  settings.value = await api<ExpenseSettings>('/depenses/parametres')
  next.value = settings.value.next_number.n
}
onMounted(() => load().catch((e) => (error.value = why(e))))

async function run(action: () => Promise<unknown>, done: string) {
  error.value = ''
  notice.value = ''
  try {
    await action()
    notice.value = done
    await load()
  } catch (e) {
    error.value = why(e)
  }
}

const add = (list: 'structures' | 'categories') =>
  run(async () => {
    await api(`/depenses/${list}`, { body: { name: added.value[list] } })
    added.value[list] = ''
  }, 'Ajouté.')
const rename = (list: 'structures' | 'categories', c: Choice) => {
  const name = prompt('Nouveau nom', c.name)?.trim()
  if (name && name !== c.name) void run(() => api(`/depenses/${list}/${c.id}`, { method: 'PUT', body: { name, active: c.active } }), 'Renommé.')
}
const toggle = (list: 'structures' | 'categories', c: Choice) =>
  run(() => api(`/depenses/${list}/${c.id}`, { method: 'PUT', body: { name: c.name, active: !c.active } }), c.active ? 'Désactivé : il n’est plus proposé.' : 'Réactivé.')
const saveNext = () => run(() => api('/depenses/numero', { method: 'PUT', body: { next: next.value } }), 'Prochain numéro enregistré.')

const lists: { key: 'structures' | 'categories'; title: string; help: string }[] = [
  { key: 'structures', title: 'Structures', help: 'Chaque ligne de dépense indique la structure concernée.' },
  { key: 'categories', title: 'Catégories', help: 'Pour les totaux par nature de dépense.' },
]
</script>

<template>
  <section>
    <header class="page-head rise d1">
      <div>
        <h1>Paramètres des dépenses</h1>
        <p>Structures, catégories et numérotation des ordres de dépense.</p>
      </div>
    </header>
    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="notice" class="notice ok" role="status">{{ notice }}</p>

    <div v-if="settings" class="cols">
      <section class="card rise d2">
        <div class="card-head"><div><h2>Numérotation {{ settings.next_number.year }}</h2><p>Pour prendre la suite des ordres rédigés sous Word. Modifiable tant qu’aucun ordre de l’année n’est numéroté dans l’ERP.</p></div></div>
        <form class="inline" @submit.prevent="saveNext">
          <label class="field"><span>Prochain numéro</span><input v-model.number="next" type="number" min="1" required /></label>
          <button class="btn" type="submit">Enregistrer</button>
        </form>
        <p class="muted">Prochain ordre : <strong>{{ settings.next_number.year }}/MM/{{ String(settings.next_number.n).padStart(3, '0') }}/CIACEMS/II</strong> (II : initiales de la personne, à renseigner dans Personnel).</p>
      </section>

      <section v-for="l in lists" :key="l.key" class="card rise d3">
        <div class="card-head"><div><h2>{{ l.title }}</h2><p>{{ l.help }}</p></div></div>
        <ul class="choices">
          <li v-for="c in settings[l.key]" :key="c.id" :class="{ off: !c.active }">
            <span>{{ c.name }}</span>
            <small v-if="!c.active">désactivé</small>
            <button type="button" class="btn ghost small" @click="rename(l.key, c)">Renommer</button>
            <button type="button" class="btn ghost small" @click="toggle(l.key, c)">{{ c.active ? 'Désactiver' : 'Réactiver' }}</button>
          </li>
        </ul>
        <form class="inline" @submit.prevent="add(l.key)">
          <label class="field"><span class="sr">Nouveau nom</span><input v-model.trim="added[l.key]" maxlength="80" placeholder="Ajouter…" /></label>
          <button class="btn ghost" type="submit" :disabled="!added[l.key]">Ajouter</button>
        </form>
      </section>
    </div>
  </section>
</template>

<style scoped>
.cols { display: grid; gap: 18px; grid-template-columns: repeat(auto-fit, minmax(340px, 1fr)); align-items: start; }
.inline { display: flex; gap: 10px; align-items: end; margin-top: 12px; }
.inline .field { flex: 1; }
.muted { color: var(--muted); font-size: 14px; margin-top: 12px; }
.choices { list-style: none; padding: 0; display: grid; gap: 6px; }
.choices li { display: flex; gap: 8px; align-items: center; padding: 6px 0; border-top: 1px solid var(--line); }
.choices li span { flex: 1; }
.choices li.off span { color: var(--muted); text-decoration: line-through; }
.choices small { color: var(--muted); }
</style>
