// Agenda du DG : types et calculs purs (testés dans tests/agenda.test.mjs).
// Abidjan vit à UTC+0 toute l’année : une heure saisie est une heure UTC.

export interface AgendaEvent {
  id: string
  title: string
  kind: string | null
  starts_at: string
  /** Pour un événement « journée entière » : minuit du dernier jour inclus. */
  ends_at: string
  all_day: boolean
  location: string | null
  attendees: string | null
  notes: string | null
  private: boolean
  /** Créneau seulement, sans détail (administrateur, rendez-vous privé). */
  busy_only: boolean
  created_by_name: string | null
  updated_by_name: string | null
}

export const eventKinds: Record<string, string> = {
  rendez_vous: 'Rendez-vous',
  reunion: 'Réunion',
  deplacement: 'Déplacement',
  autre: 'Autre',
}

const DAY = 864e5

function addDays(iso: string, days: number): string {
  return new Date(new Date(`${iso}T12:00:00Z`).getTime() + days * DAY).toISOString().slice(0, 10)
}

export function mondayOf(iso: string): string {
  const wd = new Date(`${iso}T12:00:00Z`).getUTCDay()
  return addDays(iso, -((wd + 6) % 7))
}

export function weekDays(monday: string): string[] {
  return Array.from({ length: 7 }, (_, i) => addDays(monday, i))
}

export function toIso(date: string, time: string): string {
  return `${date}T${time}:00Z`
}

export function splitIso(iso: string): { date: string; time: string } {
  const d = new Date(iso).toISOString()
  return { date: d.slice(0, 10), time: d.slice(11, 16) }
}

export interface Placed<E> {
  event: E
  /** Minutes depuis minuit, dans la journée affichée. */
  top: number
  height: number
  col: number
  cols: number
}

type Slot = Pick<AgendaEvent, 'starts_at' | 'ends_at' | 'all_day'>

/** Les événements d’un jour : journées entières à part, les autres placés en colonnes quand ils se chevauchent. */
export function dayLayout<E extends Slot>(events: E[], day: string): { allDay: E[]; timed: Placed<E>[] } {
  const start = Date.parse(`${day}T00:00:00Z`)
  const end = start + DAY
  const allDay = events.filter((e) => e.all_day && e.starts_at.slice(0, 10) <= day && day <= e.ends_at.slice(0, 10))
  const timed = events
    .filter((e) => !e.all_day && Date.parse(e.starts_at) < end && Date.parse(e.ends_at) > start)
    .map((event) => {
      const s = Math.max(Date.parse(event.starts_at), start)
      const f = Math.min(Date.parse(event.ends_at), end)
      return { event, s, f, top: (s - start) / 6e4, height: (f - s) / 6e4, col: 0, cols: 1 }
    })
    .sort((a, b) => a.s - b.s || b.f - a.f)

  // Groupes d’événements qui se chevauchent ; dans chaque groupe, la première colonne libre.
  let group: typeof timed = []
  let groupEnd = -Infinity
  const close = () => {
    const cols = Math.max(1, ...group.map((g) => g.col + 1))
    for (const g of group) g.cols = cols
    group = []
  }
  for (const t of timed) {
    if (t.s >= groupEnd) {
      close()
      groupEnd = -Infinity
    }
    const taken = new Set(group.filter((g) => g.f > t.s).map((g) => g.col))
    while (taken.has(t.col)) t.col++
    group.push(t)
    groupEnd = Math.max(groupEnd, t.f)
  }
  close()
  return { allDay, timed: timed.map(({ event, top, height, col, cols }) => ({ event, top, height, col, cols })) }
}
