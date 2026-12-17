-- AI-based ledger suggestion tracking table
-- Phase 1.1: Local keyword-based ledger matching

CREATE TABLE ledger_suggestions (
    id TEXT PRIMARY KEY,
    company_id TEXT NOT NULL,
    keyword TEXT NOT NULL,
    ledger_id TEXT NOT NULL,
    frequency INTEGER NOT NULL DEFAULT 1,
    last_used_at TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE CASCADE,
    FOREIGN KEY (ledger_id) REFERENCES ledgers(id) ON DELETE CASCADE,
    UNIQUE(company_id, keyword, ledger_id)
);

CREATE INDEX idx_suggestions_keyword ON ledger_suggestions(company_id, keyword);
CREATE INDEX idx_suggestions_frequency ON ledger_suggestions(company_id, frequency DESC);
