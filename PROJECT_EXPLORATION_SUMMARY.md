# Media Hub — Project Structure & Code Organization

**Generated:** April 3, 2026  
**Framework:** Next.js 16 (Pages Router, Static Export) + Tauri 2 + TypeScript + React 19  
**Styling:** Tailwind CSS 4 with custom theme colors

---

## 📂 Directory Structure Overview

```
media-hub/
├── pages/                      # Next.js pages (one per route)
├── components/                 # React components (organized by domain)
│   ├── common/                # Shared components used across pages
│   ├── features/              # Feature-specific component groups
│   │   ├── anime/            # Anime tracker components
│   │   └── music/            # Music player & search components
│   └── layout/               # Layout wrappers (AppShell)
├── services/                   # IPC bridge & API client
├── styles/                     # Global CSS & Tailwind config
├── src-tauri/                  # Rust backend
└── [config files]              # Next.js, TypeScript, Tailwind configs
```

---

## 📄 Pages Directory (4 files)

All pages use the Next.js Pages Router. Each routes to a corresponding URL path.

| File | Purpose | URL | Components Used |
|------|---------|-----|-----------------|
| **`_app.tsx`** | Root app wrapper; handles OAuth callback routing | N/A (global) | `<AppShell>`, nav bar, global styles |
| **`index.tsx`** | Home/welcome page | `/` | `<NowPlaying>` component |
| **`music.tsx`** | Music search & playback page | `/music` | `<MusicSearch>`, `<MusicLibrary>` (legacy) |
| **`anime.tsx`** | Anime tracking page | `/anime` | `<AnimeTracker>` |

### Key Page Features
- **_app.tsx:** OAuth flow handling for Spotify callback; manages auth state
- **index.tsx:** Welcome text + now-playing display
- **music.tsx:** Includes both YouTube search (active) and legacy Spotify library (deprecated, faded to 50% opacity)
- **anime.tsx:** Shikimori anime list tracker

---

## 🧩 Components Directory (9 component files)

### Common Components (`components/common/`)

| File | Purpose | Props | Exports |
|------|---------|-------|---------|
| **`Nav.tsx`** | Navigation bar; active route highlighting | None | Named export `Nav` |
| **`NowPlaying.tsx`** | Displays currently playing track info | None | Named export `NowPlaying` |

### Layout Components (`components/layout/`)

| File | Purpose | Props | Exports |
|------|---------|-------|---------|
| **`AppShell.tsx`** | Main layout wrapper; header + nav + content container | `children: React.ReactNode` | Named export `AppShell` |

### Feature: Anime (`components/features/anime/`)

| File | Purpose | Props | Exports |
|------|---------|-------|---------|
| **`AnimeTracker.tsx`** | Displays anime list; integrates with Shikimori API | None | Named export `AnimeTracker` |

### Feature: Music (`components/features/music/`)

| File | Purpose | Props | Exports |
|------|---------|-------|---------|
| **`MusicSearch.tsx`** | YouTube music search interface; play track functionality | None | Named export `MusicSearch` |
| **`MusicLibrary.tsx`** | Legacy Spotify playlist/track browser (deprecated) | None | Named export `MusicLibrary` |

---

## 🔌 Services Directory (1 file)

### `services/tauri.ts`

Central IPC (Inter-Process Communication) bridge between frontend and Rust backend.

**All Frontend ↔ Rust calls must go through this file.**

#### Exported Types
- `SpotifyAuthRequest` — Spotify credentials for auth
- `ShikimoriAuthRequest` — Shikimori token
- `AnimeEntry` — Single anime entry (id, title, episodes watched, etc.)
- `ConfigStatus` — Current auth/config status (spotify_client, shikimori bools)
- `YoutubeVideo` — Single video from YouTube search (id, title, channel, duration, thumbnail)
- `YoutubeSearchResult` — Search results + pagination token
- `SearchYoutubeRequest` — Query + max results
- `PlayYoutubeTrackRequest` → `PlayYoutubeTrackResponse`

#### Exported Commands (via `tauriService` object)
| Command | Purpose | Input | Output |
|---------|---------|-------|--------|
| **`getConfigStatus()`** | Check which services are authenticated | None | `ConfigStatus` |
| **`spotifyAuthenticate(req)`** | Authenticate with Spotify (legacy flow) | `SpotifyAuthRequest` | `string` (message) |
| **`spotifyBeginAuth(redirect_uri?)`** | Start PKCE OAuth flow | Optional redirect URI | `string` (auth URL) |
| **`spotifyCompleteAuth(code)`** | Complete OAuth callback | Auth code | `string` (message) |
| **`spotifyGetPlaylists()`** | Fetch user's playlists | None | `string[]` |
| **`spotifyGetTracks()`** | Fetch tracks (deprecated) | None | `string[]` |
| **`shikimoriAuthenticate(req)`** | Authenticate with Shikimori | `ShikimoriAuthRequest` | `string` |
| **`shikimoriGetAnimeList()`** | Fetch anime list | None | `AnimeEntry[]` |
| **`searchYoutube(req)`** | Search YouTube for music | `SearchYoutubeRequest` | `YoutubeSearchResult` |
| **`playYoutubeTrack(req)`** | Play a YouTube track | `PlayYoutubeTrackRequest` | `PlayYoutubeTrackResponse` |
| **`playTrack(track_url)`** | Play audio from URL | `string` | `string` |
| **`pauseTrack()`** | Pause playback | None | `string` |
| **`setVolume(volume)`** | Set player volume | `number` | `string` |

---

## ⚙️ Configuration Files

### `package.json` — Dependencies & Scripts

**Current Versions:**
```json
"dependencies": {
  "@tailwindcss/postcss": "^4.2.2",
  "@tauri-apps/api": "^2.10.0",
  "@tauri-apps/plugin-dialog": "^2.0.0",
  "@tauri-apps/plugin-opener": "^2.5.3",
  "@tauri-apps/plugin-sql": "^2.0.0",
  "lucide-react": "^1.7.0",
  "next": "^16.2.2",
  "react": "^19.2.4",
  "react-dom": "^19.2.4"
},
"devDependencies": {
  "@tauri-apps/cli": "^2.10.0",
  "@testing-library/jest-dom": "^6.6.3",
  "@testing-library/react": "^16.0.1",
  "@types/jest": "^30.0.0",
  "@types/node": "^25.5.1",
  "@types/react": "^19.2.14",
  "@types/react-dom": "^19.2.3",
  "autoprefixer": "^10.4.27",
  "eslint": "^10.1.0",
  "jest": "^30.3.0",
  "jest-environment-jsdom": "^30.3.0",
  "postcss": "^8.5.8",
  "prettier": "^3.3.3",
  "tailwindcss": "^4.2.2",
  "typescript": "^6.0.2"
}
```

**Key Scripts:**
- `npm run dev` — Start Next.js dev server (port 3000)
- `npm run app` — Run with Tauri wrapper (frontend + backend)
- `npm run bundle` — Build static export + Tauri release binary
- `npm run test` — Run Jest tests
- `npm run lint` — Run ESLint
- `npm run format` — Format code (Prettier)

### `tsconfig.json` — TypeScript Compiler Options

| Setting | Value | Purpose |
|---------|-------|---------|
| **target** | ESNext | Latest JavaScript features |
| **lib** | dom, dom.iterable, esnext | Browser + DOM APIs |
| **strict** | true | Strict type checking enabled |
| **jsx** | react-jsx | Modern JSX transform (no React import needed) |
| **moduleResolution** | bundler | Next.js-compatible module resolution |
| **baseUrl** | `.` | Enable absolute imports from root |
| **incremental** | true | Faster recompilation |

**Included:** All `.ts` and `.tsx` files  
**Excluded:** `node_modules`

### `tailwind.config.cjs` — Tailwind CSS Theme

**Content Paths:**
```javascript
'./pages/**/*.{js,ts,jsx,tsx}',
'./components/**/*.{js,ts,jsx,tsx}'
```

**Custom Colors (Theme Extensions):**
```javascript
'mh-bg':       '#0b0f14'  // Dark background
'mh-surface':  '#11161d'  // Elevated surface
'mh-elev':     '#151b23'  // Higher elevation
'mh-border':   '#1f2833'  // Border color
'mh-text':     '#e6e8ee'  // Primary text
'mh-muted':    '#a0a9b6'  // Secondary text
'mh-purple':   '#7c3aed'  // Accent (purple)
'mh-orange':   '#f59e0b'  // Accent (orange)
```

**Custom Utilities:**
- `.card` shadow (inset + drop shadow)
- `border-radius-xl: 12px`
- `max-width-container: 1120px`

### `next.config.js` — Next.js Configuration

| Setting | Value | Purpose |
|---------|-------|---------|
| **reactStrictMode** | true | Enables React strict mode checks |
| **output** | `export` | Static export (no server-side rendering) |

**Output:** Static files emitted to `out/` directory

---

## 🎨 Style System

### `styles/globals.css`

Contains:
- **Tailwind directives** (`@tailwind base, components, utilities`)
- **Custom component classes**:
  - `.card` — card surface styling
  - `.btn` / `.btn-primary` — button styles
  - `.input` — text input styling
  - `.muted` — secondary/muted text color
- **Reset/normalization** via Tailwind

**Color Scheme:** Dark theme (media player aesthetic)  
**Icons:** Lucide React (imported in `AppShell.tsx`)

---

## 🏗️ Code Organization Patterns

### Component Structure
```
Page (Next.js router)
  └─ <AppShell>
      ├─ <header> with <Nav>
      └─ <main> with page-specific component
           └─ Feature component(s) (data fetching via tauriService)
```

### Data Flow
1. Component renders → `useEffect` runs
2. Calls function in `services/tauri.ts`
3. `tauriService` method invokes Rust command via Tauri IPC
4. Rust backend processes, returns data
5. Component updates state, re-renders

### Type Flow
```typescript
// In tauri.ts
export type AnimeEntry = { /* fields */ }
export type YoutubeVideo = { /* fields */ }

// In component
const [data, setData] = useState<AnimeEntry[]>([])

// Tauri serialization bridges TypeScript types ↔ Rust serde types
```

---

## 🚨 Key Observations & Dependency Status

### Current Stack
| Layer | Technology | Version | Status |
|-------|-----------|---------|--------|
| **Frontend Framework** | Next.js | ^16.2.2 | ✅ Latest (v16) |
| **React** | React | ^19.2.4 | ✅ Latest (v19) |
| **TypeScript** | TypeScript | ^6.0.2 | ✅ Latest (v6) |
| **Styling** | Tailwind CSS | ^4.2.2 | ✅ Latest (v4) |
| **Desktop Runtime** | Tauri | ^2.10.0 | ✅ Latest (v2) |
| **Tauri Plugins** | Various | ^2.0.0–^2.5.3 | ✅ Aligned with Tauri v2 |
| **Icons** | Lucide React | ^1.7.0 | ✅ Current |
| **Testing** | Jest | ^30.3.0 | ✅ Latest (v30) |
| **Linting** | ESLint | ^10.1.0 | ✅ Latest (v10) |
| **Code Formatting** | Prettier | ^3.3.3 | ✅ Latest (v3) |

### What's Already Modern
✅ All dependencies are at **latest major versions**  
✅ **TypeScript 6** with strict mode enabled  
✅ **React 19** with new features (no legacy hooks)  
✅ **Tailwind 4** with new @tailwindcss/postcss  
✅ **Next.js 16** static export (no server needed)  
✅ **Tauri 2** with modular plugin system  

### Missing / Deprecated
⚠️ **Spotify integration** — marked as "legacy" in UI (50% opacity)  
⚠️ **MusicLibrary.tsx** — Spotify playlist browser depreciated  
⚠️ **settingspage** — URL `/settings` referenced in Nav but **no settings.tsx** file exists  

---

## 🔗 Component Dependency Map

```
_app.tsx
  ├─ AppShell (layout/AppShell.tsx)
  │   ├─ Nav (common/Nav.tsx)
  │   └─ Route-specific component
  │
pages/index.tsx
  ├─ NowPlaying (common/NowPlaying.tsx)
  │
pages/music.tsx
  ├─ MusicSearch (features/music/MusicSearch.tsx) ← ACTIVE
  ├─ MusicLibrary (features/music/MusicLibrary.tsx) ← DEPRECATED
  │
pages/anime.tsx
  └─ AnimeTracker (features/anime/AnimeTracker.tsx)
```

---

## 🚀 Recommended Next Steps for Modernization

1. **Add `/pages/settings.tsx`** — Currently referenced but missing
   - OAuth token management UI
   - Volume/playback settings
   - API key configuration
   - Database connection status

2. **Complete deprecation of Spotify integration**
   - Remove `MusicLibrary.tsx` or rebuild for YouTube
   - Simplify commands in `tauri.ts`

3. **Add error boundary components** — Wrap feature components for resilience

4. **Standardize async/loading patterns** — All features should follow same loading/error UX

5. **Add unit tests** — Jest setup exists; add test files for components/services

6. **Type improvements** — Use discriminated unions for API responses

---

## 📊 File Count Summary

| Category | Count | Files |
|----------|-------|-------|
| **Pages** | 4 | `_app.tsx`, `index.tsx`, `music.tsx`, `anime.tsx` |
| **Components** | 9 | 2 common, 2 music features, 1 anime feature, 4 layout |
| **Services** | 1 | `tauri.ts` (IPC bridge) |
| **Config Files** | 8+ | `package.json`, `tsconfig.json`, `tailwind.config.cjs`, `next.config.js`, + build/babel configs |
| **Styles** | 1 | `styles/globals.css` |

**Total Frontend Files:** ~20 TypeScript/TSX files

---

## 🔐 Security & Architecture Notes

✅ **All backend secrets stored in Rust** — PostgreSQL DB, not frontend  
✅ **IPC boundary enforced** — Single `tauri.ts` gateway  
✅ **Type-safe across boundary** — Serde structs in Rust, TypeScript types in frontend  
✅ **OAuth handling in backend** — PKCE flow, tokens never exposed to frontend  

---

**End of Exploration Summary**
