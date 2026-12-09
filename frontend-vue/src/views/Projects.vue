<script setup lang="ts">
import {computed,ref,onMounted,watch} from 'vue'
import {useRoute,useRouter} from 'vue-router'
import PageIntro from '../components/PageIntro.vue'
import CallToAction from '../components/CallToAction.vue'
import {projects,type Project} from '../content'
import {useReveal} from '../composables/useReveal'
useReveal()
const route=useRoute(),router=useRouter(),filter=ref('Toutes'),dialog=ref<HTMLDialogElement>(),selected=ref<Project|null>(null)
const categories=['Toutes','Systèmes métier','Web & plateformes','Pilotage & données']
const filtered=computed(()=>projects.filter(p=>filter.value==='Toutes'||p.category===filter.value))
function openProject(p:Project){selected.value=p;if(!dialog.value?.open)dialog.value?.showModal()}
function closeProject(){dialog.value?.close();if(route.query.projet)router.replace({path:'/realisations'})}
function fromQuery(){const p=projects.find(p=>p.id===route.query.projet);if(p)openProject(p)}
onMounted(fromQuery);watch(()=>route.query.projet,fromQuery)
</script>
<template>
  <PageIntro number="02" eyebrow="Réalisations" title="Pensés pour l’usage." accent="Construits pour le réel." description="Gestion du sport, collectivités, éducation, commerce et services en ligne : le détail des plateformes et des sites réalisés par CIACEMS."/>
  <section class="wrap section projects-section">
    <div class="filter-row" aria-label="Filtrer les réalisations">
      <button v-for="c in categories" :key="c" :aria-pressed="filter===c" :class="{selected:filter===c}" @click="filter=c">{{c}}</button>
      <span class="mono" aria-live="polite">{{filtered.length}} projets</span>
    </div>
    <div class="projects-grid">
      <article v-for="p in filtered" :key="p.id" class="project-card">
        <button class="project-image" @click="openProject(p)" :aria-label="`Voir le détail de ${p.title}`"><img :src="p.thumb||p.image" :alt="p.alt||`Capture de ${p.title}`" width="720" height="465" loading="lazy" decoding="async"><span class="project-open" aria-hidden="true">↗</span></button>
        <div class="project-info"><div><p class="eyebrow">{{p.sector||p.category}}</p><h2>{{p.title}}</h2></div></div>
        <p>{{p.description}}</p>
        <div class="tags"><span v-for="tag in p.tags" :key="tag">{{tag}}</span></div>
      </article>
    </div>
  </section>
  <dialog ref="dialog" class="project-dialog" aria-labelledby="project-dialog-title" @click="($event.target===dialog)&&closeProject()" @cancel.prevent="closeProject">
    <div v-if="selected" class="dialog-inner">
      <button class="dialog-close" autofocus @click="closeProject" aria-label="Fermer le projet">×</button>
      <img :src="selected.image" :alt="selected.alt||`Interface de ${selected.title}`" :width="selected.size?.[0]" :height="selected.size?.[1]">
      <p class="eyebrow">{{selected.sector||selected.category}}</p>
      <h2 id="project-dialog-title">{{selected.title}}</h2>
      <p>{{selected.description}}</p>
      <dl v-if="selected.need||selected.scope" class="project-facts">
        <div v-if="selected.need"><dt>Le besoin</dt><dd>{{selected.need}}</dd></div>
        <div v-if="selected.scope"><dt>Notre intervention</dt><dd>{{selected.scope}}</dd></div>
      </dl>
      <template v-if="selected.delivered">
        <h3 class="project-label">Éléments livrés</h3>
        <ul class="project-delivered"><li v-for="d in selected.delivered" :key="d">{{d}}</li></ul>
      </template>
      <ul v-if="selected.gallery" class="project-gallery">
        <li v-for="g in selected.gallery" :key="g.image"><img :src="g.image" :alt="g.alt" loading="lazy" decoding="async"></li>
      </ul>
      <div class="tags"><span v-for="t in selected.tags" :key="t">{{t}}</span></div>
      <div class="project-actions">
        <a v-for="l in selected.links" :key="l.href" :href="l.href" class="button outline" target="_blank" rel="noopener">{{l.label}} <span aria-hidden="true">↗</span><span class="sr-only">(site public, nouvel onglet)</span></a>
        <RouterLink :to="{path:'/contact',query:{sujet:`Un projet comme ${selected.title}`}}" class="button gold" @click="dialog?.close()">Discuter d’un projet similaire ↗</RouterLink>
      </div>
    </div>
  </dialog>
  <CallToAction/>
</template>
