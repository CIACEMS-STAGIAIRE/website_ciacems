<script setup lang="ts">
import { fdfp } from '../content'
defineProps<{ label?: string }>()
</script>

<template>
  <a class="fdfp-badge" :href="fdfp.url" target="_blank" rel="noopener">
    <span class="fdfp-logo"><img src="/fdfp-logo.png" alt="FDFP, Fonds de Développement de la Formation Professionnelle" width="152" height="71" loading="lazy" decoding="async"></span>
    <span class="fdfp-text"><span>{{ label || 'Opérateur de formation' }}</span><strong>Habilité FDFP</strong></span>
    <span class="sr-only">(liste officielle du FDFP, nouvel onglet)</span>
  </a>
</template>
