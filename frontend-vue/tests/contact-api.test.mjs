import assert from 'node:assert/strict'
import test from 'node:test'
import { parseContactError, serializeContactPayload } from '../src/contact.mjs'

test('serializeContactPayload matches the Django contact schema', () => {
  assert.deepEqual(
    serializeContactPayload({
      nom: 'Aminata Koné',
      organisation: 'Entreprise',
      email: 'visiteur@example.com',
      sujet: 'Formation',
      budget: '300 000 à 500 000 FCFA',
      message: 'Bonjour, nous souhaitons organiser une formation pour notre équipe.',
    }),
    {
      nom: 'Aminata Koné',
      organisation: 'Entreprise',
      email: 'visiteur@example.com',
      sujet: 'Formation',
      budget: '300 000 à 500 000 FCFA',
      message: 'Bonjour, nous souhaitons organiser une formation pour notre équipe.',
    },
  )
  assert.deepEqual(
    serializeContactPayload({
      nom: 'Solo',
      organisation: '',
      email: 'a@b.ci',
      sujet: 'Audit',
      budget: '',
      message: 'Message assez long pour passer la validation.',
    }).budget,
    '',
  )
})

test('parseContactError surfaces server messages', () => {
  assert.equal(parseContactError({ detail: 'Trop de demandes.' }, 429), 'Trop de demandes.')
  assert.match(parseContactError(null, 503), /temporairement indisponible/)
  assert.equal(
    parseContactError({ detail: [{ msg: 'Renseignez une adresse email valide.' }] }, 422),
    'Renseignez une adresse email valide.',
  )
})
