<script setup lang="ts">
import {computed,ref,onMounted,watch} from 'vue'
import {useRoute,useRouter} from 'vue-router'
import PageIntro from '../components/PageIntro.vue'
import CallToAction from '../components/CallToAction.vue'
import {projects} from '../content'
import {useReveal} from '../composables/useReveal'
useReveal()
const route=useRoute(),router=useRouter(),filter=ref('Toutes'),dialog=ref<HTMLDialogElement>(),selected=ref<(typeof projects)[number]|null>(null)
const categories=['Toutes','Systèmes métier','Web & plateformes','Pilotage & données']
const filtered=computed(()=>projects.filter(p=>filter.value==='Toutes'||p.category===filter.value))
function openProject(p:(typeof projects)[number]){selected.value=p;dialog.value?.showModal()}
function closeProject(){dialog.value?.close();if(route.query.projet)router.replace({path:'/realisations'})}
function fromQuery(){const p=projects.find(p=>p.id===route.query.projet);if(p)openProject(p)}
onMounted(fromQuery);watch(()=>route.query.projet,fromQuery)
</script>
<template><PageIntro number="02" eyebrow="Réalisations" title="Pensés pour l’usage." accent="Construits pour le réel." description="Gestion du sport, plateformes web, pilotage des organisations : découvrez les réalisations présentées par CIACEMS."/><section class="wrap section projects-section"><div class="filter-row" aria-label="Filtrer les réalisations"><button v-for="c in categories" :key="c" :aria-pressed="filter===c" :class="{selected:filter===c}" @click="filter=c">{{c}}</button><span class="mono" aria-live="polite">{{filtered.length}} projets</span></div><div class="projects-grid"><article v-for="p in filtered" :key="p.id" class="project-card"><button class="project-image" @click="openProject(p)" :aria-label="`Découvrir ${p.title}`"><img :src="p.image" :alt="`Capture de ${p.title}`" width="900" height="600" loading="lazy"><span class="project-open" aria-hidden="true">↗</span></button><div class="project-info"><div><p class="eyebrow">{{p.category}}</p><h2>{{p.title}}</h2></div></div><p>{{p.description}}</p><div class="tags"><span v-for="tag in p.tags" :key="tag">{{tag}}</span></div></article></div></section><dialog ref="dialog" class="project-dialog" @click="($event.target===dialog)&&closeProject()" @cancel.prevent="closeProject"><div v-if="selected" class="dialog-inner"><button class="dialog-close" autofocus @click="closeProject" aria-label="Fermer le projet">×</button><img :src="selected.image" :alt="`Interface de ${selected.title}`"><p class="eyebrow">{{selected.category}}</p><h2>{{selected.title}}</h2><p>{{selected.description}}</p><div class="tags"><span v-for="t in selected.tags" :key="t">{{t}}</span></div><RouterLink :to="{path:'/contact',query:{sujet:`Un projet comme ${selected.title}`}}" class="button gold" @click="dialog?.close()">Discuter d’un projet similaire ↗</RouterLink></div></dialog><CallToAction/></template>
