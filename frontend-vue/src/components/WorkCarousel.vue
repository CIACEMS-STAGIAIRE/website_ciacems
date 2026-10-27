<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import { projects } from '../content'

const featured = projects.filter(p => p.featured)
const track = ref<HTMLElement>()
const atStart = ref(true)
const atEnd = ref(false)

const update = () => {
  const el = track.value
  if (!el) return
  atStart.value = el.scrollLeft <= 4
  atEnd.value = el.scrollLeft + el.clientWidth >= el.scrollWidth - 4
}
const move = (dir: number) => {
  const el = track.value
  if (!el) return
  const card = el.querySelector('li')
  const step = card ? card.getBoundingClientRect().width + 20 : el.clientWidth * .8
  const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  el.scrollBy({ left: dir * step, behavior: reduce ? 'auto' : 'smooth' })
}
onMounted(() => { update(); window.addEventListener('resize', update) })
onUnmounted(() => window.removeEventListener('resize', update))
</script>

<template>
  <div class="work-carousel">
    <div class="work-controls">
      <button type="button" class="work-arrow" :disabled="atStart" aria-label="Réalisations précédentes" @click="move(-1)">←</button>
      <button type="button" class="work-arrow" :disabled="atEnd" aria-label="Réalisations suivantes" @click="move(1)">→</button>
    </div>
    <ul ref="track" class="work-track" tabindex="0" aria-label="Réalisations, faire défiler horizontalement" @scroll.passive="update">
      <li v-for="project in featured" :key="project.id" class="work-card">
        <RouterLink :to="{ path: '/realisations', query: { projet: project.id } }">
          <span class="work-shot"><img :src="project.thumb || project.image" :alt="project.alt || ''" width="720" :height="project.size ? Math.round(720 * project.size[1] / project.size[0]) : 325" loading="lazy" decoding="async"></span>
          <span class="work-sector">{{ project.sector }}</span>
          <strong class="work-title">{{ project.title }}</strong>
          <span class="work-text">{{ project.description }}</span>
          <span class="work-more">Voir le projet <span aria-hidden="true">↗</span></span>
        </RouterLink>
      </li>
    </ul>
  </div>
</template>
