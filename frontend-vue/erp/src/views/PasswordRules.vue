<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{ password: string }>()
const length = computed(() => [...props.password].length)
</script>

<template>
  <ul class="rules" aria-live="polite">
    <li :class="{ ok: length >= 12 }">Au moins 12 caractères ({{ length }})</li>
    <li>Une phrase facile à retenir est idéale&nbsp;: «&nbsp;Le baobab de Cocody 2026&nbsp;»</li>
    <li>Évitez votre nom, votre email et les mots de passe courants</li>
  </ul>
</template>

<style scoped>
.rules { margin: -8px 0 0; padding: 0; list-style: none; display: grid; gap: 4px; font-size: 13px; color: var(--muted); }
.rules li::before { content: '○'; margin-right: 8px; color: var(--line); }
.rules li.ok { color: var(--ok); }
.rules li.ok::before { content: '●'; color: var(--ok); }
</style>
