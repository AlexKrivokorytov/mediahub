# Media Hub — Architecture Overview

**Project Type:** Pet project / Learning platform  
**Framework:** Tauri 2.x (Rust backend + Webview frontend)  
**Current LOC:** ~1,500 (backend Rust)  
**Stage:** Early prototype with core services  

---

## Project Map

```
media-hub/
├── Backend (Rust/Tauri)
│   ├── src-tauri/src/
│   │   ├── main.rs                    # Entry point, state management, IPC registration
│   │   ├── commands/                  # IPC command handlers (Tauri bridge)
│   │   │   ├── config.rs              # System status endpoint
│   │   │   ├── spotify.rs             # Spotify authentication & API
│   │   │   ├── shikimori.rs           # Anime tracker API
│   │   │   ├── player.rs              # Audio playback control
│   │   │   └── mod.rs                 # Module exports
│   │   ├── services/                  # Shared infrastructure
│   │   │   ├── database.rs            # PostgreSQL (MySQL during migration)
│   │   │   ├── oauth.rs               # PKCE flow, token exchange
│   │   │   ├── player.rs              # Audio engine (rodio + threading)
│   │   │   ├── logging.rs             # Structured logging (TODO)
│   │   │   └── mod.rs                 # Module exports
│   │   ├── models/                    # Serde structs
│   │   │   ├── track.rs               # Generic Track struct
│   │   │   └── mod.rs                 # Module exports
│   │   └── src-tauri/
│   │       ├── tauri.conf.json        # Window config, capabilities
│   │       └── Cargo.toml             # Dependencies
│   │
│   └── Frontend (Next.js + React)
│       ├── pages/                     # Routes (Next.js pages router)
│       │   ├── index.tsx              # Home page
│       │   ├── music.tsx              # Music library
│       │   ├── anime.tsx              # Anime tracker
│       │   ├── settings.tsx           # User settings
│       │   └── _app.tsx               # Root wrapper
│       ├── components/                # React components
│       │   ├── NowPlaying.tsx         # Current track display
│       │   ├── MusicLibrary.tsx       # Spotify playlists
│       │   ├── AnimeTracker.tsx       # Anime list
│       │   ├── DiscordPanel.tsx       # TODO: Remove or repurpose
│       │   ├── Nav.tsx                # Navigation
│       │   └── layout/
│       │       └── AppShell.tsx       # App container
│       ├── services/
│       │   └── tauri.ts               # IPC client (all invoke calls)
│       ├── styles/
│       │   └── globals.css            # Tailwind + custom components
│       └── tsconfig.json
│
└── Config & Docs
    ├── README.md
    ├── ARCHITECTURE.md                # This file
    ├── .env.example                   # Environment template
    ├── package.json                   # Frontend dependencies
    └── tailwind.config.cjs            # Tailwind config

```

---

## How It Works: IPC Command Flow

Every interaction between frontend and backend follows this pattern:

```
1. React Component (Frontend)
   ↓
   calls: tauriService.spotifyGetPlaylists()

2. services/tauri.ts (IPC Client)
   ↓
   calls: invoke('spotify_get_playlists', { payload })

3. Tauri Bridge
   ↓
   marshals serialized data

4. Rust Backend: #[tauri::command]
   ↓
   async fn spotify_get_playlists(...) -> Result<T, String>

5. Backend returns Result<Playlists, ErrorMessage>
   ↓

6. Frontend receives & displays result
```

**Key rule:** Frontend NEVER calls backend functions directly. Always through `services/tauri.ts`.

---

## Active Services

### `commands/spotify.rs` — Music streaming
- `spotify_authenticate()` — OAuth PKCE flow setup
- `spotify_begin_auth()` — Get authorization URL
- `spotify_complete_auth()` — Exchange code for tokens
- `spotify_get_playlists()` — Fetch user's playlists
- `spotify_get_tracks()` — Get tracks from playlist

**State injection:** Uses `State<Database>` (for credential storage) + `State<OAuthMemory>` (for transient PKCE verifiers)

### `commands/shikimori.rs` — Anime tracker
- `shikimori_authenticate()` — Store API token
- `shikimori_get_anime_list()` — Fetch watched anime

**State injection:** Uses `State<Database>` only

### `commands/player.rs` — Audio playback
- `play_track()` — Download & play audio stream
- `pause_track()` — Stop current playback
- `set_volume()` — Adjust volume (0.0 - 1.0)

**State injection:** Uses `State<PlayerHandle>` (communicates with background audio thread)

### `commands/config.rs` — System status
- `get_config_status()` — Return app version, connected services status

---

## Infrastructure

### `services/database.rs` — PostgreSQL/MySQL abstraction
**Current:** MySQL via sqlx (migration from tokio-postgres)  
**Planned:** PostgreSQL with pgcrypto for token encryption

```rust
Database {
    pool: sqlx::MySqlPool  // Would become sqlx::PostgresPool
}
```

**Key methods:**
- `Database::new()` — Create pool, run migrations
- `save_credentials(UserCredentials)` — Upsert into credentials table
- `get_credentials(service)` — Fetch encrypted tokens
- Schema includes:
  - `credentials` table (service, access_token, refresh_token, expires_at)
  - `audit_logs` table (timestamp, event, context) — TODO: Implement

### `services/oauth.rs` — OAuth abstraction
Centralizes PKCE flow for all services (Spotify, Shikimori, etc.)

```rust
OAuthMemory {
    pkce_verifier: Mutex<Option<String>>,  // PKCE state between calls
    redirect_uri: Mutex<Option<String>>,   // Stored for token exchange
}
```

**Key functions:**
- `generate_pkce_challenge()` — Create code_challenge + verifier
- `exchange_oauth_code()` — POST to /token endpoint
- `refresh_token()` — Refresh expired access_token

### `services/player.rs` — Audio engine
Spawns background thread with audio streamer (rodio crate)

```rust
PlayerHandle {
    sender: Sender<PlayerCmd>  // Thread-safe channel to audio thread
}
```

**Design reason:** `rodio::Sink` is `!Send`, so it lives in a dedicated OS thread. Commands sent via channel.

**Commands:**
- `PlayerCmd::PlayUrl(url)` — Download & play
- `PlayerCmd::Pause` — Pause playback
- `PlayerCmd::SetVolume(f32)` — Adjust volume

---

## State Management

Three types of shared state:

1. **`Database`** — Singleton, persists across requests
   - One PostgreSQL connection pool
   - All credential/history queries go here
   
2. **`PlayerHandle`** — Singleton, bridges to audio thread
   - One audio engine per app lifetime
   - Cloned cheaply into each command handler

3. **`OAuthMemory`** — Singleton, temporary OAuth state
   - Stores PKCE verifier between `*_begin_auth` and `*_complete_auth`
   - FUTURE: Per-service substate when multiple OAuth flows happen simultaneously

---

## Frontend Architecture

### Pages (Next.js)

- **`index.tsx`** — Home / dashboard
- **`music.tsx`** — Spotify integration
  - Shows playlists
  - Current track display
  - Now playing player
  
- **`anime.tsx`** — Shikimori integration
  - Anime watchlist
  - Episode tracking
  
- **`settings.tsx`** — Configuration
  - Service authentication
  - Logout
  
- **`_app.tsx`** — Root wrapper
  - Global providers (if any)
  - App shell layout

### Components

- **`NowPlaying.tsx`** — Now playing widget
- **`MusicLibrary.tsx`** — Playlist browser
- **`AnimeTracker.tsx`** — Anime list
- **`Nav.tsx`** — Navigation bar
- **`DiscordPanel.tsx`** — TODO: Currently unused (may extend Shikimori or remove)
- **`layout/AppShell.tsx`** — Main container

### Services

- **`services/tauri.ts`** — ONE FILE THAT OWNS ALL BACKEND COMMUNICATION
  - All `invoke()` calls happen here
  - Type definitions for request/response types
  - Example pattern:
    ```typescript
    spotifyGetPlaylists: (userId: string) => 
      call<SpotifyPlaylist[]>('spotify_get_playlists', { user_id: userId })
    ```

---

## How Each Service Works

### Spotify Flow

```
1. User clicks "Connect Spotify"
   ↓
2. Frontend calls tauriService.spotifyBeginAuth()
   ↓
3. Backend:
   - Generates PKCE pair (challenge, verifier)
   - Stores verifier in OAuthMemory
   - Returns authorization URL
   ↓
4. Frontend opens URL (redirects to Spotify login)
   ↓
5. User authorizes → redirected to tauri://localhost with code
   ↓
6. Frontend captures code, calls tauriService.spotifyCompleteAuth(code)
   ↓
7. Backend:
   - Retrieves PKCE verifier from OAuthMemory
   - POSTs to Spotify token endpoint
   - Receives access_token + refresh_token
   - Stores encrypted in database
   - Clears PKCE verifier
   ↓
8. Frontend shows "Connected ✓"
```

### Player Flow

```
1. User clicks play on a track
   ↓
2. Frontend calls tauriService.playTrack(trackUrl)
   ↓
3. Backend command receives track URL, sends to PlayerHandle
   ↓
4. PlayerHandle sends message to background audio thread
   ↓
5. Audio thread:
   - Downloads audio file (if HTTP stream)
   - Creates rodio::Source
   - Queues to Sink
   ↓
6. Audio plays, frontend continues responsive
```

---

## Development Commands

```bash
# Install dependencies
npm install

# Start dev (Next.js + Tauri webview)
npm run app

# Build frontend static export
npm run build

# Type-check TypeScript
npm run type-check

# Check Rust compilation
cd src-tauri && cargo check

# Lint Rust code
cd src-tauri && cargo clippy

# Build release bundle
npm run bundle
```

---

## Environment Variables

```bash
# .env file (or loaded from environment)

# PostgreSQL connection (FUTURE)
DATABASE_URL=postgres://user:password@localhost:5432/media_hub

# Spotify OAuth credentials
SPOTIFY_CLIENT_ID=your_client_id
SPOTIFY_CLIENT_SECRET=your_client_secret

# Shikimori token (API access)
SHIKIMORI_TOKEN=your_bearer_token
```

These are loaded via `dotenvy::dotenv()` in `main.rs` and persisted to the database.

---

## Security Current State

⚠️ **To improve (per Phase 1 plan):**

1. **Input validation** — No regex checks on OAuth codes, channel IDs, etc.
2. **Error handling** — Generic errors sometimes expose internal details
3. **Token storage** — Currently **plaintext** in database (needs encryption)
4. **Audit logging** — No automatic event logging (design ready in database schema)
5. **Rate limiting** — No protection against replay/brute-force

✅ **Already in place:**

- OAuth uses PKCE (prevents code interception)
- Secrets never logged
- SQL parameters are bound (no injection)
- Credentials are service-scoped (per integration)

---

## Unused / WIP Components

- **`DiscordPanel.tsx`** — Created but not connected; Discord service was removed
- **`audit_logs` table** — Schema exists, triggers not yet implemented
- **Logging** — No structured logging yet (Phase 3 goal)
- **Decorators** — No Rust macros for validation/logging (Phase 2 goal)

---

## Next Phase: Phase 1 - Security

Focus: Input validation, error handling, security audit

1. Create `src-tauri/src/models/validators.rs` — Trait-based validation
2. Create `src-tauri/src/models/errors.rs` — Structured error type
3. Add `validator` crate to Cargo.toml
4. Review each command for security checklist

---

## Learning Objectives Checklist

After completing phases, you'll have:

✅ Understanding of Tauri IPC patterns  
✅ Experience with async Rust  
✅ Trait-based design (validators, error handling)  
✅ Macros & attributes (validation, logging)  
✅ Structured logging best practices  
✅ OAuth security patterns (PKCE)  
✅ Database abstraction patterns  
✅ Frontend-backend communication  

---

## Key Decisions Made

1. **Tauri over Electron** — Smaller bundle, native performance
2. **PostgreSQL (future)** — JSONB audit logs, pgcrypto encryption, triggers
3. **OAuth PKCE** — Standard for native apps + SPAs
4. **Thread-based audio** — Sync rodio library requires dedicated thread
5. **Simple directory structure** — Flat until >500 LOC per file
6. **Validators as traits** — Reusable validation without macro magic

---

## Questions This Answers

**Q: Where does a new command go?**  
A: Create in `commands/<service>.rs`, export in `commands/mod.rs`, register in `main.rs` tauri::generate_handler!

**Q: How do I add a new OAuth service?**  
A: Define request/response structs, add commands in `commands/new_service.rs`, use `services/oauth.rs` helpers for flow

**Q: Where do I store secrets?**  
A: `services/database.rs` — credentials table, encrypted when PostgreSQL added

**Q: How does the frontend call the backend?**  
A: Only through `services/tauri.ts` — add wrapper around `invoke()` call

**Q: What if a command fails?**  
A: Return `Err(String message)` — message sent to frontend as error response
