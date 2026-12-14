<script setup lang="ts">
import Icon, { type IconName } from '../../components/Icon.vue'
import SecurityCard from '../../components/SecurityCard.vue'
import TodayAgenda from '../../components/TodayAgenda.vue'
import { currentUser } from '../../session'
import { greeting, today } from './greeting'
import './workspace.css'

const tiles: { icon: IconName; name: string; text: string; to?: string }[] = [
  { icon: 'pen', name: 'Parapheur', text: 'Soumettre un document à la signature du DG et suivre les retours', to: '/parapheur' },
  { icon: 'calendar', name: 'Agenda du DG', text: 'Rendez-vous et réunions de la direction', to: '/agenda' },
  { icon: 'note', name: 'Nouveau document', text: 'Lettre, attestation ou ordre de mission à partir d’un modèle CIACEMS', to: '/modeles' },
  { icon: 'mail', name: 'Courrier', text: 'Enregistrer le courrier reçu et envoyé', to: '/documents?vue=courrier' },
  { icon: 'file', name: 'Documents', text: 'Déposer et retrouver un document par nom, date ou client', to: '/documents' },
  { icon: 'clock', name: 'Pointages', text: 'Qui est arrivé, qui est en retard aujourd’hui', to: '/pointages' },
  { icon: 'briefcase', name: 'Clients', text: 'Fiches, contacts et projets de chaque client', to: '/clients' },
  { icon: 'users', name: 'Personnel', text: 'Postes, contrats et périodes de stage', to: '/personnel' },
  { icon: 'scan', name: 'Scanner', text: 'Numériser un courrier et le ranger directement dans le bon dossier', to: '/scanner' },
  { icon: 'printer', name: 'Imprimer', text: 'Envoyer un document à l’imprimante du bureau', to: '/imprimer' },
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
          <component
            :is="t.to ? 'RouterLink' : 'article'" v-for="(t, i) in tiles" :key="t.name" :to="t.to" class="tile rise"
            :class="[`d${Math.min(i + 1, 5)}`, { lead: i === 0 }]" style="text-decoration: none; color: inherit"
          >
            <span class="t-icon"><Icon :name="t.icon" :size="24" /></span>
            <span v-if="!t.to" class="status next">Bientôt</span>
            <b>{{ t.name }}</b>
            <small>{{ t.text }}</small>
          </component>
        </div>
      </div>
      <aside class="ws-aside"><TodayAgenda title="Agenda du DG aujourd’hui" /><SecurityCard /></aside>
    </div>
  </section>
</template>
