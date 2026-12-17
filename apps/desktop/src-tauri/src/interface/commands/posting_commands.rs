// Interface Layer - Posting Commands
// Phase 1.1: Voucher posting, trial balance, AI suggestions

use tauri::State;
use crate::application::{VoucherPostingService, TrialBalanceService, SuggestionService};
use crate::domain::{Voucher, TrialBalance};
use serde::Serialize;

#[tauri::command]
pub async fn post_voucher(
    voucher_id: String,
    service: State<'_, VoucherPostingService>,
) -> Result<Voucher, String> {
    service
        .post_voucher(&voucher_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn generate_trial_balance(
    company_id: String,
    financial_year_id: String,
    service: State<'_, TrialBalanceService>,
) -> Result<TrialBalance, String> {
    service.generate(&company_id, &financial_year_id).await
}

#[derive(Serialize)]
pub struct LedgerSuggestionDTO {
    pub ledger_id: String,
    pub ledger_name: String,
    pub confidence: f32,
}

#[tauri::command]
pub async fn suggest_ledgers(
    company_id: String,
    narration: String,
    service: State<'_, SuggestionService>,
) -> Result<Vec<LedgerSuggestionDTO>, String> {
    let suggestions = service.suggest_ledgers(&company_id, &narration).await?;
    
    Ok(suggestions
        .into_iter()
        .map(|s| LedgerSuggestionDTO {
            ledger_id: s.ledger_id,
            ledger_name: s.ledger_name,
            confidence: s.confidence,
        })
        .collect())
}
