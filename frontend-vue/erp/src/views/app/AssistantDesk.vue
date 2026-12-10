<script setup lang="ts">
import { currentUser } from '../../session'
import { greeting } from './greeting'
import './workspace.css'

const modules: [string, string][] = [
  ['Scanner un document', 'Numériser un courrier et le ranger directement dans le bon dossier.'],
  ['Imprimer', 'Envoyer un document à l’imprimante du bureau.'],
  ['Nouveau document', 'Lettre, note ou attestation à partir d’un modèle CIACEMS.'],
  ['Courrier', 'Enregistrer le courrier reçu et envoyé.'],
  ['Agenda de la direction', 'Rendez-vous et réunions du DG.'],
  ['Archives', 'Retrouver un document par nom, date ou client.'],
]
</script>

<template>
  <section>
    <header class="ws-head">
      <div>
        <h1>{{ greeting(currentUser!.full_name) }}</h1>
        <p>Tout ce qu'il faut pour la journée, au même endroit.</p>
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
