function abidjanHour(): number {
  const part = new Intl.DateTimeFormat('fr-FR', { timeZone: 'Africa/Abidjan', hour: 'numeric', hourCycle: 'h23' })
    .formatToParts(new Date())
    .find((p) => p.type === 'hour')
  return Number(part?.value ?? 12)
}

export function greeting(fullName: string): string {
  const h = abidjanHour()
  const first = fullName.split(/\s+/)[0] ?? ''
  return `${h >= 18 || h < 4 ? 'Bonsoir' : 'Bonjour'}, ${first} !`
}

export function today(): string {
  return new Date().toLocaleDateString('fr-FR', { timeZone: 'Africa/Abidjan', weekday: 'long', day: 'numeric', month: 'long' })
}
