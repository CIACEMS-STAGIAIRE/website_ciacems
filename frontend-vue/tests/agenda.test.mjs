import test from 'node:test'
import assert from 'node:assert/strict'
import { dayLayout, mondayOf, splitIso, toIso, weekDays } from '../erp/src/agenda.ts'

const ev = (id, starts_at, ends_at, all_day = false) => ({ id, title: id, starts_at, ends_at, all_day })

test('weeks start on Monday', () => {
  assert.equal(mondayOf('2027-01-14'), '2027-01-11')
  assert.equal(mondayOf('2027-01-17'), '2027-01-11')
  assert.equal(mondayOf('2027-01-11'), '2027-01-11')
  assert.deepEqual(weekDays('2027-01-11').map((d) => d.slice(8)), ['11', '12', '13', '14', '15', '16', '17'])
})

test('times are Abidjan times, that is UTC', () => {
  assert.equal(toIso('2027-01-12', '15:30'), '2027-01-12T15:30:00Z')
  assert.deepEqual(splitIso('2027-01-12T15:30:00Z'), { date: '2027-01-12', time: '15:30' })
})

test('overlapping appointments share the width of the day', () => {
  const l = dayLayout(
    [ev('a', '2027-01-12T09:00:00Z', '2027-01-12T10:00:00Z'), ev('b', '2027-01-12T09:30:00Z', '2027-01-12T11:00:00Z'), ev('c', '2027-01-12T11:00:00Z', '2027-01-12T12:00:00Z')],
    '2027-01-12',
  )
  const by = Object.fromEntries(l.timed.map((x) => [x.event.id, x]))
  assert.equal(by.a.cols, 2)
  assert.notEqual(by.a.col, by.b.col)
  assert.equal(by.c.cols, 1, 'back to back is not an overlap')
  assert.equal(by.a.top, 9 * 60)
  assert.equal(by.b.height, 90)
})

test('whole days and multi-day events appear on each day they cover', () => {
  const evs = [ev('mission', '2027-01-14T00:00:00Z', '2027-01-15T00:00:00Z', true), ev('nuit', '2027-01-12T22:00:00Z', '2027-01-13T02:00:00Z')]
  assert.deepEqual(dayLayout(evs, '2027-01-15').allDay.map((e) => e.id), ['mission'])
  assert.deepEqual(dayLayout(evs, '2027-01-16').allDay, [])
  const night = dayLayout(evs, '2027-01-13').timed[0]
  assert.equal(night.top, 0)
  assert.equal(night.height, 120)
})
