import test from 'node:test'
import assert from 'node:assert/strict'
import { cancellable, editable, etatLabel, fcfa, modeLabel, totalOf } from '../erp/src/depenses.ts'

test('the total of an expense order adds its lines', () => {
  assert.equal(totalOf([{ amount: 30000 }, { amount: 120000 }]), 150000)
  assert.equal(totalOf([]), 0)
})

test('only drafts and refused orders can change', () => {
  assert.equal(editable('brouillon'), true)
  assert.equal(editable('refuse'), true)
  assert.equal(editable('au_parapheur'), false)
  assert.equal(editable('a_payer'), false)
})

test('a numbered order is cancelled, a draft is deleted', () => {
  assert.equal(cancellable('brouillon'), false)
  assert.equal(cancellable('au_parapheur'), true)
  assert.equal(cancellable('refuse'), true)
  assert.equal(cancellable('a_payer'), true)
  assert.equal(cancellable('annule'), false)
})

test('states and payment modes in plain French', () => {
  assert.equal(etatLabel.a_payer, 'À payer')
  assert.equal(etatLabel.au_parapheur, 'Au parapheur')
  assert.equal(modeLabel.mobile_money, 'Mobile Money')
  assert.match(fcfa(150000), /^150[\s\u202f]000 FCFA$/u)
})
