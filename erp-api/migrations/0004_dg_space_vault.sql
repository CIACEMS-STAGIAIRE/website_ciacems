-- Lot 4: personal space (shortcuts) and the personal vault of the direction.

-- Links to the applications a person uses every day (bank, taxes, webmail…).
CREATE TABLE shortcuts (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    label       TEXT NOT NULL,
    url         TEXT NOT NULL CHECK (url ~ '^https?://'),
    position    INT NOT NULL DEFAULT 0,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX shortcuts_user_idx ON shortcuts (user_id, position);

-- One vault per person. The data key that encrypts the items is never stored in clear:
-- it is wrapped (encrypted) once with a key derived from the vault passphrase and once
-- with a key derived from the recovery code. Both derivations also use the server's
-- VAULT_KEY, so a copy of the database alone is not enough to attack them.
CREATE TABLE vaults (
    user_id           UUID PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    pass_salt         BYTEA NOT NULL,
    pass_wrapped      BYTEA NOT NULL,
    recovery_salt     BYTEA NOT NULL,
    recovery_wrapped  BYTEA NOT NULL,
    -- Argon2id hash of the PIN, used to reopen the vault during a session.
    pin_hash          TEXT NOT NULL,
    failed_attempts   INT NOT NULL DEFAULT 0,
    lock_count        INT NOT NULL DEFAULT 0,
    locked_until      TIMESTAMPTZ,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Items are opaque: title, login, password, address and notes are all inside the ciphertext.
CREATE TABLE vault_items (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL REFERENCES vaults (user_id) ON DELETE CASCADE,
    -- nonce || ciphertext (XChaCha20-Poly1305).
    ciphertext  BYTEA NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX vault_items_user_idx ON vault_items (user_id);
