<script setup lang="ts">
import Icon, { type IconName } from '../../components/Icon.vue'
import SecurityCard from '../../components/SecurityCard.vue'
import { currentUser } from '../../session'
import { greeting, today } from './greeting'
import './workspace.css'

const tiles: { icon: IconName; name: string; text: string }[] = [
  { icon: 'check', name: 'Mes tâches', text: 'Ce qui vous est assigné, par projet et par échéance' },
  { icon: 'clock', name: 'Mon pointage', text: 'Pointer votre arrivée et votre départ' },
  { icon: 'chart', name: 'Mon rapport', text: 'Rédiger et remettre le rapport de la semaine' },
  { icon: 'file', name: 'Documents', text: 'Les documents partagés avec vous' },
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
