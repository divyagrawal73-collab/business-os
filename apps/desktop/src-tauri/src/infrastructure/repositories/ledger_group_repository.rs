// Infrastructure Layer - Ledger Group Repository

use sqlx::SqlitePool;
use crate::domain::{LedgerGroup, GroupType};

#[derive(Clone)]
pub struct LedgerGroupRepository {
    pool: SqlitePool,
}

impl LedgerGroupRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, group: &LedgerGroup) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO ledger_groups (id, company_id, name, parent_id, group_type, created_at) 
             VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind(&group.id)
        .bind(&group.company_id)
        .bind(&group.name)
        .bind(&group.parent_id)
        .bind(group.group_type.as_str())
        .bind(&group.created_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_by_company(&self, company_id: &str) -> Result<Vec<LedgerGroup>, sqlx::Error> {
        #[derive(sqlx::FromRow)]
        struct LedgerGroupRow {
            id: String,
            company_id: String,
            name: String,
            parent_id: Option<String>,
            group_type: String,
            created_at: chrono::DateTime<chrono::Utc>,
        }

        let rows: Vec<LedgerGroupRow> = sqlx::query_as(
            "SELECT id, company_id, name, parent_id, group_type, created_at 
             FROM ledger_groups WHERE company_id = ? ORDER BY name"
        )
        .bind(company_id)
        .fetch_all(&self.pool)
        .await?;

        let groups = rows.into_iter().map(|row| LedgerGroup {
            id: row.id,
            company_id: row.company_id,
            name: row.name,
            parent_id: row.parent_id,
            group_type: GroupType::from_str(&row.group_type).unwrap_or(GroupType::Asset),
            created_at: row.created_at,
        }).collect();

        Ok(groups)
    }
}
