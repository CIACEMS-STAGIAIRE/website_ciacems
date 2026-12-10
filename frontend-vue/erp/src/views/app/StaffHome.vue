<script setup lang="ts">
import { currentUser } from '../../session'
import { greeting } from './greeting'
import './workspace.css'

const modules: [string, string][] = [
  ['Mes tâches', 'Ce qui vous est assigné, par projet et par échéance.'],
  ['Mon pointage', 'Pointer votre arrivée et votre départ.'],
  ['Mon rapport d’activité', 'Rédiger et envoyer le rapport de la semaine.'],
  ['Documents', 'Les documents partagés avec vous.'],
]
</script>

<template>
  <section>
    <header class="ws-head">
      <div>
        <h1>{{ greeting(currentUser!.full_name) }}</h1>
        <p>Vos tâches et votre activité.</p>
      </div>
    </header>
    <div class="ws-grid">
      <article v-for="[title, text] in modules" :key="title" class="tile">
        <h2>{{ title }}</h2>
        <p>{{ text }}</p>
        <span class="soon">Prochain lot</span>
      </article>
    </div>
  </section>
</template>
