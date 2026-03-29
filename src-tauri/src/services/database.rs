use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::mysql::{MySqlPool, MySqlPoolOptions};
use sqlx::Row;

pub struct Database {
    pool: MySqlPool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UserCredentials {
    pub service: String,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<i64>,
}

impl Database {
    pub async fn new() -> Result<Self> {
        let database_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set for MySQL connection");

        // Create connection pool with default options
        let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await?;

        // Initialize schema
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS users (
                id INT AUTO_INCREMENT PRIMARY KEY,
                username TEXT NOT NULL UNIQUE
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
                id INT AUTO_INCREMENT PRIMARY KEY,
                track_id TEXT NOT NULL,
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
             VALUES (?, ?, ?, ?)
             ON DUPLICATE KEY UPDATE
                 access_token = VALUES(access_token),
                 refresh_token = VALUES(refresh_token),
                 expires_at = VALUES(expires_at)",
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
            "SELECT service, access_token, refresh_token, expires_at FROM credentials WHERE service = ?",
        )
        .bind(service)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = row_opt {
            Ok(Some(UserCredentials {
                service: row.get(0),
                access_token: row.get(1),
                refresh_token: row.get(2),
                expires_at: row.get(3),
            }))
        } else {
            Ok(None)
        }
    }
}
