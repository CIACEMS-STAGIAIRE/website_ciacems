-- Comptes, sessions et sécurité de l'authentification de l'ERP interne.
-- Aucun compte n'est créé par inscription : seul un administrateur en crée.

CREATE TABLE users (
    id               UUID PRIMARY KEY,
    email            TEXT NOT NULL,
    full_name        TEXT NOT NULL,
    role             TEXT NOT NULL CHECK (role IN ('admin', 'direction', 'assistante', 'employe', 'stagiaire')),
    -- NULL tant que la personne n'a pas choisi son mot de passe (invitation en attente).
    password_hash    TEXT,
    is_active        BOOLEAN NOT NULL DEFAULT TRUE,
    -- Verrouillage progressif du compte après des échecs répétés.
    failed_logins    INTEGER NOT NULL DEFAULT 0,
    lock_level       INTEGER NOT NULL DEFAULT 0,
    locked_until     TIMESTAMPTZ,
    password_changed_at TIMESTAMPTZ,
    last_login_at    TIMESTAMPTZ,
    created_by       UUID REFERENCES users (id),
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX users_email_key ON users (lower(email));

-- Sessions : seul le SHA-256 du jeton est stocké, jamais le jeton lui-même.
CREATE TABLE sessions (
    id            UUID PRIMARY KEY,
    user_id       UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash    BYTEA NOT NULL UNIQUE,
    ip            TEXT NOT NULL,
    user_agent    TEXT NOT NULL DEFAULT '',
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at    TIMESTAMPTZ NOT NULL,
    revoked_at    TIMESTAMPTZ
);
CREATE INDEX sessions_user_idx ON sessions (user_id);

-- Défi de connexion en deux étapes : mot de passe validé, code à usage unique envoyé par email.
CREATE TABLE login_challenges (
    id            UUID PRIMARY KEY,
    user_id       UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash    BYTEA NOT NULL UNIQUE,
    code_hash     BYTEA NOT NULL,
    attempts      INTEGER NOT NULL DEFAULT 0,
    resends       INTEGER NOT NULL DEFAULT 0,
    last_sent_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    ip            TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at    TIMESTAMPTZ NOT NULL,
    consumed_at   TIMESTAMPTZ
);
CREATE INDEX login_challenges_user_idx ON login_challenges (user_id);

-- Liens envoyés par email : invitation (premier mot de passe) et réinitialisation.
CREATE TABLE password_tokens (
    id            UUID PRIMARY KEY,
    user_id       UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    purpose       TEXT NOT NULL CHECK (purpose IN ('invite', 'reset')),
    token_hash    BYTEA NOT NULL UNIQUE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at    TIMESTAMPTZ NOT NULL,
    used_at       TIMESTAMPTZ
);
CREATE INDEX password_tokens_user_idx ON password_tokens (user_id);

-- Journal des tentatives, servant aux limites de débit par IP et par compte.
CREATE TABLE rate_events (
    bucket      TEXT NOT NULL,
    subject     TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX rate_events_lookup_idx ON rate_events (bucket, subject, created_at);

-- Journal d'audit de la sécurité (connexions, échecs, verrouillages, mots de passe).
CREATE TABLE auth_events (
    id          BIGSERIAL PRIMARY KEY,
    user_id     UUID REFERENCES users (id) ON DELETE SET NULL,
    email       TEXT,
    kind        TEXT NOT NULL,
    ip          TEXT NOT NULL,
    user_agent  TEXT NOT NULL DEFAULT '',
    detail      TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX auth_events_user_idx ON auth_events (user_id, created_at DESC);
