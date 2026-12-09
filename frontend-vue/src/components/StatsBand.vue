<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import gsap from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { stats } from '../content'
gsap.registerPlugin(ScrollTrigger)

const band = ref<HTMLElement>()
const shown = ref(stats.map(s => s.value))
let mm: gsap.MatchMedia | undefined

onMounted(() => {
  mm = gsap.matchMedia()
  mm.add('(prefers-reduced-motion: no-preference)', () => {
    const counters = stats.map(() => ({ n: 0 }))
    shown.value = stats.map(() => 0)
    ScrollTrigger.create({
      trigger: band.value,
      start: 'top 88%',
      once: true,
      onEnter: () => counters.forEach((c, i) => gsap.to(c, {
        n: stats[i].value, duration: 1.6, delay: i * .12, ease: 'power2.out',
        onUpdate: () => { shown.value[i] = Math.round(c.n) }
      }))
    })
    return () => { shown.value = stats.map(s => s.value) }
  })
})
onUnmounted(() => mm?.revert())
</script>

<template>
  <section ref="band" class="stats-band" aria-labelledby="stats-title">
    <div class="wrap">
      <h2 id="stats-title" class="sr-only">CIACEMS en quelques chiffres</h2>
      <ul class="stats-list">
        <li v-for="(item, i) in stats" :key="item.label" class="stat">
          <span class="stat-value" aria-hidden="true">{{ item.prefix }}{{ shown[i] }}{{ item.suffix }}</span>
          <span class="stat-label" aria-hidden="true">{{ item.label }}</span>
          <span class="sr-only">{{ item.prefix ? 'Plus de ' : '' }}{{ item.value }}{{ item.suffix }} {{ item.label }}</span>
        </li>
      </ul>
    </div>
  </section>
</template>
