import { createApp } from 'vue'
import { createRouter, createWebHistory } from 'vue-router'
import '@fontsource/oswald/latin-400.css'
import '@fontsource/oswald/latin-500.css'
import '@fontsource/oswald/latin-600.css'
import '@fontsource/onest/latin-400.css'
import '@fontsource/onest/latin-500.css'
import '@fontsource/onest/latin-600.css'
import './style.css'
import App from './App.vue'
import { homeDescription, pages, siteOrigin } from './siteMeta.mjs'

const descriptions = Object.fromEntries(pages.map(([path, , description]) => [`/${path}`.replace(/\/$/, '') || '/', description]))
const routes = [
 {path:'/',component:()=>import('./views/Home.vue'),meta:{title:'L’ingénierie avant le code',description:descriptions['/']}},
 {path:'/services',component:()=>import('./views/Services.vue'),meta:{title:'Expertises & services',description:descriptions['/services']}},
 {path:'/realisations',component:()=>import('./views/Projects.vue'),meta:{title:'Nos réalisations',description:descriptions['/realisations']}},
 {path:'/tarifs',component:()=>import('./views/Pricing.vue'),meta:{title:'Forfaits & accompagnement',description:descriptions['/tarifs']}},
 {path:'/formations',component:()=>import('./views/Training.vue'),meta:{title:'Former des ingénieurs qui pensent',description:descriptions['/formations']}},
 {path:'/contact',component:()=>import('./views/Contact.vue'),meta:{title:'Parlons de votre système',description:descriptions['/contact']}},
 {path:'/:pathMatch(.*)*',component:()=>import('./views/NotFound.vue'),meta:{title:'Page introuvable',description:'Cette page n’existe pas ou a changé d’adresse. Revenez à l’accueil de CIACEMS.'}}
]
export const router = createRouter({history:createWebHistory(),routes,scrollBehavior(to,from,saved){return saved || (to.hash ? {el:to.hash,top:110,behavior:matchMedia('(prefers-reduced-motion: reduce)').matches?'auto':'smooth'} : {top:0})}})

function setMeta(selector: string, content: string) {
  document.querySelector(selector)?.setAttribute('content', content)
}

router.afterEach(to => {
  const title = `CIACEMS — ${to.meta.title}`
  const description = typeof to.meta.description === 'string' ? to.meta.description : homeDescription
  const url = `${siteOrigin}${to.path === '/' ? '/' : to.path}`
  document.title = title
  setMeta('meta[name="description"]', description)
  setMeta('meta[property="og:title"]', title)
  setMeta('meta[property="og:description"]', description)
  setMeta('meta[property="og:url"]', url)
  setMeta('meta[name="twitter:title"]', title)
  setMeta('meta[name="twitter:description"]', description)
  document.querySelector('link[rel="canonical"]')?.setAttribute('href', url)
})

if (import.meta.env.PROD && 'serviceWorker' in navigator) {
  window.addEventListener('load', () => {
    navigator.serviceWorker.register('/sw.js').catch(() => {})
  })
}

createApp(App).use(router).mount('#app')
