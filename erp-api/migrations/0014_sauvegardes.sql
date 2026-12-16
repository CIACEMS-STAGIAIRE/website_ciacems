-- Nightly backups to the office Google Drive.

-- The one Drive account the backups go to. The refresh token is sealed with the
-- server key (VAULT_KEY); it never leaves the server in clear.
CREATE TABLE drive_connection (
    id              SMALLINT PRIMARY KEY CHECK (id = 1),
    account_email   TEXT NOT NULL,
    refresh_sealed  BYTEA NOT NULL,
    folder_id       TEXT,
    connected_by    UUID REFERENCES users (id) ON DELETE SET NULL,
    connected_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- Day of the last "no backup for 48 h" alert: at most one a day.
    stale_alert_on  DATE
);

-- Pending "Connect Google Drive" requests: single use, tied to the session, 10 minutes.
CREATE TABLE drive_oauth_states (
    state       TEXT PRIMARY KEY,
    session_id  UUID NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE backups (
    id             UUID PRIMARY KEY,
    trigger        TEXT NOT NULL CHECK (trigger IN ('nuit', 'manuel')),
    status         TEXT NOT NULL CHECK (status IN ('en_cours', 'reussie', 'echouee')),
    started_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at    TIMESTAMPTZ,
    size_bytes     BIGINT,
    file_name      TEXT,
    drive_file_id  TEXT,
    error          TEXT,
    deleted_at     TIMESTAMPTZ,
    started_by     UUID REFERENCES users (id) ON DELETE SET NULL
);

-- Never two backups at once.
CREATE UNIQUE INDEX backups_one_running ON backups ((true)) WHERE status = 'en_cours';
CREATE INDEX backups_started_idx ON backups (started_at DESC);
