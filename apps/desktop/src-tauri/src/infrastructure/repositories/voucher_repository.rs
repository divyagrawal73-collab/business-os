// Infrastructure Layer - Voucher Repository

use sqlx::SqlitePool;
use crate::domain::{Voucher, VoucherType};

#[derive(Clone)]
pub struct VoucherRepository {
    pool: SqlitePool,
}

impl VoucherRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, voucher: &Voucher) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO vouchers (id, company_id, financial_year_id, voucher_type, voucher_number, voucher_date, narration, is_posted, created_at) 
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&voucher.id)
        .bind(&voucher.company_id)
        .bind(&voucher.financial_year_id)
        .bind(voucher.voucher_type.as_str())
        .bind(&voucher.voucher_number)
        .bind(&voucher.voucher_date)
        .bind(&voucher.narration)
        .bind(voucher.is_posted)
        .bind(&voucher.created_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_by_company(&self, company_id: &str) -> Result<Vec<Voucher>, sqlx::Error> {
        #[derive(sqlx::FromRow)]
        struct VoucherRow {
            id: String,
            company_id: String,
            financial_year_id: String,
            voucher_type: String,
            voucher_number: String,
            voucher_date: chrono::NaiveDate,
            narration: Option<String>,
            is_posted: bool,
            created_at: chrono::DateTime<chrono::Utc>,
        }

        let rows: Vec<VoucherRow> = sqlx::query_as(
            "SELECT id, company_id, financial_year_id, voucher_type, voucher_number, voucher_date, narration, is_posted, created_at 
             FROM vouchers WHERE company_id = ? ORDER BY voucher_date DESC, voucher_number DESC"
        )
        .bind(company_id)
        .fetch_all(&self.pool)
        .await?;

        let vouchers = rows.into_iter().map(|row| Voucher {
            id: row.id,
            company_id: row.company_id,
            financial_year_id: row.financial_year_id,
            voucher_type: VoucherType::from_str(&row.voucher_type).unwrap_or(VoucherType::Journal),
            voucher_number: row.voucher_number,
            voucher_date: row.voucher_date,
            narration: row.narration,
            is_posted: row.is_posted,
            created_at: row.created_at,
        }).collect();

        Ok(vouchers)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Voucher>, sqlx::Error> {
        #[derive(sqlx::FromRow)]
        struct VoucherRow {
            id: String,
            company_id: String,
            financial_year_id: String,
            voucher_type: String,
            voucher_number: String,
            voucher_date: chrono::NaiveDate,
            narration: Option<String>,
            is_posted: bool,
            created_at: chrono::DateTime<chrono::Utc>,
        }

        let row: Option<VoucherRow> = sqlx::query_as(
            "SELECT id, company_id, financial_year_id, voucher_type, voucher_number, voucher_date, narration, is_posted, created_at 
             FROM vouchers WHERE id = ?"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|row| Voucher {
            id: row.id,
            company_id: row.company_id,
            financial_year_id: row.financial_year_id,
            voucher_type: VoucherType::from_str(&row.voucher_type).unwrap_or(VoucherType::Journal),
            voucher_number: row.voucher_number,
            voucher_date: row.voucher_date,
            narration: row.narration,
            is_posted: row.is_posted,
            created_at: row.created_at,
        }))
    }

    /// Mark voucher as posted (Phase 1.1)
    pub async fn mark_as_posted(&self, voucher_id: &str) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE vouchers SET is_posted = TRUE WHERE id = ?"
        )
        .bind(voucher_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
