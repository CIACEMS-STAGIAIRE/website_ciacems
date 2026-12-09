import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
export default defineConfig(({isSsrBuild})=>({
 plugins:[vue()],
 server:{proxy:{'/api':{target:process.env.FORMATIONS_BACKEND_URL || 'http://127.0.0.1:8000',changeOrigin:true}}},
 build:{rollupOptions:{output:isSsrBuild?{}:{manualChunks(id){
  if(id.includes('/node_modules/three/'))return 'three'
  if(id.includes('/node_modules/gsap/'))return 'motion'
 }}}}
}))
