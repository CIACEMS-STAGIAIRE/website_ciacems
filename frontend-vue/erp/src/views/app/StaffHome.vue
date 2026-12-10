<script setup lang="ts">
import Icon, { type IconName } from '../../components/Icon.vue'
import SecurityCard from '../../components/SecurityCard.vue'
import { currentUser } from '../../session'
import { greeting, today } from './greeting'
import './workspace.css'

const tiles: { icon: IconName; name: string; text: string; to?: string }[] = [
  { icon: 'check', name: 'Mes tâches', text: 'Ce qui vous est assigné, par projet et par échéance', to: '/mes-taches' },
  { icon: 'clock', name: 'Mon pointage', text: 'Pointer votre arrivée et votre départ', to: '/pointages' },
  { icon: 'folder', name: 'Mes projets', text: 'Les projets auxquels vous participez', to: '/projets' },
  { icon: 'chart', name: 'Mon rapport', text: 'Rédiger et remettre le rapport de la semaine', to: '/rapports' },
  { icon: 'file', name: 'Documents', text: 'Les documents partagés avec vous', to: '/documents' },
]
</script>

<template>
  <section>
    <header class="ws-head rise d1">
      <h1>{{ greeting(currentUser!.full_name) }}</h1>
      <p>{{ today() }} · vos tâches et votre activité</p>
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
      <aside class="ws-aside"><SecurityCard /></aside>
    </div>
  </section>
</template>
