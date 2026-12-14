// La cloche : ce qui attend la personne (calculé par le serveur), et ce qui est « nouveau » pour elle.

export interface Notice {
  kind: string
  title: string
  detail?: string | null
  to?: string
  /** À faire (compte toujours) ; sinon une nouvelle. */
  action: boolean
  urgent?: boolean
  at: string | null
}

/** Une nouvelle arrivée depuis la dernière ouverture de la cloche. */
export function isNew(n: Pick<Notice, 'action' | 'at'>, seenAt: string | null): boolean {
  return !n.action && !!n.at && (!seenAt || Date.parse(n.at) > Date.parse(seenAt))
}

export function badge(items: Pick<Notice, 'action' | 'at'>[], seenAt: string | null): number {
  return items.filter((n) => n.action || isNew(n, seenAt)).length
}
