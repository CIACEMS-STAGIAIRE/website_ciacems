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
const routes = [
 {path:'/',component:()=>import('./views/Home.vue'),meta:{title:'L’ingénierie avant le code'}},
 {path:'/services',component:()=>import('./views/Services.vue'),meta:{title:'Expertises & services'}},
 {path:'/realisations',component:()=>import('./views/Projects.vue'),meta:{title:'Nos réalisations'}},
 {path:'/tarifs',component:()=>import('./views/Pricing.vue'),meta:{title:'Forfaits & accompagnement'}},
 {path:'/formations',component:()=>import('./views/Training.vue'),meta:{title:'Former des ingénieurs qui pensent'}},
 {path:'/contact',component:()=>import('./views/Contact.vue'),meta:{title:'Parlons de votre système'}},
 {path:'/:pathMatch(.*)*',component:()=>import('./views/NotFound.vue'),meta:{title:'Page introuvable'}}
]
export const router = createRouter({history:createWebHistory(),routes,scrollBehavior(to,from,saved){return saved || (to.hash ? {el:to.hash,top:110,behavior:matchMedia('(prefers-reduced-motion: reduce)').matches?'auto':'smooth'} : {top:0})}})
router.afterEach(to=>{document.title=`CIACEMS — ${to.meta.title}`})
createApp(App).use(router).mount('#app')
