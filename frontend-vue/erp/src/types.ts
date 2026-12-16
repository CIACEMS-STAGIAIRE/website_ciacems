import type { Visibility } from './visibility'

// Formes renvoyées par erp-api pour les modules du lot 2.

export interface Project {
  id: string
  name: string
  description: string | null
  status: string
  client_id: string | null
  client_name: string | null
  manager_id: string | null
  manager_name: string | null
  start_date: string | null
  due_date: string | null
  task_count: number
  done_count: number
  overdue_count: number
}

export interface Task {
  id: string
  project_id: string
  parent_id: string | null
  title: string
  description: string | null
  status: string
  priority: string
  assignee_id: string | null
  assignee_name: string | null
  due_date: string | null
  overdue: boolean
}

export interface MyTask {
  id: string
  project_id: string
  project_name: string
  title: string
  status: string
  priority: string
  due_date: string | null
  overdue: boolean
}

export interface Person {
  id: string
  full_name: string
  role: string
  job_title: string | null
}

export interface Client {
  id: string
  name: string
  kind: string
  contact_name: string | null
  email: string | null
  phone: string | null
  city: string | null
  address: string | null
  notes: string | null
  tax_id: string | null
  is_archived: boolean
  project_count: number
  active_projects: number
}

export interface Report {
  id: string
  user_id: string
  full_name: string
  week_start: string
  summary: string
  next_steps: string | null
  blockers: string | null
  status: string
  submitted_at: string | null
  reviewer_name: string | null
  reviewed_at: string | null
  review_comment: string | null
}

export interface DoneTask {
  title: string
  project_name: string
  completed_at: string
}

export interface Doc {
  id: string
  title: string
  category: string
  reference: string | null
  description: string | null
  doc_date: string | null
  visibility: Visibility
  client_id: string | null
  client_name: string | null
  project_id: string | null
  project_name: string | null
  file_name: string
  mime: string
  size_bytes: number
  is_archived: boolean
  uploaded_by_name: string | null
  created_at: string
  /** Filed by the caller. */
  is_mine: boolean
  /** The caller may edit or archive it. */
  can_edit: boolean
  /** People chosen for a « personnes » document. */
  shared_with: { id: string; full_name: string }[]
}

export interface SignatureRequest {
  id: string
  reference: string
  title: string
  note: string | null
  category: string
  visibility: 'equipe' | 'direction'
  client_id: string | null
  client_name: string | null
  project_id: string | null
  project_name: string | null
  signer_id: string
  signer_name: string
  requested_by: string | null
  requester_name: string | null
  status: 'en_attente' | 'signe' | 'refuse' | 'annule'
  due_date: string | null
  urgent: boolean
  version: number
  file_name: string
  size_bytes: number
  sha256: string
  pages: number
  decided_at: string | null
  decision_comment: string | null
  signed_sha256: string | null
  signed_size: number | null
  document_id: string | null
  created_at: string
  updated_at: string
}

export interface SignatureEvent {
  action: 'soumis' | 'nouvelle_version' | 'signe' | 'refuse' | 'annule'
  actor_name: string | null
  comment: string | null
  ip: string
  sha256: string | null
  created_at: string
}

// ——— Lot 6 : congés ———

export interface LeaveRequest {
  id: string
  user_id: string
  user_name: string
  user_role: string
  kind: 'conge_paye' | 'permission' | 'maladie' | 'sans_solde'
  start_date: string
  start_pm: boolean
  end_date: string
  end_am: boolean
  days: number
  reason: string | null
  status: 'en_attente' | 'acceptee' | 'refusee' | 'annulee'
  decided_by: string | null
  decided_by_name: string | null
  decided_at: string | null
  decision_comment: string | null
  attachment_name: string | null
  attachment_size: number | null
  created_at: string
  /** Jours au-delà du solde (congé payé en attente, vu par qui décide). */
  over_balance?: number
}

export interface LeaveEvent {
  action: 'demande' | 'acceptee' | 'refusee' | 'annulee' | 'declaree'
  actor_name: string | null
  comment: string | null
  created_at: string
}

export interface LeaveBalance {
  accrued: number
  adjustments: number
  taken: number
  pending: number
  balance: number
  missing_start_date: boolean
}

export interface Holiday {
  day: string
  label: string
}
