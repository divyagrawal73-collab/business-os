// Application Layer - Trial Balance Service
// Phase 1.1: Generate system-wide balance validation

use crate::domain::{TrialBalance, TrialBalanceEntry};
use crate::infrastructure::LedgerRepository;
use rust_decimal::Decimal;

pub struct TrialBalanceService {
    ledger_repo: LedgerRepository,
}

impl TrialBalanceService {
    pub fn new(ledger_repo: LedgerRepository) -> Self {
        Self { ledger_repo }
    }

    pub async fn generate(
        &self,
        company_id: &str,
        financial_year_id: &str,
    ) -> Result<TrialBalance, String> {
        // Fetch all ledgers with current balances
        let ledgers = self
            .ledger_repo
            .find_by_company(company_id)
            .await
            .map_err(|e| format!("Failed to fetch ledgers: {}", e))?;

        // Convert to trial balance entries
        let mut entries = Vec::new();
        for ledger in ledgers {
            let (display_balance, balance_type) = ledger.display_balance();

            let entry = TrialBalanceEntry {
                ledger_id: ledger.id,
                ledger_name: ledger.name,
                ledger_group: ledger.group_id, // TODO: Fetch group name
                debit_balance: if matches!(balance_type, crate::domain::BalanceType::Debit) {
                    display_balance
                } else {
                    Decimal::ZERO
                },
                credit_balance: if matches!(balance_type, crate::domain::BalanceType::Credit) {
                    display_balance
                } else {
                    Decimal::ZERO
                },
            };

            entries.push(entry);
        }

        // Create trial balance
        Ok(TrialBalance::new(
            company_id.to_string(),
            financial_year_id.to_string(),
            entries,
        ))
    }
}
