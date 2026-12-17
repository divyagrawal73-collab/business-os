// Infrastructure layer - Database connection management
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use std::path::Path;
use std::fs;

pub struct Database {
    pub pool: SqlitePool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self, sqlx::Error> {
        // Extract database file path and create parent directory if needed
        if let Some(db_path) = database_url.strip_prefix("sqlite:") {
            if let Some(parent) = Path::new(db_path).parent() {
                fs::create_dir_all(parent).expect("Failed to create database directory");
            }
        }

        // Create connection pool
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(database_url)
            .await?;

        // Run migrations
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("Failed to run database migrations");

        tracing::info!("✅ Database connected successfully");
        tracing::info!("✅ Migrations executed successfully");

        Ok(Self { pool })
    }

    pub fn get_pool(&self) -> &SqlitePool {
        &self.pool
    }
}
