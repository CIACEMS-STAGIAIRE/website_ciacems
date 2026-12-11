<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'

const now = ref(new Date())
let timer: number | undefined
onMounted(() => (timer = window.setInterval(() => (now.value = new Date()), 1000)))
onBeforeUnmount(() => window.clearInterval(timer))

const time = (d: Date) => d.toLocaleTimeString('fr-FR', { timeZone: 'Africa/Abidjan', hour: '2-digit', minute: '2-digit' })
const date = (d: Date) => d.toLocaleDateString('fr-FR', { timeZone: 'Africa/Abidjan', weekday: 'long', day: 'numeric', month: 'long' })
</script>

<template>
  <div class="page">
    <div class="frame">
      <main class="form-side">
        <img class="logo rise d1" src="/logo-ciacems.png" alt="CIACEMS" width="120" height="88" />
        <div class="form-wrap">
          <RouterView v-slot="{ Component }">
            <Transition name="swap" mode="out-in"><component :is="Component" /></Transition>
          </RouterView>
        </div>
        <p class="foot">Accès réservé au personnel de CIACEMS. Les comptes sont créés par l'administrateur.</p>
      </main>

      <aside class="showcase rise d2" aria-hidden="true">
        <div class="show-top">
          <span class="chip"><i class="live" /> Abidjan, {{ time(now) }}</span>
          <span class="chip">{{ date(now) }}</span>
        </div>

        <div class="show-head">
          <h2>L'espace de travail de toute l'équipe.</h2>
          <p>Projets, clients, pointages, documents et rapports d'activité, réunis au même endroit.</p>
        </div>

        <div class="photo" />
      </aside>
    </div>
  </div>
</template>

<style scoped>
/* Pleine page : pas de marge ni de cadre autour (ceux des maquettes ne servaient qu'à la présentation). */
.page { min-height: 100dvh; background: var(--frame); display: grid; }
.frame {
  background: var(--frame); padding: 20px; display: grid; gap: 20px; min-height: 100dvh;
  grid-template-columns: minmax(360px, 1fr) minmax(0, 1.08fr); width: 100%;
}
.form-side { display: flex; flex-direction: column; padding: 8px clamp(20px, 5vw, 72px) 0; }
.logo { width: 120px; height: auto; }
.form-wrap { flex: 1; display: flex; flex-direction: column; justify-content: center; width: min(420px, 100%); padding: 24px 0; }
.foot { font-size: 13px; color: var(--soft); line-height: 1.5; }

.showcase {
  position: relative; overflow: hidden; background: var(--night); color: #fff; border-radius: 28px;
  padding: 32px; display: flex; flex-direction: column; gap: 28px;
}
.showcase::before {
  content: ''; position: absolute; width: 620px; height: 620px; right: -220px; bottom: -260px; border-radius: 50%;
  background: radial-gradient(circle, rgba(44, 133, 198, .45), rgba(44, 133, 198, 0) 65%); pointer-events: none;
}
.photo {
  /* Photo d'équipe en bas du panneau, fondue vers le haut dans le bleu nuit. */
  position: absolute; left: 0; right: 0; bottom: 0; height: 66%;
  background: linear-gradient(to top, rgba(2, 31, 53, .35), rgba(2, 31, 53, .1)), url('/equipe.jpg') center 85% / cover no-repeat;
  -webkit-mask-image: linear-gradient(to top, #000 32%, rgba(0, 0, 0, .82) 48%, rgba(0, 0, 0, .55) 62%, rgba(0, 0, 0, .28) 75%, rgba(0, 0, 0, .1) 86%, rgba(0, 0, 0, .02) 94%, transparent 100%);
  mask-image: linear-gradient(to top, #000 32%, rgba(0, 0, 0, .82) 48%, rgba(0, 0, 0, .55) 62%, rgba(0, 0, 0, .28) 75%, rgba(0, 0, 0, .1) 86%, rgba(0, 0, 0, .02) 94%, transparent 100%);
  pointer-events: none;
}
.show-top { display: flex; gap: 8px; flex-wrap: wrap; position: relative; z-index: 1; }
.chip {
  display: inline-flex; align-items: center; gap: 8px; height: 34px; padding: 0 14px; border-radius: 999px;
  background: rgba(255, 255, 255, .08); font-size: 13px; color: #cfdceb; font-variant-numeric: tabular-nums;
}
.chip:last-child::first-letter { text-transform: uppercase; }
.live { width: 8px; height: 8px; border-radius: 50%; background: var(--gold); box-shadow: 0 0 0 4px rgba(237, 168, 3, .2); }
.show-head { position: relative; z-index: 1; max-width: 460px; }
.show-head h2 { font-size: clamp(30px, 3vw, 42px); font-weight: 700; letter-spacing: -.035em; line-height: 1.08; }
.show-head p { margin-top: 14px; color: #a9bdd0; font-size: 16px; line-height: 1.6; }


.swap-enter-active, .swap-leave-active { transition: opacity .25s var(--ease), transform .25s var(--ease); }
.swap-enter-from { opacity: 0; transform: translateX(16px); }
.swap-leave-to { opacity: 0; transform: translateX(-16px); }

@media (max-width: 900px) {
  .page { padding: 0; }
  .frame { grid-template-columns: 1fr; border-radius: 0; padding: 0; min-height: 100dvh; }
  .showcase { display: none; }
  .form-side { padding: 28px 22px; }
}
</style>
