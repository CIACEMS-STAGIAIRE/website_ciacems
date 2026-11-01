export function createMailto(form, recipient, cc) {
 const subject = `CIACEMS — ${form.sujet || 'Nouvelle mission'}`
 const body = `Bonjour,\n\nJe souhaite échanger avec vous au sujet de mon projet.\n\nNom : ${form.nom}\nOrganisation : ${form.organisation || 'Non précisée'}\nEmail : ${form.email}\nNature : ${form.sujet}\nBudget indicatif : ${form.budget || 'À définir'}\n\nContexte :\n${form.message}\n\nCordialement,\n${form.nom}`
 const params = new URLSearchParams({ subject, body })
 if (cc) params.set('cc', cc)
 return `mailto:${recipient}?${params.toString()}`
}
