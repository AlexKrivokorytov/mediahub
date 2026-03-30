use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::Row;

pub struct Database {
    pool: PgPool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserCredentials {
    pub service: String,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<i64>,
}

impl Database {
    pub async fn new() -> Result<Self> {
        let database_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set for PostgreSQL connection");

        // Create connection pool with default options
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await?;

        // Initialize schema (PostgreSQL syntax)
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS users (
                id SERIAL PRIMARY KEY,
                username VARCHAR(255) NOT NULL UNIQUE
            )",
        )
        .execute(&pool)
        .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS credentials (
                service VARCHAR(255) PRIMARY KEY,
                access_token TEXT NOT NULL,
                refresh_token TEXT,
                expires_at BIGINT
            )",
        )
        .execute(&pool)
        .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS play_history (
                id SERIAL PRIMARY KEY,
                track_id VARCHAR(255) NOT NULL,
                track_title TEXT NOT NULL,
                artist TEXT NOT NULL,
                played_at BIGINT NOT NULL
            )",
        )
        .execute(&pool)
        .await?;

        Ok(Self { pool })
    }

    pub async fn save_credentials(&self, creds: UserCredentials) -> Result<()> {
        sqlx::query(
            "INSERT INTO credentials (service, access_token, refresh_token, expires_at)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (service) DO UPDATE SET
                 access_token = EXCLUDED.access_token,
                 refresh_token = EXCLUDED.refresh_token,
                 expires_at = EXCLUDED.expires_at",
        )
        .bind(&creds.service)
        .bind(&creds.access_token)
        .bind(&creds.refresh_token)
        .bind(&creds.expires_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_credentials(&self, service: &str) -> Result<Option<UserCredentials>> {
        let row_opt = sqlx::query(
            "SELECT service, access_token, refresh_token, expires_at FROM credentials WHERE service = $1",
        )
        .bind(service)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row_opt.map(|row| UserCredentials {
            service: row.get("service"),
            access_token: row.get("access_token"),
            refresh_token: row.get("refresh_token"),
            expires_at: row.get("expires_at"),
        }))
    }
}
