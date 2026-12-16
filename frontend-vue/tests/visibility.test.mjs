import test from 'node:test'
import assert from 'node:assert/strict'
import { badge, defaultVisibility, visibilityLabels } from '../erp/src/visibility.ts'

test('each visibility has a short badge, chosen people are counted', () => {
  assert.equal(badge('prive', 0), 'Privé')
  assert.equal(badge('personnes', 1), '1 personne')
  assert.equal(badge('personnes', 3), '3 personnes')
  assert.equal(badge('direction', 0), 'Direction')
  assert.equal(badge('equipe', 0), 'Équipe')
})

test('employees and interns file privately by default, the office for the team', () => {
  assert.equal(defaultVisibility('employe'), 'prive')
  assert.equal(defaultVisibility('stagiaire'), 'prive')
  assert.equal(defaultVisibility('assistante'), 'equipe')
  assert.equal(defaultVisibility('direction'), 'equipe')
  assert.equal(defaultVisibility('admin'), 'equipe')
})

test('the four choices are labelled in full', () => {
  assert.deepEqual(Object.values(visibilityLabels), ['Privé', 'Personnes choisies', 'Direction et assistante', "Toute l'équipe"])
})
