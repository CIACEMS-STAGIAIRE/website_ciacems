// Documents à partir des modèles CIACEMS : description des formulaires (miroir de
// erp-api/src/modules/letters/templates.rs) et calculs purs (testés dans tests/letters.test.mjs).
import type { IconName } from './components/Icon.vue'

export type Template = 'lettre' | 'attestation_travail' | 'attestation_stage' | 'ordre_mission'

export interface FieldSpec {
  key: string
  label: string
  type?: 'text' | 'textarea' | 'date' | 'select'
  options?: Record<string, string>
  required?: boolean
  placeholder?: string
  help?: string
  /** Pleine largeur dans le formulaire. */
  full?: boolean
  max?: number
}

export interface TemplateSpec {
  label: string
  icon: IconName
  text: string
  /** Choisir la personne dans le personnel pour pré-remplir. */
  person?: boolean
  fields: FieldSpec[]
}

export interface Letter {
  id: string
  template: Template
  status: 'brouillon' | 'valide'
  number: string | null
  title: string
  subject_user_id: string | null
  fields: Record<string, string>
  issue_date: string | null
  signature_request_id: string | null
  signature_status: string | null
  signature_reference: string | null
  created_by_name: string | null
  validated_by_name: string | null
  created_at: string
  updated_at: string
}

export interface StaffLite {
  id: string
  full_name: string
  job_title: string | null
  department: string | null
  contract: string | null
  start_date: string | null
  end_date: string | null
}

const civility: FieldSpec = { key: 'civility', label: 'Civilité', type: 'select', options: { '': '—', 'M.': 'M.', Mme: 'Mme' }, help: 'Accorde le texte (employé / employée).' }
const contracts = { '': '—', cdi: 'CDI', cdd: 'CDD', stage: 'Stage', consultant: 'Consultant' }

export const templates: Record<Template, TemplateSpec> = {
  lettre: {
    label: 'Lettre officielle',
    icon: 'mail',
    text: 'Courrier au nom de CIACEMS : référence, objet, destinataire, signature du gérant.',
    fields: [
      { key: 'recipient_name', label: 'Destinataire', required: true, placeholder: 'Monsieur le Directeur général', max: 200 },
      { key: 'recipient_org', label: 'Structure', placeholder: 'SODECI', max: 200 },
      { key: 'recipient_address', label: 'Adresse', placeholder: 'Plateau, Abidjan', max: 300 },
      { key: 'their_reference', label: 'Votre référence (V/Réf.)', placeholder: 'Si le courrier répond à une lettre', max: 100 },
      { key: 'subject', label: 'Objet', required: true, full: true, max: 200 },
      { key: 'salutation', label: 'Appel', placeholder: 'Madame, Monsieur,', help: 'Par défaut : « Madame, Monsieur, ».', max: 120 },
      { key: 'body', label: 'Texte de la lettre', type: 'textarea', required: true, full: true, help: 'Une ligne vide sépare deux paragraphes.', max: 8000 },
      { key: 'closing', label: 'Formule de politesse', type: 'textarea', full: true, help: 'Par défaut : « Nous vous prions d’agréer, … l’expression de nos salutations distinguées. »', max: 500 },
      { key: 'attachments', label: 'Pièces jointes (P.J.)', max: 300 },
      { key: 'copies', label: 'Ampliations', max: 300 },
    ],
  },
  attestation_travail: {
    label: 'Attestation de travail',
    icon: 'user',
    text: 'Pour un membre du personnel : fonction, service, contrat et dates, depuis sa fiche.',
    person: true,
    fields: [
      civility,
      { key: 'person_name', label: 'Nom et prénoms', required: true, max: 160 },
      { key: 'job_title', label: 'Fonction', required: true, max: 160 },
      { key: 'department', label: 'Service', max: 120 },
      { key: 'contract', label: 'Contrat', type: 'select', options: contracts },
      { key: 'start_date', label: 'Entré(e) le', type: 'date', required: true },
      { key: 'end_date', label: 'Sorti(e) le', type: 'date', help: 'Vide : toujours en poste (« depuis le … »).' },
      { key: 'purpose', label: 'Mention finale', type: 'textarea', full: true, help: 'Par défaut : « … pour servir et valoir ce que de droit. »', max: 500 },
    ],
  },
  attestation_stage: {
    label: 'Attestation de stage',
    icon: 'note',
    text: 'Pour un stagiaire : établissement, période, travaux réalisés et appréciation.',
    person: true,
    fields: [
      civility,
      { key: 'person_name', label: 'Nom et prénoms', required: true, max: 160 },
      { key: 'school', label: 'Établissement', placeholder: 'INP-HB, ESATIC…', max: 200 },
      { key: 'study_level', label: 'Niveau d’études', placeholder: 'Étudiant(e) en Licence 3 Réseaux', max: 160 },
      { key: 'department', label: 'Service d’accueil', max: 120 },
      { key: 'start_date', label: 'Du', type: 'date', required: true },
      { key: 'end_date', label: 'Au', type: 'date', required: true },
      { key: 'missions', label: 'Travaux réalisés', type: 'textarea', full: true, max: 2000 },
      { key: 'appreciation', label: 'Appréciation', type: 'textarea', full: true, placeholder: 'Stagiaire rigoureux(se), ponctuel(le)…', max: 1000 },
      { key: 'purpose', label: 'Mention finale', type: 'textarea', full: true, help: 'Par défaut : « … pour servir et valoir ce que de droit. »', max: 500 },
    ],
  },
  ordre_mission: {
    label: 'Ordre de mission',
    icon: 'briefcase',
    text: 'Déplacement d’un agent : destination, objet, dates, transport, cases de visa.',
    person: true,
    fields: [
      { key: 'person_name', label: 'Nom et prénoms', required: true, max: 160 },
      { key: 'job_title', label: 'Fonction', max: 160 },
      { key: 'destination', label: 'Destination', required: true, placeholder: 'Yamoussoukro', max: 200 },
      { key: 'transport', label: 'Moyen de transport', placeholder: 'Véhicule de service', max: 160 },
      { key: 'purpose', label: 'Objet de la mission', type: 'textarea', required: true, full: true, max: 1000 },
      { key: 'departure_date', label: 'Départ le', type: 'date', required: true },
      { key: 'return_date', label: 'Retour le', type: 'date', required: true },
      { key: 'companions', label: 'Accompagné(e) de', full: true, max: 300 },
      { key: 'costs', label: 'Prise en charge des frais', type: 'textarea', full: true, help: 'Par défaut : frais de transport, d’hébergement et de restauration à la charge de CIACEMS.', max: 500 },
    ],
  },
}

/** Lieu et signataire, communs à tous les modèles. */
export const commonFields: FieldSpec[] = [
  { key: 'place', label: 'Fait à', placeholder: 'Abidjan', max: 60 },
  { key: 'signatory_name', label: 'Signataire', help: 'Par défaut : le gérant (paramètres de facturation).', max: 120 },
  { key: 'signatory_title', label: 'Qualité du signataire', max: 160 },
]

/** Ce que la fiche du personnel apporte à chaque modèle. */
export function prefill(template: Template, s: StaffLite): Record<string, string> {
  const pick: Record<Template, (keyof StaffLite)[]> = {
    lettre: [],
    attestation_travail: ['job_title', 'department', 'contract', 'start_date', 'end_date'],
    attestation_stage: ['department', 'start_date', 'end_date'],
    ordre_mission: ['job_title'],
  }
  const out: Record<string, string> = { person_name: s.full_name }
  for (const k of pick[template]) {
    const v = s[k]
    if (v) out[k] = v
  }
  return out
}

export function missing(template: Template, fields: Record<string, string>): string[] {
  return templates[template].fields.filter((f) => f.required && !fields[f.key]?.trim()).map((f) => f.label)
}

export const letterStatus: Record<string, [string, string]> = {
  brouillon: ['Brouillon', 'off'],
  valide: ['Validé', 'ok'],
}
