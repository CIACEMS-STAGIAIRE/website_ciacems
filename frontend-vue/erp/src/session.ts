import { ref } from 'vue'
import { api, ApiError, type Role, type User } from './api'

export const currentUser = ref<User | null>(null)
let loaded = false

/** Asks the API who is signed in (once, then on demand). */
export async function loadUser(force = false): Promise<User | null> {
  if (loaded && !force) return currentUser.value
  try {
    const r = await api<{ user: User }>('/auth/me')
    currentUser.value = r.user
  } catch (e) {
    if (!(e instanceof ApiError) || e.status !== 401) throw e
    currentUser.value = null
  }
  loaded = true
  return currentUser.value
}

export function setUser(user: User | null) {
  currentUser.value = user
  loaded = true
}

export async function signOut() {
  try {
    await api('/auth/logout', { method: 'POST' })
  } finally {
    setUser(null)
  }
}

/** Each role lands in its own workspace. */
export function homeFor(role: Role): string {
  switch (role) {
    case 'admin':
    case 'direction':
      return '/direction'
    case 'assistante':
      return '/bureau'
    default:
      return '/mon-espace'
  }
}
