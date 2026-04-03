use serde::{Deserialize, Serialize};
use tauri_plugin_sql::{Migration, MigrationKind};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserCredentials {
    pub service: String,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<i64>,
}

/// Get all database migrations for SQLite initialization
pub fn get_migrations() -> Vec<Migration> {
    vec![Migration {
        version: 1i64,
        description: "initial_schema",
        sql: include_str!("../../migrations/001_init.sql"),
        kind: MigrationKind::Up,
    }]
}
