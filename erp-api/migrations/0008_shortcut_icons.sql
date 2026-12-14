-- Logos of the shortcuts (« Mes applications »), fetched by the server from the site itself.
ALTER TABLE shortcuts
    ADD COLUMN icon            BYTEA CHECK (octet_length(icon) <= 262144),
    ADD COLUMN icon_mime       TEXT,
    ADD COLUMN icon_updated_at TIMESTAMPTZ;
