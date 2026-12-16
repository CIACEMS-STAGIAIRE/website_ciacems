// Journal des actions : libellés français et nom lisible d'un appareil.

const LABELS: Record<string, string> = {
  // Connexions
  login_success: 'Connexion réussie',
  login_password_ok: 'Mot de passe correct, code envoyé',
  login_failed: 'Mot de passe erroné',
  login_failed_unknown: 'Connexion avec une adresse inconnue',
  login_blocked_locked: 'Connexion refusée (compte bloqué)',
  account_locked: 'Compte bloqué après plusieurs échecs',
  otp_failed: 'Code de connexion erroné',
  otp_resent: 'Code de connexion renvoyé',
  logout: 'Déconnexion',
  reset_requested: 'Réinitialisation du mot de passe demandée',
  reset_requested_unknown: 'Réinitialisation demandée pour une adresse inconnue',
  password_set: 'Mot de passe défini',
  password_changed: 'Mot de passe modifié',
  password_change_failed: 'Changement de mot de passe refusé',
  session_revoked: 'Session fermée',
  sessions_revoked_others: 'Autres sessions fermées',
  // Comptes
  user_created: 'Compte créé',
  user_deleted: 'Compte supprimé',
  user_disabled: 'Compte désactivé',
  user_enabled: 'Compte réactivé',
  user_unlocked: 'Compte débloqué',
  email_changed: 'Adresse e-mail modifiée',
  invite_resent: 'Invitation renvoyée',
  staff_updated: 'Fiche du personnel modifiée',
  delete_password_failed: 'Suppression refusée (mot de passe erroné)',
  remise_a_zero: 'Remise à zéro des données',
  // Coffre-fort
  vault_created: 'Coffre-fort créé',
  vault_opened: 'Coffre-fort ouvert',
  vault_locked: 'Coffre-fort verrouillé',
  vault_unlock_failed: 'Ouverture du coffre-fort refusée (phrase ou code erroné)',
  vault_pin_failed: 'Code du coffre-fort erroné',
  vault_pin_changed: 'Code du coffre-fort modifié',
  vault_passphrase_changed: 'Phrase de secours modifiée',
  vault_passphrase_failed: 'Phrase de secours erronée',
  vault_recovered: 'Coffre-fort récupéré',
  vault_recovery_failed: 'Récupération du coffre-fort refusée',
  vault_account_password_failed: 'Coffre-fort : mot de passe du compte erroné',
  vault_erased: 'Coffre-fort effacé',
  vault_item_added: 'Coffre-fort : élément ajouté',
  vault_item_changed: 'Coffre-fort : élément modifié',
  vault_item_deleted: 'Coffre-fort : élément supprimé',
  vault_reveal: 'Coffre-fort : secret affiché',
  vault_file_added: 'Coffre-fort : fichier ajouté',
  vault_file_deleted: 'Coffre-fort : fichier supprimé',
  vault_file_download: 'Coffre-fort : fichier téléchargé',
  // Parapheur
  signature_requested: 'Signature demandée',
  signature_new_version: 'Nouvelle version soumise à signature',
  signature_cancelled: 'Demande de signature annulée',
  signature_refused: 'Signature refusée',
  signature_password_failed: 'Signature refusée (mot de passe erroné)',
  document_signed: 'Document signé',
  // Documents
  document_uploaded: 'Document déposé',
  document_updated: 'Document modifié',
  document_archived: 'Document archivé',
  document_restored: 'Document restauré',
  document_deleted: 'Document supprimé',
  // Dépenses
  expense_created: 'Ordre de dépense créé',
  expense_deleted: 'Ordre de dépense supprimé',
  expense_sent: 'Ordre de dépense envoyé au parapheur',
  expense_resent: 'Ordre de dépense renvoyé au parapheur',
  expense_cancelled: 'Ordre de dépense annulé',
  expense_attachment_deleted: 'Pièce jointe de dépense supprimée',
  expense_settings_changed: 'Paramètres des dépenses modifiés',
  depense_piece_ouverte: 'Pièce jointe de dépense ouverte',
  // Ventes
  sale_issued: 'Document de vente émis',
  sale_deleted: 'Brouillon de vente supprimé',
  sale_status_changed: 'Statut d’un devis modifié',
  sale_invoiced: 'Devis transformé en facture',
  sale_credit_note: 'Avoir créé',
  sale_fne_set: 'Référence FNE modifiée',
  payment_added: 'Paiement enregistré',
  payment_deleted: 'Paiement retiré',
  billing_settings_changed: 'Paramètres de facturation modifiés',
  // Congés
  leave_accepted: 'Congé accepté',
  leave_refused: 'Congé refusé',
  leave_cancelled: 'Congé annulé',
  leave_balance_adjusted: 'Solde de congés ajusté',
  holiday_added: 'Jour férié ajouté',
  holiday_removed: 'Jour férié retiré',
  // Courriers, projets
  letter_deleted: 'Brouillon de courrier supprimé',
  letter_validated: 'Courrier validé',
  letter_to_parapheur: 'Courrier envoyé au parapheur',
  project_deleted: 'Projet supprimé',
  // Sauvegardes
  backup_succeeded: 'Sauvegarde réussie',
  backup_failed: 'Sauvegarde échouée',
  backup_stale: 'Alerte : aucune sauvegarde depuis 48 h',
  drive_connected: 'Google Drive connecté',
  drive_disconnected: 'Google Drive déconnecté',
}

export function eventLabel(kind: string): string {
  return LABELS[kind] ?? kind
}

/** Les types proposés dans le filtre, dans l'ordre de l'API (`journal::GROUPS`). */
export const groupLabels: Record<string, string> = {
  connexions: 'Connexions',
  comptes: 'Comptes',
  coffre: 'Coffre-fort',
  parapheur: 'Parapheur',
  documents: 'Documents',
  depenses: 'Dépenses',
  ventes: 'Ventes',
  conges: 'Congés',
  courriers: 'Courriers',
  projets: 'Projets',
  sauvegardes: 'Sauvegardes',
  autres: 'Autres',
}

/** « Chrome sur Windows » à partir de l'identité du navigateur. */
export function deviceLabel(ua: string | null | undefined): string {
  const s = ua ?? ''
  const browser = /Edg\//.test(s)
    ? 'Edge'
    : /OPR\//.test(s)
      ? 'Opera'
      : /Firefox\//.test(s)
        ? 'Firefox'
        : /Chrome\/|CriOS\//.test(s)
          ? 'Chrome'
          : /Safari\//.test(s)
            ? 'Safari'
            : /ciacems|tauri/i.test(s)
              ? 'Application CIACEMS'
              : ''
  const system = /Windows/.test(s)
    ? 'Windows'
    : /iPhone/.test(s)
      ? 'iPhone'
      : /iPad/.test(s)
        ? 'iPad'
        : /Android/.test(s)
          ? 'Android'
          : /Mac OS X|Macintosh/.test(s)
            ? 'macOS'
            : /Linux/.test(s)
              ? 'Linux'
              : ''
  if (browser && system) return `${browser} sur ${system}`
  return browser || system || 'Appareil inconnu'
}
