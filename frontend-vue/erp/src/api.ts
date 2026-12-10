// Client de l'API erp-api. Même origine (/api) : les cookies de session sont
// HttpOnly, le JavaScript ne voit jamais de jeton.

export type Role = 'admin' | 'direction' | 'assistante' | 'employe' | 'stagiaire'

export interface User {
  id: string
  email: string
  full_name: string
  role: Role
}

export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
    public retryAfter?: number,
  ) {
    super(message)
  }
}

export async function api<T = unknown>(path: string, options: { method?: string; body?: unknown } = {}): Promise<T> {
  let res: Response
  try {
    res = await fetch(`/api${path}`, {
      method: options.method ?? (options.body === undefined ? 'GET' : 'POST'),
      credentials: 'same-origin',
      headers: options.body === undefined ? {} : { 'Content-Type': 'application/json' },
      body: options.body === undefined ? undefined : JSON.stringify(options.body),
    })
  } catch {
    throw new ApiError(0, 'Le serveur ne répond pas. Vérifiez votre connexion puis réessayez.')
  }
  const text = await res.text()
  const data = text ? JSON.parse(text) : null
  if (!res.ok) {
    const retry = Number(res.headers.get('Retry-After')) || undefined
    throw new ApiError(res.status, data?.error ?? 'Une erreur est survenue.', retry)
  }
  return data as T
}

export const roleLabels: Record<Role, string> = {
  admin: 'Administrateur',
  direction: 'Direction générale',
  assistante: 'Assistante de direction',
  employe: 'Employé',
  stagiaire: 'Stagiaire',
}
