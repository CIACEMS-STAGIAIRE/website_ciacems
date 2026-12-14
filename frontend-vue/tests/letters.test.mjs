import test from 'node:test'
import assert from 'node:assert/strict'
import { missing, prefill } from '../erp/src/letters.ts'

const aya = { id: 'u1', full_name: 'KOUASSI Aya Mireille', job_title: 'Ingénieure réseaux', department: 'Infrastructure', contract: 'cdi', start_date: '2024-03-01', end_date: null }

test('a certificate is prefilled from the staff record', () => {
  assert.deepEqual(prefill('attestation_travail', aya), {
    person_name: 'KOUASSI Aya Mireille', job_title: 'Ingénieure réseaux', department: 'Infrastructure', contract: 'cdi', start_date: '2024-03-01',
  })
  const stage = prefill('attestation_stage', { ...aya, contract: 'stage', end_date: '2027-02-28' })
  assert.equal(stage.end_date, '2027-02-28')
  assert.equal(stage.job_title, undefined, 'no job title on an internship certificate')
  assert.deepEqual(prefill('ordre_mission', aya), { person_name: 'KOUASSI Aya Mireille', job_title: 'Ingénieure réseaux' })
})

test('required fields are listed by their labels', () => {
  assert.deepEqual(missing('ordre_mission', { person_name: 'A', destination: ' ' }), ['Destination', 'Objet de la mission', 'Départ le', 'Retour le'])
  assert.deepEqual(missing('lettre', { recipient_name: 'M. le Maire', subject: 'Visite', body: 'Texte' }), [])
})
