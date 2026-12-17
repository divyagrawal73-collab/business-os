// Application Layer - Voucher Service
// Updated for Phase 1.1: Decimal precision + immutability checks

use crate::domain::{Voucher, VoucherEntry, VoucherType, AccountingError, AccountingResult};
use crate::infrastructure::{VoucherRepository, VoucherEntryRepository};
use chrono::NaiveDate;
use rust_decimal::Decimal;

pub struct VoucherService {
    voucher_repo: VoucherRepository,
    entry_repo: VoucherEntryRepository,
}

impl VoucherService {
    pub fn new(voucher_repo: VoucherRepository, entry_repo: VoucherEntryRepository) -> Self {
        Self {
            voucher_repo,
            entry_repo,
        }
    }

    pub async fn create_voucher(
        &self,
        company_id: String,
        financial_year_id: String,
        voucher_type: VoucherType,
        voucher_number: String,
        voucher_date: NaiveDate,
        narration: Option<String>,
        entries: Vec<VoucherEntry>,
    ) -> Result<Voucher, String> {
        // Validation 1: Must have at least 2 entries
        if entries.len() < 2 {
            return Err("Voucher must have at least 2 entries for double-entry".to_string());
        }

        // Validation 2: All entries must be valid (debit XOR credit)
        for entry in &entries {
            if !entry.is_valid() {
                return Err("Each entry must have either debit or credit amount, not both".to_string());
            }
        }

        // Validation 3: Total debit must equal total credit
        if !self.entry_repo.validate_balance(&entries).await {
            let total_debit: Decimal = entries.iter().map(|e| e.debit_amount).sum();
            let total_credit: Decimal = entries.iter().map(|e| e.credit_amount).sum();
            return Err(format!(
                "Voucher is unbalanced: Total Debit = {}, Total Credit = {}",
                total_debit, total_credit
            ));
        }

        // Create voucher
        let voucher = Voucher::new(
            company_id,
            financial_year_id,
            voucher_type,
            voucher_number,
            voucher_date,
            narration,
        );

        // Create voucher with entries in voucher table
        self.voucher_repo
            .create(&voucher)
            .await
            .map_err(|e| format!("Failed to create voucher: {}", e))?;

        // Create entries
        self.entry_repo
            .create_batch(&entries)
            .await
            .map_err(|e| format!("Failed to create voucher entries: {}", e))?;

        Ok(voucher)
    }

    pub async fn list_vouchers(&self, company_id: &str) -> Result<Vec<Voucher>, String> {
        self.voucher_repo
            .find_by_company(company_id)
            .await
            .map_err(|e| format!("Failed to fetch vouchers: {}", e))
    }

    /// Update voucher - Phase 1.1: Check if posted first
    pub async fn update_voucher(
        &self,
        voucher_id: &str,
        _voucher_number: Option<String>,
        _narration: Option<String>,
    ) -> AccountingResult<Voucher> {
        // Check if voucher is posted
        let voucher = self
            .voucher_repo
            .find_by_id(voucher_id)
            .await
            .map_err(|_| AccountingError::VoucherNotPosted(voucher_id.to_string()))?
            .ok_or_else(|| AccountingError::VoucherNotPosted(voucher_id.to_string()))?;

        if voucher.is_posted {
            return Err(AccountingError::VoucherImmutable(
                voucher_id.to_string(),
                "edited".to_string(),
            ));
        }

        // TODO: Implement actual update logic
        Ok(voucher)
    }

    /// Delete voucher - Phase 1.1: Check if posted first
    pub async fn delete_voucher(&self, voucher_id: &str) -> AccountingResult<()> {
        // Check if voucher is posted
        let voucher = self
            .voucher_repo
            .find_by_id(voucher_id)
            .await
            .map_err(|_| AccountingError::VoucherNotPosted(voucher_id.to_string()))?
            .ok_or_else(|| AccountingError::VoucherNotPosted(voucher_id.to_string()))?;

        if voucher.is_posted {
            return Err(AccountingError::VoucherImmutable(
                voucher_id.to_string(),
                "deleted".to_string(),
            ));
        }

        // TODO: Implement actual delete logic
        Ok(())
    }
}
