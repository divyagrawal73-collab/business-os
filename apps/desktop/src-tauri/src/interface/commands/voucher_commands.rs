// Interface Layer - Voucher Commands
// Updated for Phase 1.1: Decimal string inputs

use tauri::State;
use crate::application::VoucherService;
use crate::domain::{Voucher, VoucherEntry, VoucherType};
use rust_decimal::Decimal;
use std::str::FromStr;

#[derive(serde::Deserialize)]
pub struct VoucherEntryInput {
    pub ledger_id: String,
    pub debit_amount: String,  // Decimal as string
    pub credit_amount: String, // Decimal as string
}

#[derive(serde::Deserialize)]
pub struct CreateVoucherInput {
    pub company_id: String,
    pub financial_year_id: String,
    pub voucher_type: String,
    pub voucher_number: String,
    pub voucher_date: String, // YYYY-MM-DD format
    pub narration: Option<String>,
    pub entries: Vec<VoucherEntryInput>,
}

#[tauri::command]
pub async fn create_voucher(
    input: CreateVoucherInput,
    service: State<'_, VoucherService>,
) -> Result<Voucher, String> {
    let voucher_type = VoucherType::from_str(&input.voucher_type)
        .ok_or("Invalid voucher type")?;

    let voucher_date = chrono::NaiveDate::parse_from_str(&input.voucher_date, "%Y-%m-%d")
        .map_err(|_| "Invalid date format, expected YYYY-MM-DD")?;

    // Generate voucher ID first
    let voucher_id = uuid::Uuid::new_v4().to_string();

    // Convert entry inputs to domain entities
    let entries: Vec<VoucherEntry> = input.entries.into_iter()
        .map(|e| {
            let debit = Decimal::from_str(&e.debit_amount)
                .map_err(|_| format!("Invalid debit amount: {}", e.debit_amount))?;
            let credit = Decimal::from_str(&e.credit_amount)
                .map_err(|_| format!("Invalid credit amount: {}", e.credit_amount))?;
            
            Ok(VoucherEntry::new(
                voucher_id.clone(),
                e.ledger_id,
                debit,
                credit,
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;

    service.create_voucher(
        input.company_id,
        input.financial_year_id,
        voucher_type,
        input.voucher_number,
        voucher_date,
        input.narration,
        entries,
    ).await
}

#[tauri::command]
pub async fn list_vouchers(
    company_id: String,
    service: State<'_, VoucherService>,
) -> Result<Vec<Voucher>, String> {
    service.list_vouchers(&company_id).await
}
