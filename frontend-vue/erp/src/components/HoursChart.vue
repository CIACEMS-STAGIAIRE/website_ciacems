<script setup lang="ts">
import { computed, ref } from 'vue'

// Heures pointées par jour : une seule série, barres fines arrondies en haut,
// infobulle au survol ou au focus, et vue tableau pour l'accessibilité.
const props = defineProps<{ data: { day: string; hours: number; people: number }[] }>()

const W = 640
const H = 220
const pad = { top: 16, right: 8, bottom: 28, left: 34 }
const asTable = ref(false)
const hover = ref<number | null>(null)

const max = computed(() => {
  const m = Math.max(8, ...props.data.map((d) => d.hours))
  return Math.ceil(m / 8) * 8
})
const ticks = computed(() => [0, 0.25, 0.5, 0.75, 1].map((f) => Math.round(max.value * f)))
const band = computed(() => (W - pad.left - pad.right) / Math.max(props.data.length, 1))
const barW = computed(() => Math.min(22, band.value - 6))
const y = (v: number) => pad.top + (H - pad.top - pad.bottom) * (1 - v / max.value)
const label = (d: string, long = false) =>
  new Date(`${d}T12:00:00Z`).toLocaleDateString('fr-FR', long ? { weekday: 'long', day: 'numeric', month: 'long' } : { day: 'numeric' })
const isWeekend = (d: string) => [0, 6].includes(new Date(`${d}T12:00:00Z`).getUTCDay())
const fmt = (h: number) => `${Math.floor(h)} h ${String(Math.round((h % 1) * 60)).padStart(2, '0')}`

// Barre arrondie en haut (4 px), posée à plat sur la ligne de base.
function bar(i: number, v: number) {
  const x = pad.left + band.value * i + (band.value - barW.value) / 2
  const top = y(v)
  const base = y(0)
  const r = Math.min(4, (base - top) / 2, barW.value / 2)
  if (base - top < 0.5) return ''
  return `M${x},${base}V${top + r}Q${x},${top} ${x + r},${top}H${x + barW.value - r}Q${x + barW.value},${top} ${x + barW.value},${top + r}V${base}Z`
}
</script>

<template>
  <div class="hc">
    <button type="button" class="hc-toggle" @click="asTable = !asTable">{{ asTable ? 'Voir le graphique' : 'Voir le tableau' }}</button>
    <table v-if="asTable" class="hc-table">
      <thead><tr><th>Jour</th><th>Heures</th><th>Personnes</th></tr></thead>
      <tbody><tr v-for="d in data" :key="d.day"><td>{{ label(d.day, true) }}</td><td>{{ fmt(d.hours) }}</td><td>{{ d.people }}</td></tr></tbody>
    </table>
    <div v-else class="hc-plot">
      <svg :viewBox="`0 0 ${W} ${H}`" role="img" :aria-label="`Heures pointées par jour sur ${data.length} jours`" @mouseleave="hover = null">
        <g class="grid">
          <g v-for="t in ticks" :key="t">
            <line :x1="pad.left" :x2="W - pad.right" :y1="y(t)" :y2="y(t)" />
            <text :x="pad.left - 8" :y="y(t) + 4" text-anchor="end">{{ t }}</text>
          </g>
        </g>
        <g v-for="(d, i) in data" :key="d.day">
          <path :d="bar(i, d.hours)" class="bar" :class="{ dim: hover !== null && hover !== i }" />
          <text :x="pad.left + band * i + band / 2" :y="H - 8" text-anchor="middle" class="x" :class="{ we: isWeekend(d.day) }">{{ label(d.day) }}</text>
          <rect
            :x="pad.left + band * i" :y="pad.top" :width="band" :height="H - pad.top - pad.bottom" class="hit" tabindex="0"
            :aria-label="`${label(d.day, true)} : ${fmt(d.hours)}, ${d.people} personne(s)`"
            @mouseenter="hover = i" @focus="hover = i" @blur="hover = null"
          />
        </g>
      </svg>
      <div
        v-if="hover !== null && data[hover]" class="tip"
        :style="{ left: `${((pad.left + band * hover + band / 2) / W) * 100}%`, top: `${(y(data[hover]!.hours) / H) * 100}%` }"
      >
        <b>{{ fmt(data[hover]!.hours) }}</b>
        <span>{{ label(data[hover]!.day, true) }} · {{ data[hover]!.people }} pers.</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.hc { position: relative; }
.hc-toggle { position: absolute; top: -50px; right: 0; border: 0; background: var(--tile); border-radius: 999px; padding: 8px 14px; font-size: 13px; cursor: pointer; color: var(--ink); }
.hc-toggle:hover { background: var(--tile-2); }
.hc-plot { position: relative; }
svg { width: 100%; height: auto; display: block; overflow: visible; }
.grid line { stroke: var(--line); stroke-width: 1; }
.grid text, .x { fill: var(--soft); font-size: 11px; font-variant-numeric: tabular-nums; }
.x.we { fill: var(--tile-2); }
.bar { fill: var(--night); transition: opacity .15s; }
.bar.dim { opacity: .35; }
.hit { fill: transparent; cursor: default; outline: none; }
.tip {
  position: absolute; transform: translate(-50%, calc(-100% - 10px)); background: var(--night); color: #fff; border-radius: 12px;
  padding: 8px 12px; font-size: 12px; white-space: nowrap; pointer-events: none; display: grid; gap: 2px; box-shadow: 0 10px 24px rgba(2, 31, 53, .2);
}
.tip b { font-size: 15px; font-variant-numeric: tabular-nums; }
.tip span { color: #a9bdd0; }
.hc-table { width: 100%; border-collapse: collapse; font-size: 14px; }
.hc-table th { text-align: left; color: var(--muted); font-weight: 500; font-size: 13px; padding: 8px; }
.hc-table td { padding: 8px; border-top: 1px solid var(--line); font-variant-numeric: tabular-nums; }
</style>
