import { createApp } from 'vue'
import '@fontsource-variable/geist/wght.css'
import '@fontsource/geist-mono/latin-500.css'
import './style.css'
import App from './App.vue'
import { router } from './router'

createApp(App).use(router).mount('#app')
