import test from 'node:test'
import assert from 'node:assert/strict'
import { lineHt, parseAmount, parseQty, previewTotals, qtyText } from '../erp/src/sales.ts'

const l = (quantity, unit_price, discount_pct, tva_rate) => ({ description: 'x', unit: null, quantity, unit_price, discount_pct, tva_rate })

test('the preview rounds lines like the server', () => {
  assert.equal(lineHt(l(150, 75000, 0)), 112500)
  assert.equal(lineHt(l(100, 99999, 10)), 89999)
  assert.equal(lineHt(l(100, 5, 10)), 5)
})

test('the preview computes VAT per rate like the server', () => {
  const t = previewTotals([l(100, 100000, 0, 18), l(100, 50001, 0, 18), l(100, 20000, 0, 9), l(100, 30000, 0, 0)])
  assert.deepEqual(t.by_rate, [
    { rate: 18, base: 150001, tva: 27000 },
    { rate: 9, base: 20000, tva: 1800 },
    { rate: 0, base: 30000, tva: 0 },
  ])
  assert.equal(t.ttc, 228801)
})

test('quantities and amounts are read the French way', () => {
  assert.equal(parseQty('1,5'), 150)
  assert.equal(parseQty('3'), 300)
  assert.ok(Number.isNaN(parseQty('abc')))
  assert.equal(parseAmount('150 000'), 150000)
  assert.equal(parseAmount('1 250 000'), 1250000)
  assert.equal(qtyText(150), '1,5')
})
