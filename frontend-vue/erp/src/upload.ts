import { ApiError } from './api'

/** Envoi d'un formulaire avec fichier : XMLHttpRequest plutôt que fetch, pour la barre de progression. */
export function uploadForm<T = unknown>(path: string, data: FormData, onProgress?: (percent: number) => void): Promise<T> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest()
    xhr.open('POST', `/api${path}`)
    xhr.withCredentials = true
    xhr.upload.onprogress = (e) => {
      if (e.lengthComputable) onProgress?.(Math.round((e.loaded / e.total) * 100))
    }
    xhr.onload = () => {
      let body: { error?: string } | null = null
      try {
        body = xhr.responseText ? JSON.parse(xhr.responseText) : null
      } catch {
        body = null
      }
      if (xhr.status >= 200 && xhr.status < 300) return resolve(body as T)
      const msg = body?.error ?? (xhr.status === 413 ? 'Fichier trop lourd.' : 'L’envoi a échoué.')
      reject(new ApiError(xhr.status, msg))
    }
    xhr.onerror = () => reject(new ApiError(0, 'Le serveur ne répond pas. Vérifiez votre connexion puis réessayez.'))
    xhr.send(data)
  })
}
