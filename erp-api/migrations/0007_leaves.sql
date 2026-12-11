-- Lot 6 : congés et absences.
-- Jours en dixièmes côté code ; ici NUMERIC(4,1) (demi-journées).

CREATE TABLE leave_requests (
    id                UUID PRIMARY KEY,
    user_id           UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    kind              TEXT NOT NULL CHECK (kind IN ('conge_paye', 'permission', 'maladie', 'sans_solde')),
    start_date        DATE NOT NULL,
    start_pm          BOOLEAN NOT NULL DEFAULT FALSE,
    end_date          DATE NOT NULL,
    end_am            BOOLEAN NOT NULL DEFAULT FALSE,
    days              NUMERIC(4, 1) NOT NULL CHECK (days > 0),
    reason            TEXT,
    status            TEXT NOT NULL DEFAULT 'en_attente' CHECK (status IN ('en_attente', 'acceptee', 'refusee', 'annulee')),
    decided_by        UUID REFERENCES users (id) ON DELETE SET NULL,
    decided_at        TIMESTAMPTZ,
    decision_comment  TEXT,
    attachment_name   TEXT,
    attachment_mime   TEXT,
    attachment_size   BIGINT,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (end_date >= start_date)
);
CREATE INDEX leave_requests_user_idx ON leave_requests (user_id, start_date);
CREATE INDEX leave_requests_open_idx ON leave_requests (start_date, end_date) WHERE status IN ('en_attente', 'acceptee');

CREATE TABLE leave_events (
    id          BIGSERIAL PRIMARY KEY,
    request_id  UUID NOT NULL REFERENCES leave_requests (id) ON DELETE CASCADE,
    actor_id    UUID REFERENCES users (id) ON DELETE SET NULL,
    action      TEXT NOT NULL CHECK (action IN ('demande', 'acceptee', 'refusee', 'annulee', 'declaree')),
    comment     TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX leave_events_request_idx ON leave_events (request_id, id);

-- Jours ajoutés ou retirés à la main (solde d'ouverture, ancienneté, correction).
CREATE TABLE leave_adjustments (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    days        NUMERIC(4, 1) NOT NULL CHECK (days <> 0),
    reason      TEXT NOT NULL,
    created_by  UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX leave_adjustments_user_idx ON leave_adjustments (user_id);

-- Jours fériés (Côte d'Ivoire). Les fêtes musulmanes, à date variable, sont ajoutées par l'administrateur.
CREATE TABLE public_holidays (
    day    DATE PRIMARY KEY,
    label  TEXT NOT NULL
);
INSERT INTO public_holidays (day, label) VALUES
    ('2026-01-01', 'Jour de l''an'),
    ('2026-04-06', 'Lundi de Pâques'),
    ('2026-05-01', 'Fête du travail'),
    ('2026-05-14', 'Ascension'),
    ('2026-05-25', 'Lundi de Pentecôte'),
    ('2026-08-07', 'Fête de l''indépendance'),
    ('2026-08-15', 'Assomption'),
    ('2026-11-01', 'Toussaint'),
    ('2026-11-15', 'Journée nationale de la paix'),
    ('2026-12-25', 'Noël'),
    ('2027-01-01', 'Jour de l''an'),
    ('2027-03-29', 'Lundi de Pâques'),
    ('2027-05-01', 'Fête du travail'),
    ('2027-05-06', 'Ascension'),
    ('2027-05-17', 'Lundi de Pentecôte'),
    ('2027-08-07', 'Fête de l''indépendance'),
    ('2027-08-15', 'Assomption'),
    ('2027-11-01', 'Toussaint'),
    ('2027-11-15', 'Journée nationale de la paix'),
    ('2027-12-25', 'Noël');
