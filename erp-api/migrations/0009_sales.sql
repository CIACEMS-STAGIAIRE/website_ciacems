-- Lot 6, part 2: quotes, invoices, credit notes, payments (without the FNE connection).

-- Taxpayer account number (« compte contribuable ») of a client, printed on invoices.
ALTER TABLE clients ADD COLUMN tax_id TEXT;

-- One row: the company as it appears on quotes and invoices.
CREATE TABLE billing_settings (
    id                  BOOLEAN PRIMARY KEY DEFAULT TRUE CHECK (id),
    company_name        TEXT NOT NULL DEFAULT 'CIACEMS',
    -- Full name, legal form and capital, printed with the company identity.
    legal_name          TEXT,
    legal_form          TEXT,
    share_capital       TEXT,
    -- Who signs quotes and invoices.
    signatory_name      TEXT,
    signatory_title     TEXT,
    address             TEXT,
    phone               TEXT,
    email               TEXT,
    website             TEXT,
    rccm                TEXT,
    tax_id              TEXT,
    tax_regime          TEXT,
    tax_office          TEXT,
    bank_name           TEXT,
    bank_account        TEXT,
    default_terms       TEXT,
    default_notes       TEXT,
    payment_days        INT NOT NULL DEFAULT 30 CHECK (payment_days BETWEEN 0 AND 365),
    quote_validity_days INT NOT NULL DEFAULT 30 CHECK (quote_validity_days BETWEEN 1 AND 365),
    updated_by          UUID REFERENCES users (id) ON DELETE SET NULL,
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);
INSERT INTO billing_settings (id, company_name, legal_name, legal_form, share_capital, rccm, tax_id, address, signatory_name, signatory_title)
VALUES (TRUE, 'CIACEMS',
        'Cabinet d''Ingénierie Avancée et de Conception d''Environnements Multiservices Sécurisés',
        'SARL pluripersonnelle', '1 000 000 FCFA', 'CI-ABJ-03-2024-M-44362', '2304005 U',
        'Abidjan, Cocody, Angré 8e Tranche, Cité EVE, lot 664, îlot 43 — 09 BP 3815 Abidjan 09, Côte d''Ivoire',
        'COULIBALY Gninhoyo', 'Gérant et Directeur général');

-- Last number given, per kind and year: numbers follow each other without a hole.
CREATE TABLE sales_counters (
    kind TEXT NOT NULL,
    year INT  NOT NULL,
    last INT  NOT NULL,
    PRIMARY KEY (kind, year)
);

CREATE TABLE sales_documents (
    id               UUID PRIMARY KEY,
    kind             TEXT NOT NULL CHECK (kind IN ('devis', 'facture', 'avoir')),
    number           TEXT UNIQUE,
    status           TEXT NOT NULL DEFAULT 'brouillon' CHECK (status IN ('brouillon', 'emis', 'accepte', 'refuse')),
    client_id        UUID NOT NULL REFERENCES clients (id) ON DELETE RESTRICT,
    project_id       UUID REFERENCES projects (id) ON DELETE SET NULL,
    -- Quote an invoice comes from; invoice a credit note cancels.
    source_id        UUID REFERENCES sales_documents (id) ON DELETE RESTRICT,
    subject          TEXT,
    issue_date       DATE,
    -- Payment due date (invoice) or end of validity (quote).
    due_date         DATE,
    terms            TEXT,
    notes            TEXT,
    -- Copies taken when issued (JSON text): the document stays as it was sent.
    client_snapshot  TEXT,
    company_snapshot TEXT,
    total_ht         BIGINT NOT NULL DEFAULT 0,
    total_tva        BIGINT NOT NULL DEFAULT 0,
    total_ttc        BIGINT NOT NULL DEFAULT 0,
    fne_reference    TEXT,
    fne_at           TIMESTAMPTZ,
    created_by       UUID REFERENCES users (id) ON DELETE SET NULL,
    issued_by        UUID REFERENCES users (id) ON DELETE SET NULL,
    issued_at        TIMESTAMPTZ,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK ((status = 'brouillon') = (number IS NULL)),
    CHECK (kind = 'devis' OR status IN ('brouillon', 'emis')),
    CHECK (kind <> 'avoir' OR source_id IS NOT NULL)
);
CREATE INDEX sales_documents_client ON sales_documents (client_id);
CREATE INDEX sales_documents_source ON sales_documents (source_id);
CREATE INDEX sales_documents_kind_date ON sales_documents (kind, issue_date);

CREATE TABLE sales_lines (
    id            UUID PRIMARY KEY,
    document_id   UUID NOT NULL REFERENCES sales_documents (id) ON DELETE CASCADE,
    position      INT NOT NULL,
    description   TEXT NOT NULL,
    -- Hundredths: 150 = 1,5.
    quantity      BIGINT NOT NULL CHECK (quantity > 0),
    unit          TEXT,
    unit_price    BIGINT NOT NULL CHECK (unit_price >= 0),
    discount_pct  SMALLINT NOT NULL DEFAULT 0 CHECK (discount_pct BETWEEN 0 AND 100),
    tva_rate      SMALLINT NOT NULL CHECK (tva_rate IN (0, 9, 18)),
    total_ht      BIGINT NOT NULL
);
CREATE INDEX sales_lines_document ON sales_lines (document_id, position);

CREATE TABLE sales_payments (
    id          UUID PRIMARY KEY,
    document_id UUID NOT NULL REFERENCES sales_documents (id) ON DELETE RESTRICT,
    paid_on     DATE NOT NULL,
    amount      BIGINT NOT NULL CHECK (amount > 0),
    method      TEXT NOT NULL CHECK (method IN ('virement', 'cheque', 'especes', 'mobile_money', 'autre')),
    note        TEXT,
    created_by  UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX sales_payments_document ON sales_payments (document_id);

CREATE TABLE sales_events (
    id          BIGSERIAL PRIMARY KEY,
    document_id UUID NOT NULL REFERENCES sales_documents (id) ON DELETE CASCADE,
    actor_id    UUID REFERENCES users (id) ON DELETE SET NULL,
    action      TEXT NOT NULL,
    detail      TEXT,
    at          TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX sales_events_document ON sales_events (document_id, at);

-- What has been paid on a document, and what credit notes issued against it cancel.
CREATE VIEW sales_balances AS
SELECT d.id,
       coalesce(p.paid, 0)::bigint     AS paid,
       coalesce(a.credited, 0)::bigint AS credited
FROM sales_documents d
LEFT JOIN (SELECT document_id, sum(amount) AS paid FROM sales_payments GROUP BY document_id) p ON p.document_id = d.id
LEFT JOIN (SELECT source_id, sum(total_ttc) AS credited FROM sales_documents
           WHERE kind = 'avoir' AND status = 'emis' GROUP BY source_id) a ON a.source_id = d.id;
