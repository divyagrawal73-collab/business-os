// Infrastructure Layer - Voucher Entry Repository
// Updated for Phase 1.1: Decimal precision

use sqlx::SqlitePool;
use crate::domain::VoucherEntry;
use rust_decimal::Decimal;

#[derive(Clone)]
pub struct VoucherEntryRepository {
    pool: SqlitePool,
}

impl VoucherEntryRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create_batch(&self, entries: &[VoucherEntry]) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        for entry in entries {
            sqlx::query(
                "INSERT INTO voucher_entries (id, voucher_id, ledger_id, debit_amount, credit_amount, created_at) 
                 VALUES (?, ?, ?, ?, ?, ?)"
            )
            .bind(&entry.id)
            .bind(&entry.voucher_id)
            .bind(&entry.ledger_id)
            .bind(entry.debit_amount.to_string())
            .bind(entry.credit_amount.to_string())
            .bind(&entry.created_at)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn find_by_voucher(&self, voucher_id: &str) -> Result<Vec<VoucherEntry>, sqlx::Error> {
        #[derive(sqlx::FromRow)]
        struct VoucherEntryRow {
            id: String,
            voucher_id: String,
            ledger_id: String,
            debit_amount: String,
            credit_amount: String,
            created_at: chrono::DateTime<chrono::Utc>,
        }

        let rows: Vec<VoucherEntryRow> = sqlx::query_as(
            "SELECT id, voucher_id, ledger_id, debit_amount, credit_amount, created_at 
             FROM voucher_entries WHERE voucher_id = ?"
        )
        .bind(voucher_id)
        .fetch_all(&self.pool)
        .await?;

        let entries = rows.into_iter().map(|row| VoucherEntry {
            id: row.id,
            voucher_id: row.voucher_id,
            ledger_id: row.ledger_id,
            debit_amount: row.debit_amount.parse().unwrap_or(Decimal::ZERO),
            credit_amount: row.credit_amount.parse().unwrap_or(Decimal::ZERO),
            created_at: row.created_at,
        }).collect();

        Ok(entries)
    }

    pub async fn validate_balance(&self, entries: &[VoucherEntry]) -> bool {
        let total_debit: Decimal = entries.iter().map(|e| e.debit_amount).sum();
        let total_credit: Decimal = entries.iter().map(|e| e.credit_amount).sum();
        
        (total_debit - total_credit).abs() < Decimal::new(1, 2)  // Tolerance of 0.01
    }
}
