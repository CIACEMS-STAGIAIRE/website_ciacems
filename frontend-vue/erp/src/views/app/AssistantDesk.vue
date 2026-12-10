<script setup lang="ts">
import Icon, { type IconName } from '../../components/Icon.vue'
import SecurityCard from '../../components/SecurityCard.vue'
import { currentUser } from '../../session'
import { greeting, today } from './greeting'
import './workspace.css'

const tiles: { icon: IconName; name: string; text: string }[] = [
  { icon: 'scan', name: 'Scanner', text: 'Numériser un courrier et le ranger directement dans le bon dossier' },
  { icon: 'printer', name: 'Imprimer', text: 'Envoyer un document à l’imprimante du bureau' },
  { icon: 'pen', name: 'Nouveau document', text: 'Lettre, note ou attestation à partir d’un modèle CIACEMS' },
  { icon: 'mail', name: 'Courrier', text: 'Enregistrer le courrier reçu et envoyé' },
  { icon: 'calendar', name: 'Agenda du DG', text: 'Rendez-vous et réunions de la direction' },
  { icon: 'archive', name: 'Archives', text: 'Retrouver un document par nom, date ou client' },
]
</script>

<template>
  <section>
    <header class="ws-head rise d1">
      <h1>{{ greeting(currentUser!.full_name) }}</h1>
      <p>{{ today() }} · tout ce qu'il faut pour la journée, au même endroit</p>
    </header>
    <div class="ws-layout">
      <div class="ws-main">
        <div class="tiles">
          <article v-for="(t, i) in tiles" :key="t.name" class="tile rise" :class="[`d${Math.min(i + 1, 5)}`, { lead: i === 0 }]">
            <span class="t-icon"><Icon :name="t.icon" :size="24" /></span>
            <span class="status next">Bientôt</span>
            <b>{{ t.name }}</b>
            <small>{{ t.text }}</small>
          </article>
        </div>
      </div>
      <aside class="ws-aside"><SecurityCard /></aside>
    </div>
  </section>
</template>
