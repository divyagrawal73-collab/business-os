// Domain Layer - Ledger Entity
// Updated for Phase 1.1: Balance tracking with Decimal precision

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use crate::domain::enums::BalanceType;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ledger {
    pub id: String, // UUID as TEXT
    pub company_id: String,
    pub group_id: String,
    pub name: String,
    pub opening_balance: Decimal,
    pub current_balance: Decimal,
    pub balance_type: BalanceType,
    pub is_active: bool,
    pub last_posted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl Ledger {
    pub fn new(
        company_id: String,
        group_id: String,
        name: String,
        opening_balance: Decimal,
        balance_type: BalanceType,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            company_id,
            group_id,
            name,
            opening_balance,
            current_balance: opening_balance, // Initialize with opening balance
            balance_type,
            is_active: true,
            last_posted_at: None,
            created_at: Utc::now(),
        }
    }

    /// Calculate new balance after posting a voucher entry
    /// Debit-type ledgers: balance increases with debit, decreases with credit
    /// Credit-type ledgers: balance decreases with debit, increases with credit
    pub fn calculate_new_balance(&self, debit: Decimal, credit: Decimal) -> Decimal {
        match self.balance_type {
            BalanceType::Debit => self.current_balance + debit - credit,
            BalanceType::Credit => self.current_balance - debit + credit,
        }
    }

    /// Get the display balance (always positive with type indicator)
    pub fn display_balance(&self) -> (Decimal, BalanceType) {
        if self.current_balance >= Decimal::ZERO {
            (self.current_balance, self.balance_type.clone())
        } else {
            (
                -self.current_balance,
                match self.balance_type {
                    BalanceType::Debit => BalanceType::Credit,
                    BalanceType::Credit => BalanceType::Debit,
                },
            )
        }
    }
}
