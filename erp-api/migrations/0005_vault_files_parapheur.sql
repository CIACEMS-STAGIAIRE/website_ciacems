-- Lot 5: files attached to vault items, and the signature book (parapheur).

-- Files kept in the vault. The file itself is encrypted on disk with the vault's data key
-- (chunks of 64 KiB, XChaCha20-Poly1305); its name, type, size and fingerprint are
-- encrypted too, in `meta`. Only the owner can read either.
CREATE TABLE vault_attachments (
    id            UUID PRIMARY KEY,
    user_id       UUID NOT NULL REFERENCES vaults (user_id) ON DELETE CASCADE,
    item_id       UUID NOT NULL REFERENCES vault_items (id) ON DELETE CASCADE,
    meta          BYTEA NOT NULL,
    -- Random part of the chunk nonces (19 bytes).
    header        BYTEA NOT NULL,
    stored_bytes  BIGINT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX vault_attachments_item_idx ON vault_attachments (item_id);
CREATE INDEX vault_attachments_user_idx ON vault_attachments (user_id);

-- Yearly numbering: P-2026-0001…
CREATE TABLE reference_counters (
    kind  TEXT NOT NULL,
    year  INT NOT NULL,
    n     INT NOT NULL,
    PRIMARY KEY (kind, year)
);

-- A document prepared by the office and submitted to the direction for signature.
CREATE TABLE signature_requests (
    id                UUID PRIMARY KEY,
    reference         TEXT NOT NULL UNIQUE,
    title             TEXT NOT NULL,
    note              TEXT,
    category          TEXT NOT NULL CHECK (category IN ('courrier_entrant', 'courrier_sortant', 'contrat', 'devis', 'facture',
                                                        'administratif', 'rh', 'technique', 'autre')),
    visibility        TEXT NOT NULL DEFAULT 'direction' CHECK (visibility IN ('equipe', 'direction')),
    client_id         UUID REFERENCES clients (id) ON DELETE SET NULL,
    project_id        UUID REFERENCES projects (id) ON DELETE SET NULL,
    signer_id         UUID NOT NULL REFERENCES users (id),
    requested_by      UUID REFERENCES users (id) ON DELETE SET NULL,
    status            TEXT NOT NULL DEFAULT 'en_attente' CHECK (status IN ('en_attente', 'signe', 'refuse', 'annule')),
    due_date          DATE,
    urgent            BOOLEAN NOT NULL DEFAULT FALSE,
    -- Current version of the PDF to sign.
    version           INT NOT NULL DEFAULT 1,
    file_name         TEXT NOT NULL,
    size_bytes        BIGINT NOT NULL,
    sha256            TEXT NOT NULL,
    pages             INT NOT NULL,
    -- Decision.
    decided_at        TIMESTAMPTZ,
    decision_comment  TEXT,
    signed_sha256     TEXT,
    signed_size       BIGINT,
    -- Copy filed in Documents once signed.
    document_id       UUID REFERENCES documents (id) ON DELETE SET NULL,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX signature_requests_signer_idx ON signature_requests (signer_id, status);
CREATE INDEX signature_requests_listing_idx ON signature_requests (status, created_at DESC);

-- Audit trail of each request: submitted, new version, signed, refused, cancelled.
CREATE TABLE signature_events (
    id          BIGSERIAL PRIMARY KEY,
    request_id  UUID NOT NULL REFERENCES signature_requests (id) ON DELETE CASCADE,
    actor_id    UUID REFERENCES users (id) ON DELETE SET NULL,
    action      TEXT NOT NULL CHECK (action IN ('soumis', 'nouvelle_version', 'signe', 'refuse', 'annule')),
    comment     TEXT,
    ip          TEXT NOT NULL,
    sha256      TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX signature_events_request_idx ON signature_events (request_id, created_at);
