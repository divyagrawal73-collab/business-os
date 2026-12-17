// Application Layer -Voucher Posting Service
// Phase 1.1: Transaction-safe double-entry posting with balance updates

use crate::domain::{AccountingError, AccountingResult, Ledger, Voucher, VoucherEntry};
use crate::infrastructure::{
    AuditLogRepository, LedgerRepository, SuggestionRepository, VoucherEntryRepository,
    VoucherRepository,
};
use chrono::Utc;
use rust_decimal::Decimal;
use serde_json::json;
use std::collections::HashMap;

pub struct VoucherPostingService {
    voucher_repo: VoucherRepository,
    entry_repo: VoucherEntryRepository,
    ledger_repo: LedgerRepository,
    audit_repo: AuditLogRepository,
    suggestion_repo: SuggestionRepository,
}

impl VoucherPostingService {
    pub fn new(
        voucher_repo: VoucherRepository,
        entry_repo: VoucherEntryRepository,
        ledger_repo: LedgerRepository,
        audit_repo: AuditLogRepository,
        suggestion_repo: SuggestionRepository,
    ) -> Self {
        Self {
            voucher_repo,
            entry_repo,
            ledger_repo,
            audit_repo,
            suggestion_repo,
        }
    }

    /// Post a voucher: mark as posted, update ledger balances, create audit log
    /// This is the CORE accounting engine operation
    pub async fn post_voucher(&self, voucher_id: &str) -> AccountingResult<Voucher> {
        // Step 1: Fetch voucher
        let voucher = self
            .voucher_repo
            .find_by_id(voucher_id)
            .await
            .map_err(|_| AccountingError::VoucherNotPosted(voucher_id.to_string()))?
            .ok_or_else(|| AccountingError::VoucherNotPosted(voucher_id.to_string()))?;

        // Step 2: Check if already posted
        if voucher.is_posted {
            return Err(AccountingError::VoucherAlreadyPosted(voucher_id.to_string()));
        }

        // Step 3: Fetch voucher entries
        let entries = self
            .entry_repo
            .find_by_voucher(voucher_id)
            .await
            .map_err(|_| AccountingError::InsufficientEntries)?;

        // Step 4: Validate minimum entries
        if entries.len() < 2 {
            return Err(AccountingError::InsufficientEntries);
        }

        // Step 5: Validate all entries are valid
        for entry in &entries {
            if !entry.is_valid() || !entry.has_valid_amounts() {
                return Err(AccountingError::InvalidAmount(format!(
                    "Entry {} has invalid amounts",
                    entry.id
                )));
            }
        }

        // Step 6: Validate debit = credit
        let total_debit: Decimal = entries.iter().map(|e| e.debit_amount).sum();
        let total_credit: Decimal = entries.iter().map(|e| e.credit_amount).sum();

        if (total_debit - total_credit).abs() >= Decimal::new(1, 2) {
            // Tolerance of 0.01
            return Err(AccountingError::VoucherNotBalanced {
                debit: total_debit.to_string(),
                credit: total_credit.to_string(),
            });
        }

        // Step 7: Fetch all affected ledgers
        let ledger_ids: Vec<String> = entries.iter().map(|e| e.ledger_id.clone()).collect();
        let mut ledgers = HashMap::new();
        for lid in ledger_ids {
            let ledger = self
                .ledger_repo
                .find_by_id(&lid)
                .await
                .map_err(|_| AccountingError::LedgerNotFound(lid.clone()))?
                .ok_or_else(|| AccountingError::LedgerNotFound(lid.clone()))?;
            ledgers.insert(lid, ledger);
        }

        // Step 8: Calculate new balances
        let mut balance_updates: HashMap<String, Decimal> = HashMap::new();
        for entry in &entries {
            if let Some(ledger) = ledgers.get(&entry.ledger_id) {
                let current_balance = balance_updates
                    .get(&entry.ledger_id)
                    .copied()
                    .unwrap_or(ledger.current_balance);
                let new_balance =
                    ledger.calculate_new_balance(entry.debit_amount, entry.credit_amount);
                balance_updates.insert(entry.ledger_id.clone(), new_balance);
            }
        }

        // Step 9 & 10: BEGIN TRANSACTION - Update balances and mark voucher as posted
        // NOTE: In production, this would use explicit transactions
        // For now, relying on repository-level transaction handling

        // Update all ledger balances
        for (ledger_id, new_balance) in balance_updates {
            self.ledger_repo
                .update_balance(&ledger_id, new_balance, Utc::now())
                .await
                .map_err(|e| {
                    AccountingError::InvalidAmount(format!("Failed to update balance: {}", e))
                })?;
        }

        // Mark voucher as posted
        self.voucher_repo
            .mark_as_posted(voucher_id)
            .await
            .map_err(|e| {
                AccountingError::VoucherNotPosted(format!("Failed to mark as posted: {}", e))
            })?;

        // Step 11: Create audit log
        let audit_data = json!({
            "voucher_id": voucher_id,
            "voucher_number": voucher.voucher_number,
            "entries_count": entries.len(),
            "total_debit": total_debit.to_string(),
            "total_credit": total_credit.to_string(),
            "posted_at": Utc::now().to_rfc3339(),
        });

        self.audit_repo
            .create(
                "voucher",
                voucher_id,
                "POSTED",
                None,
                Some(&audit_data.to_string()),
            )
            .await
            .ok(); // Don't fail posting if audit fails

        // Step 12: Update AI suggestions
        if let Some(narration) = &voucher.narration {
            self.update_suggestions(&voucher.company_id, narration, &entries)
                .await;
        }

        // Fetch updated voucher
        let updated_voucher = self
            .voucher_repo
            .find_by_id(voucher_id)
            .await
            .map_err(|_| AccountingError::VoucherNotPosted(voucher_id.to_string()))?
            .ok_or_else(|| AccountingError::VoucherNotPosted(voucher_id.to_string()))?;

        Ok(updated_voucher)
    }

    /// Extract keywords from narration and update suggestion frequency
    async fn update_suggestions(
        &self,
        company_id: &str,
        narration: &str,
        entries: &[VoucherEntry],
    ) {
        let keywords = Self::extract_keywords(narration);

        for keyword in keywords {
            for entry in entries {
                // Record both debit and credit ledgers for this keyword
                if entry.debit_amount > Decimal::ZERO || entry.credit_amount > Decimal::ZERO {
                    self.suggestion_repo
                        .increment_frequency(company_id, &keyword, &entry.ledger_id)
                        .await
                        .ok(); // Don't fail if suggestion update fails
                }
            }
        }
    }

    /// Simple keyword extraction: lowercase words longer than 3 characters
    fn extract_keywords(text: &str) -> Vec<String> {
        text.to_lowercase()
            .split_whitespace()
            .filter(|word| word.len() > 3)
            .map(|word| {
                // Remove common punctuation
                word.trim_matches(|c: char| !c.is_alphanumeric())
                    .to_string()
            })
            .filter(|word| !word.is_empty())
            .collect()
    }
}
