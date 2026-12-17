// Application Layer - Ledger Service
// Updated for Phase 1.1: Decimal precision

use crate::domain::{Ledger, BalanceType};
use crate::infrastructure::LedgerRepository;
use rust_decimal::Decimal;

pub struct LedgerService {
    repository: LedgerRepository,
}

impl LedgerService {
    pub fn new(repository: LedgerRepository) -> Self {
        Self { repository }
    }

    pub async fn create_ledger(
        &self,
        company_id: String,
        group_id: String,
        name: String,
        opening_balance: Decimal,
        balance_type: BalanceType,
    ) -> Result<Ledger, String> {
        // Check for duplicate name in same company
        if let Ok(Some(_)) = self.repository.find_by_name(&company_id, &name).await {
            return Err(format!("Ledger with name '{}' already exists in this company", name));
        }

        let ledger = Ledger::new(company_id, group_id, name, opening_balance, balance_type);
        
        self.repository.create(&ledger)
            .await
            .map_err(|e| format!("Failed to create ledger: {}", e))?;

        Ok(ledger)
    }

    pub async fn list_ledgers(&self, company_id: &str) -> Result<Vec<Ledger>, String> {
        self.repository.find_by_company(company_id)
            .await
            .map_err(|e| format!("Failed to list ledgers: {}", e))
    }
}
