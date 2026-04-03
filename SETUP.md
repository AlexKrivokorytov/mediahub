# Media Hub Setup

## Quick Start

```bash
npm install
npm run app
```

`npm run app` runs `setup-path.js` first, then starts the Tauri development flow.

## Required Tools

- Node.js and npm
- Rust and Cargo
- Python
- `yt-dlp`

## Environment Variables

Copy `.env.example` to `.env` and set:

- `YOUTUBE_API_KEY` for YouTube search
- `SHIKIMORI_TOKEN` if you want the optional anime token available

## Useful Commands

```bash
npm run app
npm run dev
npm run build
npm run bundle
npm run lint
npm run format
.\node_modules\.bin\tsc.cmd --noEmit
cargo check --manifest-path src-tauri/Cargo.toml
```

## Windows Notes

- `setup-path.js` helps expose `yt-dlp` from the common Python Scripts directory.
- The Rust app also adds the same Windows path at startup as a fallback.

## Troubleshooting

### `yt-dlp` not found

- Run `npm run app` so the helper script can prepare PATH.
- If needed, add `C:\Users\krivo\AppData\Local\Python\pythoncore-3.14-64\Scripts` to PATH manually.

### TypeScript check

Use the local binary if PowerShell blocks `npx`:

```bash
.\node_modules\.bin\tsc.cmd --noEmit
```

### Rust check

```bash
cargo check --manifest-path src-tauri/Cargo.toml
```
