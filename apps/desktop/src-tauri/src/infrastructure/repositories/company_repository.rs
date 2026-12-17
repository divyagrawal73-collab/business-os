// Infrastructure Layer - Company Repository (UUID-based)

use sqlx::SqlitePool;
use crate::domain::Company;

#[derive(Clone)]
pub struct CompanyRepository {
    pool: SqlitePool,
}

impl CompanyRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, company: &Company) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO companies (id, name, legal_name, gst_number, pan_number, address, state, country, created_at, updated_at) 
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&company.id)
        .bind(&company.name)
        .bind(&company.legal_name)
        .bind(&company.gst_number)
        .bind(&company.pan_number)
        .bind(&company.address)
        .bind(&company.state)
        .bind(&company.country)
        .bind(&company.created_at)
        .bind(&company.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Company>, sqlx::Error> {
        let company: Option<Company> = sqlx::query_as(
            "SELECT id, name, legal_name, gst_number, pan_number, address, state, country, created_at, updated_at 
             FROM companies WHERE id = ?"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(company)
    }

    pub async fn list_all(&self) -> Result<Vec<Company>, sqlx::Error> {
        let companies = sqlx::query_as(
            "SELECT id, name, legal_name, gst_number, pan_number, address, state, country, created_at, updated_at 
             FROM companies ORDER BY name"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(companies)
    }

    pub async fn find_by_name(&self, name: &str) -> Result<Option<Company>, sqlx::Error> {
        let company: Option<Company> = sqlx::query_as(
            "SELECT id, name, legal_name, gst_number, pan_number, address, state, country, created_at, updated_at 
             FROM companies WHERE name = ?"
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;

        Ok(company)
    }
}
