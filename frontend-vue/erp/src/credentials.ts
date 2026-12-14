// Gestionnaire de mots de passe du navigateur (Chrome, Edge…) : une fois le mot de passe accepté
// par le serveur, on propose explicitement de l'enregistrer, sans dépendre des heuristiques du
// navigateur (une application d'une seule page ne recharge pas la page après la connexion).
// Firefox et Safari n'ont pas cette API : ils s'appuient sur les attributs autocomplete des champs.

// Absent des types DOM de TypeScript utilisés ici (API propre aux navigateurs Chromium).
declare class PasswordCredential extends Credential {
  constructor(data: { id: string; password: string; name?: string })
}

export async function rememberPassword(email: string, password: string, name?: string): Promise<void> {
  if (!('PasswordCredential' in window) || !navigator.credentials?.store) return
  try {
    await navigator.credentials.store(new PasswordCredential({ id: email, password, name: name || email }))
  } catch {
    // L'utilisateur a refusé, ou le navigateur ne le permet pas ici : rien à faire.
  }
}
