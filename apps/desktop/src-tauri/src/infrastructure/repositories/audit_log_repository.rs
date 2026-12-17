// Infrastructure Layer - Audit Log Repository
// Phase 1.1: Track all voucher posting operations

use sqlx::SqlitePool;
use chrono::Utc;
use uuid::Uuid;

#[derive(Clone)]
pub struct AuditLogRepository {
    pool: SqlitePool,
}

impl AuditLogRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        entity_type: &str,
        entity_id: &str,
        action: &str,
        old_value: Option<&str>,
        new_value: Option<&str>,
    ) -> Result<(), sqlx::Error> {
        let id = Uuid::new_v4().to_string();
        let timestamp = Utc::now().to_rfc3339();

        sqlx::query(
            r#"
            INSERT INTO audit_logs (
                id, entity_type, entity_id, action, old_value, new_value, timestamp
            ) VALUES (?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(id)
        .bind(entity_type)
        .bind(entity_id)
        .bind(action)
        .bind(old_value)
        .bind(new_value)
        .bind(timestamp)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_by_entity(
        &self,
        entity_type: &str,
        entity_id: &str,
    ) -> Result<Vec<AuditLogEntry>, sqlx::Error> {
        let rows = sqlx::query_as::<_, AuditLogEntry>(
            r#"
            SELECT id, entity_type, entity_id, action, old_value, new_value, timestamp
            FROM audit_logs
            WHERE entity_type = ? AND entity_id = ?
            ORDER BY timestamp DESC
            "#,
        )
        .bind(entity_type)
        .bind(entity_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }
}

#[derive(Debug, sqlx::FromRow)]
pub struct AuditLogEntry {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub action: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub timestamp: String,
}
