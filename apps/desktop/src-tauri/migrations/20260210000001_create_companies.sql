-- Create companies table with UUID primary key
CREATE TABLE IF NOT EXISTS companies (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    legal_name TEXT,
    gst_number TEXT,
    pan_number TEXT,
    address TEXT,
    state TEXT,
    country TEXT DEFAULT 'India',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_companies_name ON companies(name);
