import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
export default defineConfig(({isSsrBuild})=>({
 plugins:[vue()],
 build:{rollupOptions:{output:isSsrBuild?{}:{manualChunks(id){
  if(id.includes('/node_modules/three/'))return 'three'
  if(id.includes('/node_modules/gsap/'))return 'motion'
 }}}}
}))
