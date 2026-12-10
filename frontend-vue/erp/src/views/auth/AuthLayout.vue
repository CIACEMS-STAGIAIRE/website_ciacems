<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import Icon from '../../components/Icon.vue'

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

        <!-- Aperçu illustratif de l'ERP, à la manière d'une capture produit. -->
        <div class="preview">
          <div class="p-kpi k1">
            <span class="p-icon"><Icon name="clock" /></span>
            <span class="p-dots"><Icon name="dots" :size="16" /></span>
            <strong>14 / 18</strong>
            <small>Présents aujourd'hui</small>
          </div>
          <div class="p-kpi k2">
            <span class="p-icon"><Icon name="folder" /></span>
            <span class="p-dots"><Icon name="dots" :size="16" /></span>
            <strong>9</strong>
            <small>Projets en cours</small>
          </div>
          <div class="p-dark">
            <b>Rapports d'activité</b>
            <small>Semaine en cours</small>
            <span class="bar"><i /></span>
            <small><em>12 / 18</em> remis</small>
          </div>
          <div class="p-todo">
            <span class="sq"><Icon name="file" :size="18" /></span>
            <div><b>Valider le devis client</b><small>Aujourd'hui, 16:00</small></div>
          </div>
        </div>
      </aside>
    </div>
  </div>
</template>

<style scoped>
.page { min-height: 100dvh; padding: 20px; background: var(--canvas); display: grid; }
.frame {
  background: var(--frame); border-radius: 32px; padding: 20px; display: grid; gap: 20px;
  grid-template-columns: minmax(360px, 1fr) minmax(0, 1.08fr); max-width: 1440px; width: 100%; margin: 0 auto;
}
.form-side { display: flex; flex-direction: column; padding: 28px clamp(20px, 5vw, 72px) 20px; }
.logo { width: 120px; height: auto; }
.form-wrap { flex: 1; display: flex; flex-direction: column; justify-content: center; width: min(420px, 100%); padding: 40px 0; }
.foot { font-size: 13px; color: var(--soft); line-height: 1.5; }

.showcase {
  position: relative; overflow: hidden; background: var(--night); color: #fff; border-radius: 28px;
  padding: 32px; display: flex; flex-direction: column; gap: 28px; min-height: 640px;
}
.showcase::before {
  content: ''; position: absolute; width: 620px; height: 620px; right: -220px; bottom: -260px; border-radius: 50%;
  background: radial-gradient(circle, rgba(44, 133, 198, .45), rgba(44, 133, 198, 0) 65%); pointer-events: none;
}
.show-top { display: flex; gap: 8px; flex-wrap: wrap; position: relative; }
.chip {
  display: inline-flex; align-items: center; gap: 8px; height: 34px; padding: 0 14px; border-radius: 999px;
  background: rgba(255, 255, 255, .08); font-size: 13px; color: #cfdceb; font-variant-numeric: tabular-nums;
}
.chip:last-child::first-letter { text-transform: uppercase; }
.live { width: 8px; height: 8px; border-radius: 50%; background: var(--gold); box-shadow: 0 0 0 4px rgba(237, 168, 3, .2); }
.show-head { position: relative; max-width: 460px; }
.show-head h2 { font-size: clamp(30px, 3vw, 42px); font-weight: 700; letter-spacing: -.035em; line-height: 1.08; }
.show-head p { margin-top: 14px; color: #a9bdd0; font-size: 16px; line-height: 1.6; }

.preview {
  position: relative; margin-top: auto; display: grid; grid-template-columns: 1fr 1fr 1.15fr; gap: 14px;
  grid-template-areas: 'k1 k2 dark' 'todo todo dark';
}
.p-kpi { background: #e3ebf3; color: var(--ink); border-radius: 22px; padding: 18px; display: grid; gap: 6px; position: relative; }
.k1 { grid-area: k1; } .k2 { grid-area: k2; }
.p-icon { width: 40px; height: 40px; border-radius: 12px; background: #fff; display: grid; place-items: center; margin-bottom: 14px; }
.p-dots { position: absolute; top: 18px; right: 16px; width: 34px; height: 34px; border-radius: 50%; display: grid; place-items: center; color: var(--ink); }
.k1 .p-dots { background: var(--night); color: #fff; }
.p-kpi strong { font-size: 30px; font-weight: 700; letter-spacing: -.03em; }
.p-kpi small, .p-todo small { font-size: 13px; color: var(--muted); }
.p-dark {
  grid-area: dark; background: var(--night-2); border: 1px solid rgba(255, 255, 255, .08); border-radius: 22px; padding: 22px;
  display: flex; flex-direction: column; gap: 8px; justify-content: center;
}
.p-dark b { font-size: 19px; font-weight: 600; }
.p-dark small { color: #a9bdd0; font-size: 13px; }
.p-dark em { font-style: normal; color: #fff; font-weight: 600; }
.bar { height: 10px; border-radius: 6px; background: rgba(255, 255, 255, .14); overflow: hidden; margin: 10px 0 4px; }
.bar i { display: block; width: 67%; height: 100%; border-radius: 6px; background: var(--gold); }
.p-todo { grid-area: todo; background: #fff; color: var(--ink); border-radius: 20px; padding: 14px; display: flex; align-items: center; gap: 14px; }
.p-todo b { display: block; font-size: 15px; font-weight: 600; margin-bottom: 2px; }
.sq { width: 46px; height: 46px; border-radius: 14px; background: var(--night); color: #fff; display: grid; place-items: center; flex: none; }

.swap-enter-active, .swap-leave-active { transition: opacity .25s var(--ease), transform .25s var(--ease); }
.swap-enter-from { opacity: 0; transform: translateX(16px); }
.swap-leave-to { opacity: 0; transform: translateX(-16px); }

@media (max-width: 1100px) { .preview { grid-template-columns: 1fr 1fr; grid-template-areas: 'k1 k2' 'dark dark' 'todo todo'; } }
@media (max-width: 900px) {
  .page { padding: 0; }
  .frame { grid-template-columns: 1fr; border-radius: 0; padding: 0; min-height: 100dvh; }
  .showcase { display: none; }
  .form-side { padding: 28px 22px; }
}
</style>
