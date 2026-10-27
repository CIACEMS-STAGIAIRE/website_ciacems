<script setup lang="ts">
import { ref, watch, nextTick } from 'vue'
import { useRoute } from 'vue-router'
import { contact } from './content'
const route=useRoute(), menuOpen=ref(false)
const links=[['/','Accueil'],['/services','Services'],['/realisations','Réalisations'],['/tarifs','Tarifs'],['/formations','Formations']]
watch(()=>route.fullPath,async()=>{menuOpen.value=false;await nextTick();document.querySelector<HTMLElement>('main')?.focus({preventScroll:true})})
function closeMenu(){menuOpen.value=false;document.querySelector<HTMLElement>('.menu-toggle')?.focus()}
</script>
<template>
 <a class="skip-link" href="#main">Aller au contenu</a>
 <header class="site-header"><div class="nav-wrap"><RouterLink to="/" class="brand" aria-label="CIACEMS, accueil"><span class="brand-mark"><img src="/web-app-manifest-512x512.png" alt="" width="512" height="512"></span><small>Ingénierie & systèmes</small></RouterLink><nav class="desktop-nav" aria-label="Navigation principale"><RouterLink v-for="link in links" :key="link[0]" :to="link[0]" :class="{active:route.path===link[0]}">{{link[1]}}</RouterLink></nav><RouterLink to="/contact" class="nav-contact">Parlons de votre projet <span aria-hidden="true">↗</span></RouterLink><button class="menu-toggle" :aria-expanded="menuOpen" aria-controls="mobile-nav" @click="menuOpen=!menuOpen">{{menuOpen?'Fermer':'Menu'}} <span aria-hidden="true">{{menuOpen?'×':'☰'}}</span></button></div><nav v-if="menuOpen" id="mobile-nav" class="mobile-nav" aria-label="Navigation mobile" @keydown.esc="closeMenu"><RouterLink v-for="link in [...links,['/contact','Nous contacter']]" :key="link[0]" :to="link[0]">{{link[1]}} <span aria-hidden="true">↗</span></RouterLink></nav></header>
 <main id="main" tabindex="-1"><RouterView/></main>
 <footer class="site-footer wrap"><div class="footer-main"><div><RouterLink to="/" class="brand footer-brand" aria-label="CIACEMS, accueil"><span class="brand-mark"><img src="/web-app-manifest-512x512.png" alt="CIACEMS" width="512" height="512"></span></RouterLink><p>L’ingénierie avant le code.<br>La pensée avant l’outil.</p></div><div><p class="footer-label">Explorer</p><RouterLink v-for="link in links.slice(1)" :key="link[0]" :to="link[0]">{{link[1]}}</RouterLink></div><div><p class="footer-label">Entrons en conversation</p><a :href="`mailto:${contact.email}`">{{contact.email}} ↗</a><p>{{contact.location}}</p><RouterLink to="/contact">Présenter votre contexte →</RouterLink></div></div><div class="footer-bottom"><span>© {{new Date().getFullYear()}} CIACEMS. Tous droits réservés.</span><span>Conçu pour nos réalités. Pensé pour durer.</span><RouterLink :to="{path:'/',hash:'#charte'}">Notre charte ↗</RouterLink></div></footer>
</template>
