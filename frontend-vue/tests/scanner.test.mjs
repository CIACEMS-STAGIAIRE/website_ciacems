import test from 'node:test'
import assert from 'node:assert/strict'
import { MAX_UPLOAD, defaultDpi, desktopInvoke, printerState, tooHeavy } from '../erp/src/scanner.ts'

test('200 dpi by default, otherwise the closest resolution to it', () => {
  assert.equal(defaultDpi([75, 100, 200, 300, 600, 1200]), 200)
  assert.equal(defaultDpi([75, 150, 300]), 150)
  assert.equal(defaultDpi([300, 600]), 300)
  assert.equal(defaultDpi([]), null)
})

test('printer and feeder status in plain French', () => {
  assert.equal(printerState({ state: 'Idle', adf_state: 'ScannerAdfLoaded' }), 'Prête · feuilles dans le chargeur')
  assert.equal(printerState({ state: 'Idle', adf_state: 'ScannerAdfEmpty' }), 'Prête · chargeur vide')
  assert.equal(printerState({ state: 'Processing', adf_state: null }), 'Occupée')
  assert.equal(printerState({ state: 'Down', adf_state: 'ScannerAdfJam' }), 'Hors service · bourrage papier dans le chargeur')
})

test('the scanner only exists inside the desktop app', () => {
  assert.equal(desktopInvoke({}), null)
  const invoke = () => {}
  assert.equal(desktopInvoke({ __TAURI__: { core: { invoke } } }), invoke)
})

test('a PDF above the Documents limit is flagged before sending', () => {
  assert.equal(tooHeavy(MAX_UPLOAD), false)
  assert.equal(tooHeavy(MAX_UPLOAD + 1), true)
})
