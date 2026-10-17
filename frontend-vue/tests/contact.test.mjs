import test from 'node:test'
import assert from 'node:assert/strict'
import {createMailto} from '../src/contact.mjs'
test('email subject and body preserve accents, ampersands and newlines without injecting headers',()=>{
 const form={nom:'Koffi & équipe',organisation:'Cabinet',email:'client@example.ci',sujet:'Audit & SI ?bcc=other@example.ci',budget:'300 000 FCFA',message:'Première ligne\nDeuxième ligne & besoins + contraintes'}
 const link=createMailto(form,'info@ciacems.net'),query=new URLSearchParams(link.split('?')[1])
 assert.equal(link.split('?')[0],'mailto:info@ciacems.net')
 assert.equal(query.size,2)
 assert.equal(query.get('subject'),'CIACEMS — '+form.sujet)
 assert.ok(query.get('body').includes(form.message))
 assert.ok(query.get('body').includes(form.email))
 assert.ok(query.get('body').includes(form.budget))
})
