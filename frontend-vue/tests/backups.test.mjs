import test from 'node:test'
import assert from 'node:assert/strict'
import { fmtSize, isStale, statusLabel, triggerLabel } from '../erp/src/backups.ts'
import { eventLabel, groupLabels } from '../erp/src/journal.ts'

test('sizes read in French units', () => {
  assert.equal(fmtSize(850 * 1024), '850 Ko')
  assert.equal(fmtSize(412 * 1024 * 1024), '412 Mo')
  assert.equal(fmtSize(1.2 * 1024 * 1024 * 1024), '1,2 Go')
  assert.equal(fmtSize(null), '—')
})

test('status and trigger labels', () => {
  assert.equal(statusLabel('en_cours'), 'En cours')
  assert.equal(statusLabel('reussie'), 'Réussie')
  assert.equal(statusLabel('echouee'), 'Échouée')
  assert.equal(triggerLabel('nuit'), 'Nuit')
  assert.equal(triggerLabel('manuel'), 'Manuel')
})

test('a backup older than 48 hours is stale', () => {
  const now = new Date('2027-01-05T10:00:00Z')
  assert.equal(isStale('2027-01-03T11:00:00Z', now), false)
  assert.equal(isStale('2027-01-03T09:00:00Z', now), true)
  assert.equal(isStale(null, now), true)
})

test('backup actions are labelled in the journal', () => {
  for (const k of ['backup_succeeded', 'backup_failed', 'backup_stale', 'drive_connected', 'drive_disconnected']) {
    assert.notEqual(eventLabel(k), k, k)
  }
  assert.equal(groupLabels.sauvegardes, 'Sauvegardes')
})
