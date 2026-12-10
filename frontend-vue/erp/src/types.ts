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
  visibility: 'equipe' | 'direction'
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
}
