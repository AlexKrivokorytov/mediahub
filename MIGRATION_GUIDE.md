# PostgreSQL → MySQL Migration Guide

This document describes the changes made to migrate Media Hub from PostgreSQL to MySQL.

## Summary of Changes

### 1. Database Layer (services/database.rs)
- **Replaced**: `tokio_postgres::Client` → `sqlx::MySqlPool`
- **Schema Updates**:
  - `SERIAL PRIMARY KEY` → `INT AUTO_INCREMENT PRIMARY KEY`
  - `service TEXT` → `service VARCHAR(255)` (fixed-width for Primary Key)
- **Query Binding**: All queries use `?` placeholders instead of `$1, $2, $3...`
- **Upsert Syntax**: `ON CONFLICT ... DO UPDATE` → `ON DUPLICATE KEY UPDATE`
- **Connection**: Now uses connection pooling via `MySqlPoolOptions::new()`

### 2. Dependencies (Cargo.toml)
- **Removed**: `tokio-postgres = "0.7"`
- **Added**: `sqlx = { version = "0.7", features = ["runtime-tokio-native-tls", "mysql"] }`
- **Updated**: `tokio = "1.35"` → `tokio = "1.40"` (latest stable)

### 3. Code Quality Improvements

#### OAuth Pattern Extraction (NEW: services/oauth.rs)
Created centralized OAuth service to reduce code duplication:
- `generate_pkce()` — PKCE challenge/verifier generation
- `generate_state()` — CSRF state token
- `exchange_oauth_code()` — OAuth code to token exchange
- `refresh_token()` — Token refresh with auto-expiration check
- `ensure_access_token()` — Automatic token refresh if expired

**Benefits**: Removes ~150 LOC of duplicate auth logic across Spotify/Discord/SoundCloud/Shikimori commands.

#### Type Safety Improvements
- **SoundCloud** (models/track.rs):
  - Replaced `Vec<serde_json::Value>` → `SoundCloudTracksResponse`
  - Added typed structs: `SoundCloudTrack`, `SoundCloudUser`
  - Better IDE support, compile-time type checking

#### Error Messages
- All HTTP errors now include status code AND response body
- Format: `"API error: status=403, body={actual_error}"`
- Helps debugging auth/permission issues

#### Refactored Code Patterns
- **Spotify commands**: Simplified authentication flows using oauth module
- **API Response parsing**: Extracted helper functions to avoid nested `.get().and_then()` chains
  - `extract_track_info()` in spotify.rs
  - `extract_playlist_name()` in spotify.rs

### 4. Removed Code
- **services/auth.rs** — Unused boilerplate `AuthService` struct (never called)
- Removed from module exports in services/mod.rs

### 5. Configuration
- Created **.env.example** documenting all environment variables
- Database URL format: `mysql://user:password@host:port/database`

## Setup Instructions

### Prerequisites
1. **MySQL 5.7** or later (or MySQL 8.0+ recommended)
2. **Rust 1.70+** with `cargo`
3. **Node.js 18+** for frontend

### Step 1: Set Up MySQL

```bash
# macOS (brew)
brew install mysql
brew services start mysql

# Linux (Ubuntu/Debian)
sudo apt-get install mysql-server
sudo systemctl start mysql

# Windows (WSL or native)
# Download and install from https://dev.mysql.com/downloads/mysql/
```

Create the database:
```bash
mysql -u root -p

CREATE DATABASE media_hub CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
CREATE USER 'media' IDENTIFIED BY 'password';
GRANT ALL PRIVILEGES ON media_hub.* TO 'media'@'localhost';
FLUSH PRIVILEGES;
EXIT;
```

### Step 2: Configure Environment

Copy `.env.example` to `.env` and update:

```bash
cp .env.example .env
```

Edit `.env`:
```
DATABASE_URL=mysql://media:password@localhost:3306/media_hub
SPOTIFY_CLIENT_ID=your_id
SPOTIFY_CLIENT_SECRET=your_secret
# ... other credentials
```

### Step 3: Build and Run

```bash
# Install frontend dependencies
npm install

# Development mode (hot reload)
npm run app

# For production bundle
npm run bundle
```

## Troubleshooting

### "connection refused" on MySQL connection
- Ensure MySQL service is running: `sudo systemctl status mysql`
- Check DATABASE_URL format: `mysql://user:password@host:port/database`
- Default port is 3306

### "unknown database" error
- Verify database was created: `mysql -u media -p -e "SHOW DATABASES;"`
- Ensure user has privileges

### Schema creation fails
- Check MySQL version requirements (5.7+)
- Verify utf8mb4 support in your MySQL installation

### Compilation errors after pulling changes
```bash
cd src-tauri
cargo clean
cargo build
```

## Migration from Existing PostgreSQL Database

If you have existing credentials/history in PostgreSQL:

1. Export data from PostgreSQL:
```sql
-- In PostgreSQL
SELECT * FROM credentials;
SELECT * FROM play_history;
```

2. Insert into MySQL:
```sql
-- In MySQL
INSERT INTO credentials (service, access_token, refresh_token, expires_at)
VALUES ('spotify', 'token_value', NULL, NULL);
```

The schema will be created automatically on first run, but manual data migration may be needed.

## Files Modified

### Core Changes
- `src-tauri/src/services/database.rs` — SQL layer rewrite (sqlx + MySQL)
- `src-tauri/Cargo.toml` — Dependencies update
- `src-tauri/src/main.rs` — OAuth state management

### Code Quality
- `src-tauri/src/services/oauth.rs` — **NEW** OAuth abstraction
- `src-tauri/src/commands/spotify.rs` — Refactored to use oauth module
- `src-tauri/src/models/track.rs` — Added SoundCloud types

### Removed
- `src-tauri/src/services/auth.rs` — Deleted (unused)

### Documentation
- `.env.example` — **NEW** Environment template
- `MIGRATION_GUIDE.md` — This file

## Performance Considerations

### MySQL Connection Pooling
- Default: 5 max connections
- Adjust in `database.rs` if needed: `MySqlPoolOptions::new().max_connections(N)`

### Query Performance
- All credential lookups are by PRIMARY KEY (service), so O(1)
- Play history queries use indexed timestamp if needed

## Next Steps

1. **Test OAuth flows**: Authenticate with each service to verify token storage/refresh works
2. **Verify data persistence**: Ensure credentials are saved/retrieved correctly
3. **Monitor logs**: Check browser console and terminal output for any issues
4. **Backup strategy**: Set up regular MySQL backups if running in production

## Support

If you encounter issues:
1. Check error messages carefully (they now include status codes and response bodies)
2. Enable debug logging: check `target2/debug/media-hub.log`
3. Verify environment variables match your MySQL setup
4. Test MySQL connection manually: `mysql -u media -p -h localhost media_hub`
