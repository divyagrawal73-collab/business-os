// Interface Layer - Ledger Commands

use tauri::State;
use crate::application::LedgerService;
use crate::domain::{Ledger, LedgerGroup, BalanceType, GroupType};
use crate::infrastructure::{LedgerGroupRepository, LedgerRepository};

#[derive(serde::Deserialize)]
pub struct CreateLedgerGroupInput {
    pub company_id: String,
    pub name: String,
    pub group_type: String,
    pub parent_id: Option<String>,
}

#[tauri::command]
pub async fn create_ledger_group(
    input: CreateLedgerGroupInput,
    repo: State<'_, LedgerGroupRepository>,
) -> Result<LedgerGroup, String> {
    let group_type = GroupType::from_str(&input.group_type)
        .ok_or("Invalid group type")?;

    let group = LedgerGroup::new(
        input.company_id,
        input.name,
        group_type,
        input.parent_id,
    );

    repo.create(&group)
        .await
        .map_err(|e| format!("Failed to create ledger group: {}", e))?;

    Ok(group)
}

#[derive(serde::Deserialize)]
pub struct CreateLedgerInput {
    pub company_id: String,
    pub group_id: String,
    pub name: String,
    pub opening_balance: String,  // Decimal as string
    pub balance_type: String,
}

#[tauri::command]
pub async fn create_ledger(
    input: CreateLedgerInput,
    service: State<'_, LedgerService>,
) -> Result<Ledger, String> {
    use rust_decimal::Decimal;
    use std::str::FromStr;
    
    let balance_type = BalanceType::from_str(&input.balance_type)
        .ok_or("Invalid balance type")?;
    
    let opening_balance = Decimal::from_str(&input.opening_balance)
        .map_err(|_| format!("Invalid opening balance: {}", input.opening_balance))?;

    service.create_ledger(
        input.company_id,
        input.group_id,
        input.name,
        opening_balance,
        balance_type,
    ).await
}

#[tauri::command]
pub async fn list_ledgers(
    company_id: String,
    service: State<'_, LedgerService>,
) -> Result<Vec<Ledger>, String> {
    service.list_ledgers(&company_id).await
}

#[tauri::command]
pub async fn list_ledger_groups(
    company_id: String,
    repo: State<'_, LedgerGroupRepository>,
) -> Result<Vec<LedgerGroup>, String> {
    repo.find_by_company(&company_id)
        .await
        .map_err(|e| format!("Failed to list ledger groups: {}", e))
}
