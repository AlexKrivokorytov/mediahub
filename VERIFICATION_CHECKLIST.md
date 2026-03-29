# Implementation Verification Checklist

This checklist helps verify that the PostgreSQL → MySQL migration and code refactoring were implemented correctly.

## Pre-Build Verification

### Code Changes
- [x] `src-tauri/Cargo.toml`: tokio updated to 1.40
- [x] `src-tauri/Cargo.toml`: tokio-postgres removed, sqlx added
- [x] `src-tauri/src/services/database.rs`: Complete rewrite for MySQL/sqlx
- [x] `src-tauri/src/services/oauth.rs`: New OAuth abstraction layer created
- [x] `src-tauri/src/services/auth.rs`: Deleted (unused)
- [x] `src-tauri/src/services/mod.rs`: auth removed, oauth added
- [x] `src-tauri/src/commands/spotify.rs`: Refactored to use oauth module
- [x] `src-tauri/src/commands/soundcloud.rs`: Typed responses added
- [x] `src-tauri/src/models/track.rs`: SoundCloud types added
- [x] `src-tauri/src/main.rs`: OAuthMemory imported from services::oauth
- [x] `.env.example`: Created with MySQL connection string example

## Build Steps

### 1. Compile Backend
```bash
cd src-tauri
cargo build
```

Expected: Compiles without errors or warnings (clippy clean)

**Status**: ⏳ Pending (requires Rust environment setup)

### 2. Type Checking
```bash
cd src-tauri
cargo check
```

Expected: No errors, all types resolve correctly

**Status**: ⏳ Pending

### 3. Lint Check
```bash
cd src-tauri
cargo clippy
```

Expected: No warnings (all production code follows guidelines)

**Status**: ⏳ Pending

## Runtime Verification

### 1. Environment Setup

[ ] MySQL service running
[ ] `.env` file created with correct DATABASE_URL
[ ] Database created: `media_hub`
[ ] User created with proper permissions

Test connection:
```bash
mysql -u media -p -h localhost media_hub -e "SHOW TABLES;"
```

Expected output:
```
+-------------------+
| Tables_in_media_hub |
+-------------------+
| credentials       |
| play_history      |
| users             |
+-------------------+
```

### 2. Application Start

```bash
npm run app
```

Expected:
- VS Code displays "Tauri app running" message
- Dev server starts on http://localhost:3000
- Browser dev console has no errors
- Application window opens

**Test Points**:
- [ ] No connection errors to MySQL
- [ ] No "Database not initialized" errors
- [ ] No TypeScript errors in console

### 3. Command Testing

#### Spotify Authentication
[ ] Navigate to Music > Spotify
[ ] Click "Authenticate"
[ ] Verify redirect URL opens (or copy-paste works)
[ ] Complete OAuth flow
[ ] Tokens saved in MySQL:
  ```bash
  mysql -u media -p media_hub -e "SELECT * FROM credentials WHERE service = 'spotify';"
  ```
  Expected: One row with access_token populated

#### Playlist Retrieval
[ ] After Spotify auth, click "Get Playlists"
[ ] Expected: Display list of user's Spotify playlists
[ ] No "unauthorized" errors

#### Track Retrieval
[ ] Click "Get Tracks"
[ ] Expected: Display list of liked tracks
[ ] Format: "Track Name - Artist Name"

#### SoundCloud (if configured)
[ ] Navigate to Music > SoundCloud
[ ] Provide client ID and authenticate
[ ] Click "Get Tracks"
[ ] Expected: Typed response, no "400" or JSON parsing errors

#### Discord (if configured)
[ ] Navigate to Discord
[ ] Provide bot token
[ ] Enter channel ID and test message
[ ] Expected: Message sent successfully to Discord channel

#### Shikimori (if configured)
[ ] Navigate to Anime Tracker
[ ] Provide API token
[ ] Click "Get Anime List"
[ ] Expected: Display anime entries

### 4. Data Persistence

[ ] Restart application
[ ] Spotify token should still be present (no need to re-auth)
[ ] Try calling spotify_get_playlists again
[ ] Expected: Works without re-authenticating (token auto-refreshed if needed)

### 5. Error Handling

[ ] Provide invalid credentials
[ ] Expected: Clear error message with status code (e.g., "API error: status=401, body=...")

[ ] Disconnect MySQL during operation
[ ] Expected: Graceful error, not panic or crash

## Performance Checks

### Database Connection
```bash
# Monitor active connections
while true; do
  mysql -u media -p media_hub -e "SHOW PROCESSLIST;" | grep -i media
  sleep 2
done
```

Expected: Max 5 connections (or configured pool size), no connection leaks

### Query Performance
- [ ] Credential lookup is instant (< 10ms)
- [ ] Playlist retrieval is fast (< 2s for Spotify API call)
- [ ] No N+1 queries or redundant DB calls

## Deployment Verification

### Bundle Build
```bash
npm run bundle
```

Expected: Successful build output, no TypeScript errors, executable created

[ ] Bundle completes without errors
[ ] File size reasonable (~50-200 MB depending on platform)
[ ] Executable runs standalone

### Package Testing
- [ ] Run bundled app from file manager
- [ ] Verify MySQL connection works
- [ ] Test one OAuth flow
- [ ] Verify no console errors

## Rollback Plan

If issues arise, restore PostgreSQL version:

```bash
# Revert Cargo.toml
git checkout src-tauri/Cargo.toml

# Revert database.rs
git checkout src-tauri/src/services/database.rs

# Revert commands and models
git checkout src-tauri/src/commands/spotify.rs
git checkout src-tauri/src/models/track.rs

# Re-run migration
cargo build
```

Or restore to PostgreSQL by running:
```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 postgres:latest
export DATABASE_URL=postgres://postgres:postgres@localhost:5432/media_hub
```

## Sign-Off

- [ ] All build steps passed
- [ ] All runtime verifications passed
- [ ] All commands tested successfully
- [ ] Data persists across restarts
- [ ] Bundle build successful
- [ ] Ready for production deployment

---

**Date Completed**: ___________
**Verified By**: ___________
**Notes**: 
