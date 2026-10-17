import {createSSRApp} from 'vue'
import {renderToString} from 'vue/server-renderer'
import {createRouter,createMemoryHistory} from 'vue-router'
import App from './App.vue'
import Home from './views/Home.vue'
import Services from './views/Services.vue'
import Projects from './views/Projects.vue'
import Pricing from './views/Pricing.vue'
import Training from './views/Training.vue'
import Contact from './views/Contact.vue'
export async function render(path:string){
 const router=createRouter({history:createMemoryHistory(),routes:[{path:'/',component:Home},{path:'/services',component:Services},{path:'/realisations',component:Projects},{path:'/tarifs',component:Pricing},{path:'/formations',component:Training},{path:'/contact',component:Contact}]})
 const app=createSSRApp(App);app.use(router);await router.push(path);await router.isReady();return renderToString(app)
}
