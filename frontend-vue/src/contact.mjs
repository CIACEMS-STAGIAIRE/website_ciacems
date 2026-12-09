export function createMailto(form, recipient, cc) {
 const subject = `CIACEMS — ${form.sujet || 'Nouvelle mission'}`
 const body = `Bonjour,\n\nJe souhaite échanger avec vous au sujet de mon projet.\n\nNom : ${form.nom}\nOrganisation : ${form.organisation || 'Non précisée'}\nEmail : ${form.email}\nNature : ${form.sujet}\nBudget indicatif : ${form.budget || 'À définir'}\n\nContexte :\n${form.message}\n\nCordialement,\n${form.nom}`
 const params = new URLSearchParams({ subject, body })
 if (cc) params.set('cc', cc)
 return `mailto:${recipient}?${params.toString()}`
}

export function serializeContactPayload(form) {
 return {
  nom: form.nom,
  organisation: form.organisation || '',
  email: form.email,
  sujet: form.sujet,
  budget: form.budget || '',
  message: form.message,
 }
}

export function parseContactError(body, status) {
 if (body && typeof body === 'object' && 'detail' in body) {
  const detail = body.detail
  if (typeof detail === 'string' && detail.trim()) return detail
  if (Array.isArray(detail)) {
   const messages = detail.map((item) => (item && typeof item === 'object' && 'msg' in item ? String(item.msg) : null)).filter(Boolean)
   if (messages.length) return messages.join(' ')
  }
 }
 if (status === 429) return 'Trop de demandes. Veuillez patienter une minute avant de réessayer.'
 if (status === 503) return 'Le service est temporairement indisponible. Réessayez plus tard ou contactez-nous par email.'
 if (status === 422) return 'Vérifiez les champs du formulaire.'
 return 'L’envoi n’a pas abouti.'
}
