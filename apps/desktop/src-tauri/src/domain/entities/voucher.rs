// Domain Layer - Voucher Entity

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, NaiveDate};
use crate::domain::enums::VoucherType;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Voucher {
    pub id: String, // UUID as TEXT
    pub company_id: String,
    pub financial_year_id: String,
    pub voucher_type: VoucherType,
    pub voucher_number: String,
    pub voucher_date: NaiveDate,
    pub narration: Option<String>,
    pub is_posted: bool,
    pub created_at: DateTime<Utc>,
}

impl Voucher {
    pub fn new(
        company_id: String,
        financial_year_id: String,
        voucher_type: VoucherType,
        voucher_number: String,
        voucher_date: NaiveDate,
        narration: Option<String>,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            company_id,
            financial_year_id,
            voucher_type,
            voucher_number,
            voucher_date,
            narration,
            is_posted: false,
            created_at: Utc::now(),
        }
    }
}
