-- Create vouchers table
CREATE TABLE IF NOT EXISTS vouchers (
    id TEXT PRIMARY KEY NOT NULL,
    company_id TEXT NOT NULL,
    financial_year_id TEXT NOT NULL,
    voucher_type TEXT NOT NULL CHECK(voucher_type IN ('Journal', 'Payment', 'Receipt', 'Sales', 'Purchase')),
    voucher_number TEXT NOT NULL,
    voucher_date TEXT NOT NULL,
    narration TEXT,
    is_posted INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE CASCADE,
    FOREIGN KEY (financial_year_id) REFERENCES financial_years(id) ON DELETE RESTRICT,
    UNIQUE(company_id, voucher_number)
);

CREATE INDEX idx_vouchers_company ON vouchers(company_id);
CREATE INDEX idx_vouchers_fy ON vouchers(financial_year_id);
CREATE INDEX idx_vouchers_date ON vouchers(voucher_date);
CREATE INDEX idx_vouchers_type ON vouchers(voucher_type);
