// Domain Layer - Trial Balance Entity
// Phase 1.1: Double-Entry Posting Engine

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrialBalanceEntry {
    pub ledger_id: String,
    pub ledger_name: String,
    pub ledger_group: String,
    pub debit_balance: Decimal,
    pub credit_balance: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrialBalance {
    pub company_id: String,
    pub financial_year_id: String,
    pub entries: Vec<TrialBalanceEntry>,
    pub total_debit: Decimal,
    pub total_credit: Decimal,
    pub difference: Decimal,
    pub is_balanced: bool,
    pub generated_at: chrono::NaiveDateTime,
}

impl TrialBalance {
    pub fn new(
        company_id: String,
        financial_year_id: String,
        entries: Vec<TrialBalanceEntry>,
    ) -> Self {
        let total_debit: Decimal = entries.iter().map(|e| e.debit_balance).sum();
        let total_credit: Decimal = entries.iter().map(|e| e.credit_balance).sum();
        let difference = total_debit - total_credit;
        let is_balanced = difference.abs() < Decimal::new(1, 2); // Tolerance of 0.01

        Self {
            company_id,
            financial_year_id,
            entries,
            total_debit,
            total_credit,
            difference,
            is_balanced,
            generated_at: chrono::Utc::now().naive_utc(),
        }
    }
}
