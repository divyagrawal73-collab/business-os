-- Create stock_groups table for inventory hierarchy
CREATE TABLE IF NOT EXISTS stock_groups (
    id TEXT PRIMARY KEY NOT NULL,
    company_id TEXT NOT NULL,
    name TEXT NOT NULL,
    parent_id TEXT,
    created_at TEXT NOT NULL,
    FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE CASCADE,
    FOREIGN KEY (parent_id) REFERENCES stock_groups(id) ON DELETE SET NULL,
    UNIQUE(company_id, name)
);

CREATE INDEX idx_stock_groups_company ON stock_groups(company_id);
CREATE INDEX idx_stock_groups_parent ON stock_groups(parent_id);
