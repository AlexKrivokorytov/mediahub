use tauri_plugin_sql::{Migration, MigrationKind};

/// Get all database migrations for SQLite initialization
pub fn get_migrations() -> Vec<Migration> {
    vec![Migration {
        version: 1i64,
        description: "initial_schema",
        sql: include_str!("../../migrations/001_init.sql"),
        kind: MigrationKind::Up,
    }]
}
