-- Lot 7: documents produced from CIACEMS templates (letters, certificates, mission orders).
CREATE TABLE letters (
    id                    UUID PRIMARY KEY,
    template              TEXT NOT NULL CHECK (template IN ('lettre', 'attestation_travail', 'attestation_stage', 'ordre_mission')),
    status                TEXT NOT NULL DEFAULT 'brouillon' CHECK (status IN ('brouillon', 'valide')),
    -- 001/2027/CIACEMS/DG, …/DG/ATT, …/DG/OM: given on validation, never reused.
    number                TEXT UNIQUE,
    title                 TEXT NOT NULL,
    -- The person concerned (certificates, mission orders), when picked from the staff.
    subject_user_id       UUID REFERENCES users (id) ON DELETE SET NULL,
    -- The template's fields, as a JSON object of strings.
    fields                TEXT NOT NULL,
    issue_date            DATE,
    -- The company as printed on the day of validation.
    company_snapshot      TEXT,
    signature_request_id  UUID REFERENCES signature_requests (id) ON DELETE SET NULL,
    created_by            UUID REFERENCES users (id) ON DELETE SET NULL,
    updated_by            UUID REFERENCES users (id) ON DELETE SET NULL,
    validated_by          UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    validated_at          TIMESTAMPTZ,
    CHECK ((status = 'valide') = (number IS NOT NULL))
);
CREATE INDEX letters_created_idx ON letters (created_at DESC);

CREATE TABLE letter_counters (
    series  TEXT NOT NULL,
    year    INT NOT NULL,
    n       INT NOT NULL,
    PRIMARY KEY (series, year)
);
