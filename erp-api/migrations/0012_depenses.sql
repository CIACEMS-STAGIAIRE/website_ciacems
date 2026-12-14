-- Dépenses et caisse, lot 1: expense orders (OD) signed in the parapheur.

-- Initials printed in the OD number (2 to 4 capital letters), set by the administrator.
ALTER TABLE users ADD COLUMN initials TEXT CHECK (initials ~ '^[A-Z]{2,4}$');

CREATE TABLE expense_structures (
    id        UUID PRIMARY KEY,
    name      TEXT NOT NULL UNIQUE,
    active    BOOLEAN NOT NULL DEFAULT TRUE,
    position  INT NOT NULL
);
INSERT INTO expense_structures (id, name, position) VALUES
    (gen_random_uuid(), 'CIACEMS', 1), (gen_random_uuid(), 'CPDK', 2),
    (gen_random_uuid(), 'CPMT', 3), (gen_random_uuid(), 'Tingrela', 4);

CREATE TABLE expense_categories (
    id        UUID PRIMARY KEY,
    name      TEXT NOT NULL UNIQUE,
    active    BOOLEAN NOT NULL DEFAULT TRUE,
    position  INT NOT NULL
);
INSERT INTO expense_categories (id, name, position) VALUES
    (gen_random_uuid(), 'Loyer', 1), (gen_random_uuid(), 'Électricité et eau', 2),
    (gen_random_uuid(), 'Internet et téléphone', 3), (gen_random_uuid(), 'Salaires et primes', 4),
    (gen_random_uuid(), 'Impôts et taxes', 5), (gen_random_uuid(), 'Cotisations sociales (CNPS, CNAM)', 6),
    (gen_random_uuid(), 'Honoraires', 7), (gen_random_uuid(), 'Fournitures', 8),
    (gen_random_uuid(), 'Entretien et ménage', 9), (gen_random_uuid(), 'Transport', 10),
    (gen_random_uuid(), 'Autre', 11);

-- Last OD number given, per year: numbers follow each other without a hole.
CREATE TABLE expense_counters (
    year  INT PRIMARY KEY,
    n     INT NOT NULL
);

CREATE TABLE expense_orders (
    id                    UUID PRIMARY KEY,
    status                TEXT NOT NULL DEFAULT 'brouillon' CHECK (status IN ('brouillon', 'envoye', 'paye', 'annule')),
    -- AAAA/MM/NNN/CIACEMS/II, given on the first sending to the parapheur, never reused.
    number                TEXT UNIQUE,
    subject               TEXT NOT NULL,
    beneficiary           TEXT NOT NULL,
    payment_mode          TEXT NOT NULL CHECK (payment_mode IN ('especes', 'mobile_money', 'virement')),
    advanced_by           UUID REFERENCES users (id) ON DELETE SET NULL,
    urgent                BOOLEAN NOT NULL DEFAULT FALSE,
    numbered_on           DATE,
    signature_request_id  UUID REFERENCES signature_requests (id) ON DELETE SET NULL,
    cancel_reason         TEXT,
    cancelled_at          TIMESTAMPTZ,
    cancelled_by          UUID REFERENCES users (id) ON DELETE SET NULL,
    created_by            UUID REFERENCES users (id) ON DELETE SET NULL,
    updated_by            UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK ((status = 'brouillon') = (number IS NULL))
);
CREATE INDEX expense_orders_created_idx ON expense_orders (created_at DESC);
CREATE UNIQUE INDEX expense_orders_signature_idx ON expense_orders (signature_request_id);

CREATE TABLE expense_lines (
    id            UUID PRIMARY KEY,
    order_id      UUID NOT NULL REFERENCES expense_orders (id) ON DELETE CASCADE,
    position      INT NOT NULL,
    label         TEXT NOT NULL,
    structure_id  UUID NOT NULL REFERENCES expense_structures (id),
    category_id   UUID NOT NULL REFERENCES expense_categories (id),
    amount        BIGINT NOT NULL CHECK (amount > 0)
);
CREATE INDEX expense_lines_order_idx ON expense_lines (order_id, position);

-- Supporting documents: private to the module (never filed in Documents).
CREATE TABLE expense_attachments (
    id           UUID PRIMARY KEY,
    order_id     UUID NOT NULL REFERENCES expense_orders (id) ON DELETE CASCADE,
    file_name    TEXT NOT NULL,
    mime         TEXT NOT NULL,
    size_bytes   BIGINT NOT NULL,
    sha256       TEXT NOT NULL,
    uploaded_by  UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX expense_attachments_order_idx ON expense_attachments (order_id, created_at);
