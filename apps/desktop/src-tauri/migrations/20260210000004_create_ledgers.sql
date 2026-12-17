-- Create ledgers table
CREATE TABLE IF NOT EXISTS ledgers (
    id TEXT PRIMARY KEY NOT NULL,
    company_id TEXT NOT NULL,
    group_id TEXT NOT NULL,
    name TEXT NOT NULL,
    opening_balance REAL NOT NULL DEFAULT 0.0,
    balance_type TEXT NOT NULL CHECK(balance_type IN ('Debit', 'Credit')),
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE CASCADE,
    FOREIGN KEY (group_id) REFERENCES ledger_groups(id) ON DELETE RESTRICT,
    UNIQUE(company_id, name)
);

CREATE INDEX idx_ledgers_company ON ledgers(company_id);
CREATE INDEX idx_ledgers_group ON ledgers(group_id);
CREATE INDEX idx_ledgers_active ON ledgers(is_active);
