// Infrastructure Layer - Ledger Suggestion Repository
// Phase 1.1: AI-based keyword matching for smart ledger entry

use sqlx::SqlitePool;
use chrono::Utc;
use uuid::Uuid;

#[derive(Clone)]
pub struct SuggestionRepository {
    pool: SqlitePool,
}

impl SuggestionRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Increment frequency counter for a keyword-ledger pair
    pub async fn increment_frequency(
        &self,
        company_id: &str,
        keyword: &str,
        ledger_id: &str,
    ) -> Result<(), sqlx::Error> {
        let timestamp = Utc::now().to_rfc3339();

        // Try to insert, if exists update frequency
        sqlx::query(
            r#"
            INSERT INTO ledger_suggestions (id, company_id, keyword, ledger_id, frequency, last_used_at)
            VALUES (?, ?, ?, ?, 1, ?)
            ON CONFLICT(company_id, keyword, ledger_id)
            DO UPDATE SET
                frequency = frequency + 1,
                last_used_at = ?
            "#,
        )
        .bind(Uuid::new_v4().to_string())
        .bind(company_id)
        .bind(keyword.to_lowercase())
        .bind(ledger_id)
        .bind(&timestamp)
        .bind(&timestamp)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Get top ledger suggestions for a keyword
    pub async fn get_suggestions(
        &self,
        company_id: &str,
        keyword: &str,
    ) -> Result<Vec<LedgerSuggestion>, sqlx::Error> {
        let rows = sqlx::query_as::<_, LedgerSuggestion>(
            r#"
            SELECT ls.ledger_id, l.name as ledger_name, ls.frequency
            FROM ledger_suggestions ls
            JOIN ledgers l ON l.id = ls.ledger_id
            WHERE ls.company_id = ? AND ls.keyword = ?
            ORDER BY ls.frequency DESC, ls.last_used_at DESC
            LIMIT 5
            "#,
        )
        .bind(company_id)
        .bind(keyword.to_lowercase())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    /// Get suggestions based on partial keyword match
    pub async fn get_fuzzy_suggestions(
        &self,
        company_id: &str,
        partial_keyword: &str,
    ) -> Result<Vec<LedgerSuggestion>, sqlx::Error> {
        let pattern = format!("%{}%", partial_keyword.to_lowercase());
        
        let rows = sqlx::query_as::<_, LedgerSuggestion>(
            r#"
            SELECT ls.ledger_id, l.name as ledger_name, SUM(ls.frequency) as frequency
            FROM ledger_suggestions ls
            JOIN ledgers l ON l.id = ls.ledger_id
            WHERE ls.company_id = ? AND ls.keyword LIKE ?
            GROUP BY ls.ledger_id, l.name
            ORDER BY frequency DESC
            LIMIT 5
            "#,
        )
        .bind(company_id)
        .bind(&pattern)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }
}

#[derive(Debug, sqlx::FromRow)]
pub struct LedgerSuggestion {
    pub ledger_id: String,
    pub ledger_name: String,
    pub frequency: i32,
}
