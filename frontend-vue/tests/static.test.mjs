import test from 'node:test'
import assert from 'node:assert/strict'
import {readFile,access} from 'node:fs/promises'
const routes=['','services','realisations','tarifs','formations','contact']
for(const route of routes)test(`/${route}: rendered content, one H1 and local assets exist`,async()=>{
 const html=await readFile(`dist/${route?route+'/':''}index.html`,'utf8')
 assert.equal((html.match(/<h1(?:\s|>)/g)||[]).length,1)
 assert.ok(html.includes('CIACEMS'))
 assert.ok(html.length>5000)
 for(const [,path] of html.matchAll(/(?:src|href)="(\/[^"?#]*)/g)){
  if(path==='/')continue
  const relative=path.slice(1)
  if(routes.includes(relative)){await access(`dist/${relative}/index.html`)}else{await access('dist/'+relative)}
 }
 assert.equal(/hello@studio|07 00 00 00 00|picsum\.photos/.test(html),false)
})
test('pricing includes FCFA values from published website',async()=>{
 const html=await readFile('dist/tarifs/index.html','utf8')
 assert.ok(html.includes('Starter'));assert.ok(html.includes('450'));assert.ok(html.includes('FCFA'))
})
