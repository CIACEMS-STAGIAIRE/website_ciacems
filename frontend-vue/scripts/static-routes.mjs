import { readFile, writeFile, mkdir } from 'node:fs/promises'
// Pre-render the six public routes for crawlability and no-JavaScript reading.
// This script runs after Vite's browser build; an SSR bundle is prepared below.
import { build } from 'vite'
await build({build:{ssr:'src/entry-server.ts',outDir:'.ssr-temp',rollupOptions:{output:{manualChunks:undefined}}},logLevel:'warn'})
const {render}=await import('../.ssr-temp/entry-server.js')
const template=await readFile('dist/index.html','utf8')
const pages=[['','L’ingénierie avant le code'],['services','Expertises & services'],['realisations','Nos réalisations'],['tarifs','Forfaits & accompagnement'],['formations','Former des ingénieurs qui pensent'],['contact','Parlons de votre système']]
for(const [path,title] of pages){
 const app=await render('/'+path)
 const html=template.replace('<div id="app"></div>',`<div id="app">${app}</div>`).replace(/<title>.*?<\/title>/,`<title>CIACEMS — ${title}</title>`)
 const dir=path?`dist/${path}`:'dist';await mkdir(dir,{recursive:true});await writeFile(`${dir}/index.html`,html)
}
const {rm}=await import('node:fs/promises');await rm('.ssr-temp',{recursive:true,force:true})
