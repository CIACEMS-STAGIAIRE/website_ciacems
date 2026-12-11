// Position de l'appareil pour le pointage (le serveur refait le calcul de distance).

export interface Position {
  lat: number
  lon: number
  accuracy: number
}

export type PositionResult = { ok: Position } | { error: 'refusee' | 'indisponible' | 'delai' | 'non_supportee' }

export function currentPosition(): Promise<PositionResult> {
  if (!('geolocation' in navigator)) return Promise.resolve({ error: 'non_supportee' })
  return new Promise((resolve) => {
    navigator.geolocation.getCurrentPosition(
      (p) => resolve({ ok: { lat: p.coords.latitude, lon: p.coords.longitude, accuracy: p.coords.accuracy } }),
      (e) => resolve({ error: e.code === e.PERMISSION_DENIED ? 'refusee' : e.code === e.TIMEOUT ? 'delai' : 'indisponible' }),
      { enableHighAccuracy: true, timeout: 15000, maximumAge: 0 },
    )
  })
}

export const positionHelp: Record<'refusee' | 'indisponible' | 'delai' | 'non_supportee', string> = {
  refusee:
    'La localisation est bloquée pour ce site. Autorisez-la dans les réglages du navigateur (icône à gauche de l’adresse), puis réessayez — ou connectez-vous au Wi-Fi du cabinet.',
  indisponible: 'Position indisponible. Activez la localisation de l’appareil, ou connectez-vous au Wi-Fi du cabinet.',
  delai: 'La position met trop de temps à arriver. Réessayez près d’une fenêtre, ou connectez-vous au Wi-Fi du cabinet.',
  non_supportee: 'Ce navigateur ne donne pas la position. Connectez-vous au Wi-Fi du cabinet pour pointer.',
}
