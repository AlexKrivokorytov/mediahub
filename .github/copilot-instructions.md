# Copilot Instructions — Media Hub

## Project Overview

**Media Hub** is a cross-platform desktop application built with:

- **Tauri 2** — Rust backend that bridges the OS, system APIs, and the webview
- **Next.js 16 (Pages Router, static export)** — frontend UI rendered inside the webview
- **TypeScript + React 18** — all UI components and page logic
- **Rust (edition 2021)** — all backend logic: auth, database, audio playback, API calls
- **PostgreSQL via `tokio-postgres`** — persistent credential and history storage
- **`rodio`** — audio playback on the Rust side
- **Tailwind CSS 3** — utility-first styling

The frontend lives in `/pages`, `/components`, and `/services/tauri.ts`.  
The backend lives entirely inside `/src-tauri/src/`.

The IPC bridge between frontend and backend uses Tauri `invoke()` calls. The frontend calls a command name (snake_case string), the backend exposes it with `#[tauri::command]`.

---

## Architecture Map

```
media-hub/
├── pages/               # Next.js pages (one per route)
├── components/          # React components
├── services/
│   └── tauri.ts         # All invoke() calls — the ONLY place frontend talks to Rust
├── styles/
│   └── globals.css      # Tailwind base + custom component classes
├── src-tauri/
│   ├── src/
│   │   ├── main.rs      # App entry: registers state, plugins, command handlers
│   │   ├── commands/    # One file per feature domain (spotify, discord, player…)
│   │   ├── services/    # Database, player engine, auth helpers
│   │   └── models/      # Serde structs shared across the app
│   ├── Cargo.toml
│   └── tauri.conf.json  # Window config, capabilities, build hooks
```

---

## Rust Code Rules

### Naming and structure
- Commands go in `src-tauri/src/commands/<domain>.rs` — one domain per file
- Shared data models go in `src-tauri/src/models/`
- Infrastructure (DB, audio engine) goes in `src-tauri/src/services/`
- Every new command file must be declared in `commands/mod.rs` and registered in `main.rs` inside `tauri::generate_handler![]`

### Types and purity
- Use `serde::{Serialize, Deserialize}` on every struct that crosses the IPC boundary
- Prefer named structs over tuples or raw `serde_json::Value` for command inputs/outputs
- Never use `unwrap()` in command handlers — always propagate with `map_err(|e| e.to_string())?`
- Return type for all commands: `Result<T, String>` where `T` is a concrete serializable type
- Never use `HashMap<String, serde_json::Value>` — define real structs
- Functions that do not mutate state must take references, not owned values

### Error handling
- Always use `?` for propagation — no silent `unwrap()` or `expect()` in production paths
- Surface actionable messages: `"Discord API error: status=403, body={}"` not just `"error"`
- For external HTTP calls in commands: propagate the status code and body in the error string
- Never swallow errors with `let _ = ...` unless it is genuinely fire-and-forget (e.g., background env var seeding in `main.rs`)

### State management
- App-wide state is registered with `.manage()` in `main.rs` and injected via `State<'_, T>` in commands
- `Database` is a singleton `State`
- `PlayerHandle` wraps a channel `Sender` — it is `Clone` and cheap to pass around
- `SpotifyAuthMemory` holds in-memory PKCE state between two command calls (begin → complete)

### Async
- All `#[tauri::command]` functions must be `async`
- CPU-blocking work (audio download + decode) runs on a dedicated `std::thread` via `channel()` — never block the tokio runtime
- Use `tokio::spawn` only for I/O tasks; use `std::thread::spawn` for `!Send` rodio objects

### Database pattern
- `Database` wraps a raw `tokio_postgres::Client`
- All DB calls return `anyhow::Result<T>` internally, converted to `String` at the command boundary
- Schema is created idempotently in `Database::new()` via `CREATE TABLE IF NOT EXISTS`
- Credentials use upsert (`ON CONFLICT … DO UPDATE`) — never insert-then-update

### Audio engine
- The `PlayerHandle` communicates via `std::sync::mpsc::channel` with a background `std::thread`
- The background thread owns `OutputStream` and `Sink` — both are `!Send`
- New audio features (queue, crossfade, etc.) go in `services/player.rs` as new `PlayerCmd` variants

---

## TypeScript / React Code Rules

### Component structure
- One component per file in `/components/`
- All Tauri IPC calls go through `services/tauri.ts` — components never call `invoke()` directly
- Props types are defined inline as `type Props = { … }` or as a named type in the same file
- No `any` types — use the types exported from `services/tauri.ts` (e.g., `AnimeEntry`)

### State and effects
- Use `useState` + `useEffect` — no external state library needed yet
- Loading/error states are always modeled explicitly: `const [loading, setLoading] = useState(false)`
- Async event handlers use try/catch and always set error state on failure

### `services/tauri.ts` — the IPC contract
- Every backend command has exactly one corresponding function here
- All functions go through the `call<T>(cmd, payload?)` helper — never call `invoke()` ad-hoc
- Input/output types are defined as exported TypeScript types in this file
- When you add a new Rust command, add its TypeScript wrapper here first, then implement Rust

### Styling
- Use Tailwind utility classes + the custom component classes from `globals.css`:
  - `.card` — surface container
  - `.btn` / `.btn-primary` — buttons
  - `.input` — text inputs
  - `.muted` — secondary text
- Do not add inline styles; do not add new CSS files — extend `globals.css` or `tailwind.config.cjs`

---

## How a Feature Is Added (end-to-end checklist)

When adding any new feature (e.g., a new API integration or UI panel):

1. **Define the Rust structs** in `src-tauri/src/models/` or inside the command file
2. **Write the command(s)** in `src-tauri/src/commands/<domain>.rs`
3. **Register the command** in `commands/mod.rs` (`pub mod <domain>;`) and in `main.rs` (`tauri::generate_handler![…]`)
4. **Add managed state** if needed — register with `.manage()` in `main.rs`
5. **Add the TypeScript wrapper** in `services/tauri.ts`
6. **Build the React component** in `components/`
7. **Wire a page** in `pages/` if needed
8. **Update `tauri.conf.json` capabilities** if the feature needs new permissions

---

## Explaining Code to the Developer

When generating or modifying code, always explain:

- **What** the code does in plain language (one sentence per logical block)
- **Why** a pattern was chosen (e.g., "we use a dedicated thread here because `rodio`'s `Sink` is `!Send`")
- **What would break** if you changed a key decision (e.g., "calling this on the tokio thread would deadlock")
- For Rust: annotate lifetimes, ownership transfers, and `async`/`Send` constraints whenever they are non-obvious
- For TypeScript: note when a type is coming from Rust (via Tauri serialization) vs. purely frontend

---

## Common Patterns to Reuse

### Rust: standard Tauri command shape
```rust
#[tauri::command]
pub async fn my_command(
    request: MyRequest,          // input struct from frontend
    db: State<'_, Database>,     // injected app state
) -> Result<MyResponse, String> {
    let creds = db
        .get_credentials("service")
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Service not authenticated")?;

    // ... do work ...

    Ok(MyResponse { /* fields */ })
}
```

### Rust: HTTP call with error forwarding
```rust
let resp = reqwest::Client::new()
    .get("https://api.example.com/endpoint")
    .bearer_auth(&creds.access_token)
    .send()
    .await
    .map_err(|e| format!("HTTP request failed: {e}"))?;

if !resp.status().is_success() {
    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    return Err(format!("API error: status={status}, body={body}"));
}

let data: MyResponseType = resp.json().await.map_err(|e| e.to_string())?;
```

### TypeScript: adding a new command
```typescript
// In services/tauri.ts

export type MyRequest = {
  field_one: string;
  field_two: number;
};

export type MyResponse = {
  result: string;
};

// Inside tauriService object:
myNewCommand: (req: MyRequest) => call<MyResponse>('my_command', { request: req }),
```

### React: loading/error pattern
```tsx
const [data, setData] = useState<MyResponse | null>(null);
const [loading, setLoading] = useState(false);
const [error, setError] = useState<string | null>(null);

const load = async () => {
  setLoading(true);
  setError(null);
  try {
    setData(await tauriService.myNewCommand({ field_one: 'x', field_two: 1 }));
  } catch (e: unknown) {
    setError(String(e));
  } finally {
    setLoading(false);
  }
};
```

---

## What NOT to Do

- Do not call `invoke()` directly in components — always go through `services/tauri.ts`
- Do not use `unwrap()` or `expect()` in command handlers
- Do not block the tokio runtime with synchronous I/O — use `reqwest` async or offload to a thread
- Do not create new CSS files — use Tailwind or extend `globals.css`
- Do not use `serde_json::Value` as a command return type — define a real struct
- Do not add new pages without a nav entry in `components/Nav.tsx`
- Do not store secrets in the frontend — all tokens live in the PostgreSQL `credentials` table via `Database`
- Do not add default parameter values to functions — all parameters must be explicit
- Do not write multi-mode functions with boolean flag parameters — split into two focused functions

---

## Environment and Build

- **Dev:** `npm run app` → starts Next.js dev server on :3000, then Tauri wraps it
- **Bundle:** `npm run bundle` → `next build` (static export to `/dist`) + `tauri build`
- **Rust target dir:** `target2/` (configured in `.cargo/config.toml` to avoid conflicts with rust-analyzer)
- **Env vars** loaded by `dotenvy` at startup: `DATABASE_URL`, `SPOTIFY_CLIENT_ID`, `SPOTIFY_CLIENT_SECRET`, `SOUNDCLOUD_CLIENT_ID`, `SHIKIMORI_TOKEN`, `DISCORD_BOT_TOKEN`
- Credentials from env vars are seeded into the DB at startup in `main.rs` — the app always reads from DB, never directly from env at runtime

---

## Python Scripts (if added)

If Python utility scripts are added to this project (data migration, tooling, etc.):

- Use `pyproject.toml` for dependency management (not `requirements.txt`)
- Install dependencies into a virtual environment, never globally
- All functions must have type annotations on parameters and return values
- Use `dataclasses` or `pydantic` models instead of plain `dict`
- Raise specific exceptions — never catch `Exception` silently
- No mutable default arguments (`def f(x=[])` is forbidden)
- Prefer `pathlib.Path` over `os.path` string manipulation
- Log with structured fields, not f-string interpolation in the message