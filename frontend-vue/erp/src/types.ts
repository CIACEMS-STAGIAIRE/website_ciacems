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
