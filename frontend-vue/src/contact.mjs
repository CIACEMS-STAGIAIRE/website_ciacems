export function createMailto(form, recipient) {
 const subject = `CIACEMS — ${form.sujet || 'Nouvelle mission'}`
 const body = `Bonjour,\n\nJe souhaite échanger avec vous au sujet de mon projet.\n\nNom : ${form.nom}\nOrganisation : ${form.organisation || 'Non précisée'}\nEmail : ${form.email}\nNature : ${form.sujet}\nBudget indicatif : ${form.budget || 'À définir'}\n\nContexte :\n${form.message}\n\nCordialement,\n${form.nom}`
 return `mailto:${recipient}?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(body)}`
}
