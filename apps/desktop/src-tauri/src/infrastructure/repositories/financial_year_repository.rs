// Infrastructure Layer - Financial Year Repository

use sqlx::SqlitePool;
use crate::domain::FinancialYear;

#[derive(Clone)]
pub struct FinancialYearRepository {
    pool: SqlitePool,
}

impl FinancialYearRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, fy: &FinancialYear) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO financial_years (id, company_id, start_date, end_date, is_active, created_at) 
             VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind(&fy.id)
        .bind(&fy.company_id)
        .bind(&fy.start_date)
        .bind(&fy.end_date)
        .bind(fy.is_active)
        .bind(&fy.created_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_by_company(&self, company_id: &str) -> Result<Vec<FinancialYear>, sqlx::Error> {
        let years  = sqlx::query_as(
            "SELECT id, company_id, start_date, end_date, is_active, created_at 
             FROM financial_years WHERE company_id = ? ORDER BY start_date DESC"
        )
        .bind(company_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(years)
    }

    pub async fn find_active(&self, company_id: &str) -> Result<Option<FinancialYear>, sqlx::Error> {
        let fy: Option<FinancialYear> = sqlx::query_as(
            "SELECT id, company_id, start_date, end_date, is_active, created_at 
             FROM financial_years WHERE company_id = ? AND is_active = 1"
        )
        .bind(company_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(fy)
    }
}
