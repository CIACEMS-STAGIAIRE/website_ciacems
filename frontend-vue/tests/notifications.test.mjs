import test from 'node:test'
import assert from 'node:assert/strict'
import { badge, isNew } from '../erp/src/notifications.ts'

const items = [
  { kind: 'a_signer', action: true, at: null },
  { kind: 'conge_decide', action: false, at: '2027-03-10T09:00:00Z' },
  { kind: 'parapheur_signe', action: false, at: '2027-03-08T09:00:00Z' },
  { kind: 'agenda', action: false, at: null },
]

test('the badge counts actions and news not yet seen', () => {
  assert.equal(badge(items, null), 3)
  assert.equal(badge(items, '2027-03-09T00:00:00Z'), 2)
  assert.equal(badge(items, '2027-03-11T00:00:00Z'), 1)
})

test('news without a date are never new', () => {
  assert.equal(isNew(items[3], null), false)
  assert.equal(isNew(items[1], '2027-03-09T00:00:00Z'), true)
})
