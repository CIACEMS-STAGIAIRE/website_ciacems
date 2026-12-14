<script setup lang="ts">
// Pastille d'une application : son logo (récupéré par le serveur sur le site lui-même),
// sinon ses initiales sur une couleur douce.
import { computed, ref, watch } from 'vue'
import { appInitials, appTone } from '../appLook'

const props = defineProps<{ id: string; label: string; hasIcon?: boolean; iconVersion?: number | null }>()
const broken = ref(false)
const src = computed(() => `/api/shortcuts/${props.id}/icon?v=${props.iconVersion ?? 0}`)
watch(src, () => (broken.value = false))
</script>

<template>
  <span v-if="hasIcon && !broken" class="mark site-logo"><img :src="src" alt="" loading="lazy" decoding="async" @error="broken = true" /></span>
  <span v-else class="mark" :style="appTone(label)">{{ appInitials(label) }}</span>
</template>

<style scoped>
.mark { width: 48px; height: 48px; border-radius: 15px; display: grid; place-items: center; font-weight: 700; font-size: 16px; letter-spacing: .02em; color: #fff; flex: none; }
.site-logo { background: #fff; box-shadow: inset 0 0 0 1px rgba(2, 31, 53, .08); overflow: hidden; }
.site-logo img { width: 30px; height: 30px; object-fit: contain; }
</style>
