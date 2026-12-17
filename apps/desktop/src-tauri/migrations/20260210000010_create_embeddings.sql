-- Create embeddings table for AI features
CREATE TABLE IF NOT EXISTS embeddings (
    id TEXT PRIMARY KEY NOT NULL,
    reference_type TEXT NOT NULL CHECK(reference_type IN ('ledger', 'voucher', 'stock_item', 'company')),
    reference_id TEXT NOT NULL,
    vector_blob BLOB,
    created_at TEXT NOT NULL,
    UNIQUE(reference_type, reference_id)
);

CREATE INDEX idx_embeddings_reference ON embeddings(reference_type, reference_id);
