-- Lot 2 : clients, projets et tâches, fiche du personnel, pointages.

-- Fiche du personnel : complète le compte (chaque membre du personnel a un compte).
ALTER TABLE users
    ADD COLUMN job_title   TEXT,
    ADD COLUMN department  TEXT,
    ADD COLUMN phone       TEXT,
    ADD COLUMN contract    TEXT CHECK (contract IN ('cdi', 'cdd', 'stage', 'consultant')),
    ADD COLUMN start_date  DATE,
    ADD COLUMN end_date    DATE;

CREATE TABLE clients (
    id            UUID PRIMARY KEY,
    name          TEXT NOT NULL,
    kind          TEXT NOT NULL DEFAULT 'entreprise' CHECK (kind IN ('entreprise', 'administration', 'ong', 'particulier')),
    contact_name  TEXT,
    email         TEXT,
    phone         TEXT,
    city          TEXT,
    address       TEXT,
    notes         TEXT,
    is_archived   BOOLEAN NOT NULL DEFAULT FALSE,
    created_by    UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX clients_name_key ON clients (lower(name));

CREATE TABLE projects (
    id           UUID PRIMARY KEY,
    name         TEXT NOT NULL,
    client_id    UUID REFERENCES clients (id) ON DELETE SET NULL,
    description  TEXT,
    status       TEXT NOT NULL DEFAULT 'en_cours' CHECK (status IN ('prospect', 'en_cours', 'en_pause', 'termine', 'annule')),
    start_date   DATE,
    due_date     DATE,
    manager_id   UUID REFERENCES users (id) ON DELETE SET NULL,
    created_by   UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX projects_client_idx ON projects (client_id);

-- Une tâche peut être décomposée en sous-tâches (parent_id).
CREATE TABLE tasks (
    id            UUID PRIMARY KEY,
    project_id    UUID NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    parent_id     UUID REFERENCES tasks (id) ON DELETE CASCADE,
    title         TEXT NOT NULL,
    description   TEXT,
    status        TEXT NOT NULL DEFAULT 'a_faire' CHECK (status IN ('a_faire', 'en_cours', 'en_revue', 'termine')),
    priority      TEXT NOT NULL DEFAULT 'normale' CHECK (priority IN ('basse', 'normale', 'haute', 'urgente')),
    assignee_id   UUID REFERENCES users (id) ON DELETE SET NULL,
    due_date      DATE,
    completed_at  TIMESTAMPTZ,
    created_by    UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX tasks_project_idx ON tasks (project_id);
CREATE INDEX tasks_assignee_idx ON tasks (assignee_id) WHERE status <> 'termine';

-- Pointage : une ligne par personne et par jour (heure d'Abidjan = UTC).
CREATE TABLE attendance (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    day         DATE NOT NULL,
    check_in    TIMESTAMPTZ NOT NULL,
    check_out   TIMESTAMPTZ,
    ip_in       TEXT NOT NULL,
    ip_out      TEXT,
    note        TEXT,
    UNIQUE (user_id, day)
);
CREATE INDEX attendance_day_idx ON attendance (day);
