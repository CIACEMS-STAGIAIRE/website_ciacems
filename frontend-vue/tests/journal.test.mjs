import test from 'node:test'
import assert from 'node:assert/strict'
import { deviceLabel, eventLabel, groupLabels } from '../erp/src/journal.ts'

const CHROME_WIN = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36'
const EDGE_WIN = CHROME_WIN + ' Edg/131.0.0.0'
const SAFARI_IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1'
const FIREFOX_LINUX = 'Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0'
const CHROME_ANDROID = 'Mozilla/5.0 (Linux; Android 14; SM-A546B) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36'

test('the device is named from the browser identity', () => {
  assert.equal(deviceLabel(CHROME_WIN), 'Chrome sur Windows')
  assert.equal(deviceLabel(EDGE_WIN), 'Edge sur Windows')
  assert.equal(deviceLabel(SAFARI_IPHONE), 'Safari sur iPhone')
  assert.equal(deviceLabel(FIREFOX_LINUX), 'Firefox sur Linux')
  assert.equal(deviceLabel(CHROME_ANDROID), 'Chrome sur Android')
  assert.equal(deviceLabel(''), 'Appareil inconnu')
})

test('actions read in French, unknown ones stay as they are', () => {
  assert.equal(eventLabel('login_success'), 'Connexion réussie')
  assert.equal(eventLabel('document_deleted'), 'Document supprimé')
  assert.equal(eventLabel('quelque_chose'), 'quelque_chose')
})

const KINDS = `account_locked delete_password_failed document_signed email_changed invite_resent login_blocked_locked
login_failed login_failed_unknown login_password_ok login_success logout otp_failed otp_resent password_change_failed
password_changed password_set remise_a_zero reset_requested reset_requested_unknown signature_password_failed
user_created user_deleted user_disabled user_enabled user_unlocked vault_account_password_failed vault_created
vault_erased vault_file_added vault_file_deleted vault_file_download vault_item_added vault_item_changed
vault_item_deleted vault_locked vault_opened vault_passphrase_changed vault_pin_changed vault_pin_failed
vault_recovered vault_reveal vault_unlock_failed vault_passphrase_failed vault_recovery_failed depense_piece_ouverte
session_revoked sessions_revoked_others staff_updated document_uploaded document_updated document_archived
document_restored document_deleted signature_requested signature_new_version signature_cancelled signature_refused
letter_deleted letter_validated letter_to_parapheur project_deleted expense_created expense_deleted expense_sent
expense_resent expense_cancelled expense_attachment_deleted expense_settings_changed sale_deleted sale_issued
sale_status_changed sale_invoiced sale_credit_note payment_added payment_deleted sale_fne_set billing_settings_changed
leave_accepted leave_refused leave_cancelled leave_balance_adjusted holiday_added holiday_removed`.split(/\s+/)

test('every recorded action has a French label', () => {
  for (const k of KINDS) assert.notEqual(eventLabel(k), k, k)
})

test('each filter group has a name', () => {
  for (const g of ['connexions', 'comptes', 'coffre', 'parapheur', 'documents', 'depenses', 'ventes', 'conges', 'courriers', 'projets', 'autres']) {
    assert.ok(groupLabels[g], g)
  }
})

test('a failed unlock with the passphrase is not mistaken for a wrong PIN', () => {
  assert.notEqual(eventLabel('vault_unlock_failed'), eventLabel('vault_pin_failed'))
  assert.match(eventLabel('vault_unlock_failed'), /phrase/)
})
