-- Lot 7: the DG's agenda, kept by the DG and the assistant.

CREATE TABLE agenda_events (
    id          UUID PRIMARY KEY,
    title       TEXT NOT NULL,
    kind        TEXT NOT NULL DEFAULT 'rendez_vous' CHECK (kind IN ('rendez_vous', 'reunion', 'deplacement', 'autre')),
    starts_at   TIMESTAMPTZ NOT NULL,
    ends_at     TIMESTAMPTZ NOT NULL,
    -- Whole days: from midnight to midnight (Abidjan is UTC all year).
    all_day     BOOLEAN NOT NULL DEFAULT FALSE,
    location    TEXT,
    attendees   TEXT,
    notes       TEXT,
    -- Seen in detail by the direction only; the assistant sees a busy slot.
    private     BOOLEAN NOT NULL DEFAULT FALSE,
    created_by  UUID REFERENCES users (id) ON DELETE SET NULL,
    updated_by  UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (ends_at > starts_at)
);
CREATE INDEX agenda_events_range ON agenda_events (starts_at, ends_at);

-- Secret link to subscribe from a phone's calendar (read only). Only the hash is kept.
CREATE TABLE agenda_feeds (
    user_id    UUID PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    token_hash BYTEA NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
