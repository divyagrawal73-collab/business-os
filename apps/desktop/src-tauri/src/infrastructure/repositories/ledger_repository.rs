// Infrastructure Layer - Ledger Repository
// Updated for Phase 1.1: Decimal precision + balance tracking

use sqlx::SqlitePool;
use crate::domain::{Ledger, BalanceType};
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};

#[derive(Clone)]
pub struct LedgerRepository {
    pool: SqlitePool,
}

impl LedgerRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, ledger: &Ledger) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO ledgers (id, company_id, group_id, name, opening_balance, current_balance, balance_type, is_active, created_at) 
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&ledger.id)
        .bind(&ledger.company_id)
        .bind(&ledger.group_id)
        .bind(&ledger.name)
        .bind(ledger.opening_balance.to_string())
        .bind(ledger.current_balance.to_string())
        .bind(ledger.balance_type.as_str())
        .bind(ledger.is_active)
        .bind(&ledger.created_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Ledger>, sqlx::Error> {
        #[derive(sqlx::FromRow)]
        struct LedgerRow {
            id: String,
            company_id: String,
            group_id: String,
            name: String,
            opening_balance: String,
            current_balance: String,
            balance_type: String,
            is_active: bool,
            last_posted_at: Option<String>,
            created_at: DateTime<Utc>,
        }

        let row: Option<LedgerRow> = sqlx::query_as(
            "SELECT id, company_id, group_id, name, opening_balance, current_balance, balance_type, is_active, last_posted_at, created_at 
             FROM ledgers WHERE id = ?"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|row| Ledger {
            id: row.id,
            company_id: row.company_id,
            group_id: row.group_id,
            name: row.name,
            opening_balance: row.opening_balance.parse().unwrap_or(Decimal::ZERO),
            current_balance: row.current_balance.parse().unwrap_or(Decimal::ZERO),
            balance_type: BalanceType::from_str(&row.balance_type).unwrap_or(BalanceType::Debit),
            is_active: row.is_active,
            last_posted_at: row.last_posted_at.and_then(|s| DateTime::parse_from_rfc3339(&s).ok().map(|dt| dt.with_timezone(&Utc))),
            created_at: row.created_at,
        }))
    }

    pub async fn find_by_company(&self, company_id: &str) -> Result<Vec<Ledger>, sqlx::Error> {
        #[derive(sqlx::FromRow)]
        struct LedgerRow {
            id: String,
            company_id: String,
            group_id: String,
            name: String,
            opening_balance: String,
            current_balance: String,
            balance_type: String,
            is_active: bool,
            last_posted_at: Option<String>,
            created_at: DateTime<Utc>,
        }

        let rows: Vec<LedgerRow> = sqlx::query_as(
            "SELECT id, company_id, group_id, name, opening_balance, current_balance, balance_type, is_active, last_posted_at, created_at 
             FROM ledgers WHERE company_id = ? ORDER BY name"
        )
        .bind(company_id)
        .fetch_all(&self.pool)
        .await?;

        let ledgers = rows.into_iter().map(|row| Ledger {
            id: row.id,
            company_id: row.company_id,
            group_id: row.group_id,
            name: row.name,
            opening_balance: row.opening_balance.parse().unwrap_or(Decimal::ZERO),
            current_balance: row.current_balance.parse().unwrap_or(Decimal::ZERO),
            balance_type: BalanceType::from_str(&row.balance_type).unwrap_or(BalanceType::Debit),
            is_active: row.is_active,
            last_posted_at: row.last_posted_at.and_then(|s| DateTime::parse_from_rfc3339(&s).ok().map(|dt| dt.with_timezone(&Utc))),
            created_at: row.created_at,
        }).collect();

        Ok(ledgers)
    }

    pub async fn find_by_name(&self, company_id: &str, name: &str) -> Result<Option<Ledger>, sqlx::Error> {
        #[derive(sqlx::FromRow)]
        struct LedgerRow {
            id: String,
            company_id: String,
            group_id: String,
            name: String,
            opening_balance: String,
            current_balance: String,
            balance_type: String,
            is_active: bool,
            last_posted_at: Option<String>,
            created_at: DateTime<Utc>,
        }

        let row: Option<LedgerRow> = sqlx::query_as(
            "SELECT id, company_id, group_id, name, opening_balance, current_balance, balance_type, is_active, last_posted_at, created_at 
             FROM ledgers WHERE company_id = ? AND name = ?"
        )
        .bind(company_id)
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|row| Ledger {
            id: row.id,
            company_id: row.company_id,
            group_id: row.group_id,
            name: row.name,
            opening_balance: row.opening_balance.parse().unwrap_or(Decimal::ZERO),
            current_balance: row.current_balance.parse().unwrap_or(Decimal::ZERO),
            balance_type: BalanceType::from_str(&row.balance_type).unwrap_or(BalanceType::Debit),
            is_active: row.is_active,
            last_posted_at: row.last_posted_at.and_then(|s| DateTime::parse_from_rfc3339(&s).ok().map(|dt| dt.with_timezone(&Utc))),
            created_at: row.created_at,
        }))
    }

    /// Update ledger balance after posting (Phase 1.1)
    pub async fn update_balance(
        &self,
        ledger_id: &str,
        new_balance: Decimal,
        timestamp: DateTime<Utc>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE ledgers SET current_balance = ?, last_posted_at = ? WHERE id = ?"
        )
        .bind(new_balance.to_string())
        .bind(timestamp.to_rfc3339())
        .bind(ledger_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
