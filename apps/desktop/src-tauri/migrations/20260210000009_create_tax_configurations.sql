-- Create tax_configurations table
CREATE TABLE IF NOT EXISTS tax_configurations (
    id TEXT PRIMARY KEY NOT NULL,
    company_id TEXT NOT NULL,
    tax_name TEXT NOT NULL,
    tax_rate REAL NOT NULL,
    tax_type TEXT NOT NULL CHECK(tax_type IN ('CGST', 'SGST', 'IGST', 'TDS', 'TCS', 'Other')),
    ledger_id TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE CASCADE,
    FOREIGN KEY (ledger_id) REFERENCES ledgers(id) ON DELETE RESTRICT,
    UNIQUE(company_id, tax_name)
);

CREATE INDEX idx_tax_configs_company ON tax_configurations(company_id);
CREATE INDEX idx_tax_configs_type ON tax_configurations(tax_type);
