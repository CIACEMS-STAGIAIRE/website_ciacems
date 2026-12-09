export type ContactFormFields = { nom: string; organisation: string; email: string; sujet: string; budget: string; message: string }

export function createMailto(form: ContactFormFields, recipient: string, cc?: string): string
export function serializeContactPayload(form: ContactFormFields): Record<string, string>
export function parseContactError(body: unknown, status: number): string
