-- Lot 3 : rapports d'activité hebdomadaires et documents.

CREATE TABLE activity_reports (
    id              UUID PRIMARY KEY,
    user_id         UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- Lundi de la semaine couverte (heure d'Abidjan).
    week_start      DATE NOT NULL CHECK (extract(isodow FROM week_start) = 1),
    summary         TEXT NOT NULL DEFAULT '',
    next_steps      TEXT,
    blockers        TEXT,
    status          TEXT NOT NULL DEFAULT 'brouillon' CHECK (status IN ('brouillon', 'soumis', 'a_revoir', 'valide')),
    submitted_at    TIMESTAMPTZ,
    reviewed_by     UUID REFERENCES users (id) ON DELETE SET NULL,
    reviewed_at     TIMESTAMPTZ,
    review_comment  TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (user_id, week_start)
);
CREATE INDEX activity_reports_week_idx ON activity_reports (week_start, status);

CREATE TABLE documents (
    id            UUID PRIMARY KEY,
    title         TEXT NOT NULL,
    category      TEXT NOT NULL CHECK (category IN ('courrier_entrant', 'courrier_sortant', 'contrat', 'devis', 'facture',
                                                    'administratif', 'rh', 'technique', 'autre')),
    reference     TEXT,
    description   TEXT,
    doc_date      DATE,
    visibility    TEXT NOT NULL DEFAULT 'equipe' CHECK (visibility IN ('equipe', 'direction')),
    client_id     UUID REFERENCES clients (id) ON DELETE SET NULL,
    project_id    UUID REFERENCES projects (id) ON DELETE SET NULL,
    -- Fichier : nom d'origine, type déduit par le serveur, taille, empreinte.
    file_name     TEXT NOT NULL,
    mime          TEXT NOT NULL,
    size_bytes    BIGINT NOT NULL,
    sha256        TEXT NOT NULL,
    is_archived   BOOLEAN NOT NULL DEFAULT FALSE,
    uploaded_by   UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX documents_listing_idx ON documents (is_archived, created_at DESC);
CREATE INDEX documents_client_idx ON documents (client_id);
CREATE INDEX documents_project_idx ON documents (project_id);
