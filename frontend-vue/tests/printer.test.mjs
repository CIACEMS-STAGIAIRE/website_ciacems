import test from 'node:test'
import assert from 'node:assert/strict'
import { encodeHeader, inkColors, inkName, printable, progressText, reasonsText } from '../erp/src/printer.ts'

test('a tri-colour cartridge shows its three colours', () => {
  assert.deepEqual(inkColors('#00FFFF#FF00FF#FFFF00'), ['#00FFFF', '#FF00FF', '#FFFF00'])
  assert.deepEqual(inkColors('#000000'), ['#000000'])
  assert.deepEqual(inkColors(''), ['#8a94a6'])
  assert.equal(inkName('black ink'), 'Noir')
  assert.equal(inkName('tri-color ink'), 'Couleur')
  assert.equal(inkName('Cyan'), 'Cyan')
})

test('printer messages in plain French, without the severity suffixes', () => {
  assert.deepEqual(reasonsText(['media-empty-error', 'marker-supply-low-warning', 'none']), ['Plus de papier', 'Encre faible'])
  assert.deepEqual(reasonsText(['media-jam', 'door-open-report', 'toner-low']), ['Bourrage papier', 'Capot ouvert'])
})

test('only PDF and JPEG are sent to the printer', () => {
  assert.equal(printable('application/pdf'), true)
  assert.equal(printable('image/jpeg'), true)
  assert.equal(printable('image/png'), false)
  assert.equal(printable('application/vnd.openxmlformats-officedocument.wordprocessingml.document'), false)
})

test('headers carry accents safely', () => {
  assert.equal(encodeHeader({ title: 'Facture n° 12' }), '%7B%22title%22%3A%22Facture%20n%C2%B0%2012%22%7D')
})

test('ink levels the printer does not report', async () => {
  const { inkLevel } = await import('../erp/src/printer.ts')
  assert.equal(inkLevel(-2), 'niveau non communiqué')
  assert.equal(inkLevel(-1), 'niveau non communiqué')
  assert.equal(inkLevel(0), '0 %')
  assert.equal(inkLevel(73), '73 %')
})

test('how a PDF reaches the printer', async () => {
  const { pdfRoute } = await import('../erp/src/printer.ts')
  assert.equal(pdfRoute(['application/pdf', 'image/jpeg']), 'direct')
  assert.equal(pdfRoute(['image/jpeg', 'image/pwg-raster']), 'converted')
  assert.equal(pdfRoute(['image/jpeg', 'image/urf']), 'none')
})

test('print progress in plain French, with the bar fraction', () => {
  assert.deepEqual(progressText({ etape: 'pages', fait: 7, total: 12 }), { text: 'Préparation des pages : 7 / 12', share: 7 / 12 })
  assert.deepEqual(progressText({ etape: 'envoi' }), { text: 'Envoi à l’imprimante…', share: 1 })
  assert.deepEqual(progressText(null), { text: 'Préparation…', share: 0 })
  assert.deepEqual(progressText({ etape: 'pages', fait: 0, total: 0 }), { text: 'Préparation…', share: 0 })
})
