export function greeting(fullName: string): string {
  const part = new Intl.DateTimeFormat('fr-FR', { timeZone: 'Africa/Abidjan', hour: 'numeric', hourCycle: 'h23' })
    .formatToParts(new Date())
    .find((p) => p.type === 'hour')
  const h = Number(part?.value ?? 12)
  const first = fullName.split(/\s+/)[0] ?? ''
  return `${h >= 18 || h < 4 ? 'Bonsoir' : 'Bonjour'} ${first}`
}
