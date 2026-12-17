// Domain Layer - Ledger Group Entity

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use crate::domain::enums::GroupType;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerGroup {
    pub id: String, // UUID as TEXT
    pub company_id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub group_type: GroupType,
    pub created_at: DateTime<Utc>,
}

impl LedgerGroup {
    pub fn new(company_id: String, name: String, group_type: GroupType, parent_id: Option<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            company_id,
            name,
            parent_id,
            group_type,
            created_at: Utc::now(),
        }
    }
}
