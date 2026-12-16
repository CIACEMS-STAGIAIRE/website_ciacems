-- Visibilité des documents : privé, personnes choisies, direction et assistante, toute l'équipe.
ALTER TABLE documents DROP CONSTRAINT documents_visibility_check;
ALTER TABLE documents ADD CONSTRAINT documents_visibility_check
    CHECK (visibility IN ('prive', 'personnes', 'direction', 'equipe'));

-- Personnes choisies pour un document « personnes ».
CREATE TABLE document_shares (
    document_id UUID NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
    user_id     UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    PRIMARY KEY (document_id, user_id)
);
CREATE INDEX document_shares_user ON document_shares (user_id);
