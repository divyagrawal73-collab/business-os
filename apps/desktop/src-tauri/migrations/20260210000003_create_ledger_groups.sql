-- Create ledger_groups table with hierarchical structure
CREATE TABLE IF NOT EXISTS ledger_groups (
    id TEXT PRIMARY KEY NOT NULL,
    company_id TEXT NOT NULL,
    name TEXT NOT NULL,
    parent_id TEXT,
    group_type TEXT NOT NULL CHECK(group_type IN ('Asset', 'Liability', 'Income', 'Expense', 'Equity')),
    created_at TEXT NOT NULL,
    FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE CASCADE,
    FOREIGN KEY (parent_id) REFERENCES ledger_groups(id) ON DELETE SET NULL,
    UNIQUE(company_id, name)
);

CREATE INDEX idx_ledger_groups_company ON ledger_groups(company_id);
CREATE INDEX idx_ledger_groups_parent ON ledger_groups(parent_id);
CREATE INDEX idx_ledger_groups_type ON ledger_groups(group_type);
