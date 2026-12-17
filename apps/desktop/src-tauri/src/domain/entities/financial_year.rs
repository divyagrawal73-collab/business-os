// Domain Layer - Financial Year Entity

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, NaiveDate};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct FinancialYear {
    pub id: String, // UUID as TEXT
    pub company_id: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

impl FinancialYear {
    pub fn new(company_id: String, start_date: NaiveDate, end_date: NaiveDate) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            company_id,
            start_date,
            end_date,
            is_active: true,
            created_at: Utc::now(),
        }
    }
}
