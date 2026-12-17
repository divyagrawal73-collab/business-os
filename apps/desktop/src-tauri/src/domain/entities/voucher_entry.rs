// Domain Layer - Voucher Entry Entity
// Updated for Phase 1.1: Decimal precision

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoucherEntry {
    pub id: String,
    pub voucher_id: String,
    pub ledger_id: String,
    pub debit_amount: Decimal,
    pub credit_amount: Decimal,
    pub created_at: DateTime<Utc>,
}

impl VoucherEntry {
    pub fn new(
        voucher_id: String,
        ledger_id: String,
        debit_amount: Decimal,
        credit_amount: Decimal,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            voucher_id,
            ledger_id,
            debit_amount,
            credit_amount,
            created_at: Utc::now(),
        }
    }

    /// Validate that entry has either debit OR credit, not both or neither
    pub fn is_valid(&self) -> bool {
        (self.debit_amount > Decimal::ZERO && self.credit_amount == Decimal::ZERO)
            || (self.credit_amount > Decimal::ZERO && self.debit_amount == Decimal::ZERO)
    }

    /// Check if amounts are non-negative
    pub fn has_valid_amounts(&self) -> bool {
        self.debit_amount >= Decimal::ZERO && self.credit_amount >= Decimal::ZERO
    }
}
