import { parseContactError, serializeContactPayload } from '../contact.mjs'

export type ContactFormPayload = {
  nom: string
  organisation: string
  email: string
  sujet: string
  budget: string
  message: string
}

export interface ContactSubmitResult {
  message: string
  reference: string
}

export class ContactSubmitError extends Error {
  readonly status: number

  constructor(message: string, status: number) {
    super(message)
    this.name = 'ContactSubmitError'
    this.status = status
  }
}

const base = (import.meta.env.VITE_API_URL || '').replace(/\/+$/, '')

export function contactApiConfigured(): boolean {
  return base.length > 0
}

export { serializeContactPayload, parseContactError }

export async function submitContactMessage(
  form: ContactFormPayload,
  signal?: AbortSignal,
): Promise<ContactSubmitResult> {
  if (!base) throw new ContactSubmitError('API contact non configurée.', 0)

  const response = await fetch(`${base}/contact-messages`, {
    method: 'POST',
    credentials: 'omit',
    headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
    body: JSON.stringify(serializeContactPayload(form)),
    signal,
  })

  let body: unknown = null
  try {
    body = await response.json()
  } catch {
    /* réponse non JSON */
  }

  if (response.status === 202 && body && typeof body === 'object' && 'reference' in body) {
    return body as ContactSubmitResult
  }

  throw new ContactSubmitError(parseContactError(body, response.status), response.status)
}
