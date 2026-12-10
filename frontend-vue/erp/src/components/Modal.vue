<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'
import Icon from './Icon.vue'

const props = defineProps<{ open: boolean; title: string; wide?: boolean }>()
const emit = defineEmits<{ close: [] }>()
const panel = ref<HTMLElement>()
let previous: HTMLElement | null = null

function onKey(e: KeyboardEvent) {
  if (e.key === 'Escape') emit('close')
}

watch(
  () => props.open,
  async (open) => {
    if (open) {
      previous = document.activeElement as HTMLElement | null
      document.addEventListener('keydown', onKey)
      await nextTick()
      panel.value?.querySelector<HTMLElement>('input, select, textarea, button')?.focus()
    } else {
      document.removeEventListener('keydown', onKey)
      previous?.focus()
    }
  },
)
onBeforeUnmount(() => document.removeEventListener('keydown', onKey))
</script>

<template>
  <Teleport to="body">
    <Transition name="modal">
      <div v-if="open" class="backdrop" @mousedown.self="emit('close')">
        <section ref="panel" class="panel" :class="{ wide }" role="dialog" aria-modal="true" :aria-label="title">
          <header>
            <h2>{{ title }}</h2>
            <button type="button" class="x" aria-label="Fermer" @click="emit('close')"><Icon name="close" /></button>
          </header>
          <slot />
        </section>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.backdrop {
  position: fixed; inset: 0; z-index: 50; background: rgba(2, 31, 53, .45); backdrop-filter: blur(6px);
  display: grid; place-items: center; padding: 20px; overflow-y: auto;
}
.panel {
  width: min(560px, 100%); background: var(--frame); border-radius: 28px; padding: 28px;
  box-shadow: 0 30px 80px rgba(2, 31, 53, .3); display: grid; gap: 20px;
}
.panel.wide { width: min(760px, 100%); }
header { display: flex; justify-content: space-between; align-items: center; gap: 16px; }
h2 { font-size: 24px; font-weight: 700; letter-spacing: -.03em; }
.x { width: 42px; height: 42px; border-radius: 50%; border: 0; background: var(--tile); display: grid; place-items: center; cursor: pointer; }
.x:hover { background: var(--tile-2); }
.modal-enter-active, .modal-leave-active { transition: opacity .2s var(--ease); }
.modal-enter-active .panel, .modal-leave-active .panel { transition: transform .25s var(--ease); }
.modal-enter-from, .modal-leave-to { opacity: 0; }
.modal-enter-from .panel { transform: translateY(16px) scale(.98); }
.modal-leave-to .panel { transform: translateY(8px); }
</style>
