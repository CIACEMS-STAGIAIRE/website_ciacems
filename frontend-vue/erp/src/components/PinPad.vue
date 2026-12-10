<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import Icon from './Icon.vue'

// Clavier du code PIN : touches à l'écran et clavier physique. Les chiffres ne sont
// jamais affichés, seulement des points.
const props = defineProps<{ busy?: boolean }>()
const emit = defineEmits<{ submit: [pin: string] }>()
const pin = ref('')
const shaking = ref(false)

function press(d: string) {
  if (props.busy || pin.value.length >= 12) return
  pin.value += d
}
function back() {
  pin.value = pin.value.slice(0, -1)
}
function submit() {
  if (props.busy || pin.value.length < 6) return
  emit('submit', pin.value)
}
/** Appelé par la page quand le code est refusé. */
function fail() {
  pin.value = ''
  shaking.value = true
  setTimeout(() => (shaking.value = false), 450)
}
defineExpose({ fail })

function onKey(e: KeyboardEvent) {
  if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return
  if (/^\d$/.test(e.key)) press(e.key)
  else if (e.key === 'Backspace') back()
  else if (e.key === 'Enter') submit()
}
onMounted(() => document.addEventListener('keydown', onKey))
onBeforeUnmount(() => document.removeEventListener('keydown', onKey))
</script>

<template>
  <div class="pinpad">
    <div class="dots" :class="{ shake: shaking }" role="status" :aria-label="`${pin.length} chiffre(s) saisi(s)`">
      <span v-for="i in Math.max(6, pin.length)" :key="i" :class="{ on: i <= pin.length }" />
    </div>
    <div class="keys">
      <button v-for="d in ['1', '2', '3', '4', '5', '6', '7', '8', '9']" :key="d" type="button" :disabled="busy" @click="press(d)">{{ d }}</button>
      <button type="button" class="ghost" aria-label="Effacer le dernier chiffre" :disabled="busy || !pin" @click="back"><Icon name="left" /></button>
      <button type="button" :disabled="busy" @click="press('0')">0</button>
      <button type="button" class="ok" aria-label="Valider" :disabled="busy || pin.length < 6" @click="submit"><Icon name="tick" /></button>
    </div>
  </div>
</template>

<style scoped>
.pinpad { display: grid; gap: 26px; justify-items: center; }
.dots { display: flex; gap: 12px; min-height: 16px; }
.dots span { width: 14px; height: 14px; border-radius: 50%; background: rgba(255, 255, 255, .16); transition: background .15s, transform .15s; }
.dots span.on { background: var(--gold); transform: scale(1.1); }
.shake { animation: shake .4s; }
@keyframes shake {
  20%, 60% { transform: translateX(-9px); }
  40%, 80% { transform: translateX(9px); }
}
.keys { display: grid; grid-template-columns: repeat(3, 72px); gap: 14px; }
.keys button {
  height: 72px; border-radius: 50%; border: 0; background: rgba(255, 255, 255, .08); color: #fff; font: inherit; font-size: 24px; font-weight: 500;
  cursor: pointer; display: grid; place-items: center; transition: background .15s, transform .1s;
}
.keys button:hover:not(:disabled) { background: rgba(255, 255, 255, .16); }
.keys button:active:not(:disabled) { transform: scale(.94); }
.keys button:disabled { opacity: .35; cursor: default; }
.keys .ghost { background: transparent; }
.keys .ok { background: var(--gold); color: var(--night); }
.keys .ok:hover:not(:disabled) { background: #ffbd1a; }
@media (prefers-reduced-motion: reduce) { .shake { animation: none; } }
</style>
