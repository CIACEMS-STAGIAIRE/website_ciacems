<script setup lang="ts">
import { currentUser } from '../../session'
import { greeting } from './greeting'
import './workspace.css'

const modules: [string, string][] = [
  ['Projets et tâches', 'Avancement des projets, tâches en retard, charge de chaque personne.'],
  ['Clients', 'Fiches clients, contacts, projets et factures liés.'],
  ['Personnel', 'Employés et stagiaires, contrats, périodes de stage.'],
  ['Pointages', 'Arrivées et départs du jour, retards, absences.'],
  ['Rapports d’activité', 'Rapports hebdomadaires remis par l’équipe.'],
  ['Documents', 'Courriers, contrats et archives classés par l’assistante.'],
]
</script>

<template>
  <section>
    <header class="ws-head">
      <div>
        <h1>{{ greeting(currentUser!.full_name) }}</h1>
        <p>Vue d'ensemble de l'entreprise.</p>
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
