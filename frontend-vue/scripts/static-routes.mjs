import { readFile, writeFile, mkdir } from 'node:fs/promises'
// Pre-render the six public routes for crawlability and no-JavaScript reading.
// This script runs after Vite's browser build; an SSR bundle is prepared below.
import { build } from 'vite'
import { homeDescription, homeTitle, pages, siteOrigin } from '../src/siteMeta.mjs'
await build({build:{ssr:'src/entry-server.ts',outDir:'.ssr-temp',rollupOptions:{output:{manualChunks:undefined}}},logLevel:'warn'})
const {render}=await import('../.ssr-temp/entry-server.js')
const template=await readFile('dist/index.html','utf8')
const homeHeading = `CIACEMS — ${homeTitle}`
for(const [path,title,description] of pages){
 const app=await render('/'+path)
 const heading = `CIACEMS — ${title}`
 const url = `${siteOrigin}/${path}`
 const html=template
  .replace('<div id="app"></div>',`<div id="app">${app}</div>`)
  .replaceAll(homeHeading, heading)
  .replaceAll(homeDescription, description)
  .replaceAll('rel="canonical" href="https://ciacems.net/"', `rel="canonical" href="${url}"`)
  .replaceAll('property="og:url" content="https://ciacems.net/"', `property="og:url" content="${url}"`)
 const dir=path?`dist/${path}`:'dist';await mkdir(dir,{recursive:true});await writeFile(`${dir}/index.html`,html)
}
const {rm}=await import('node:fs/promises');await rm('.ssr-temp',{recursive:true,force:true})
