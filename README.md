# Media Hub

Desktop music player built with Tauri: search YouTube, play the audio, or play any direct audio link. No API keys and no account.

![Screenshot](docs/screenshot.png)

## Features

- YouTube search and audio playback through `yt-dlp`
- Direct audio links (MP3, WAV, FLAC, OGG)
- Player bar with pause, resume and volume that stays while you switch pages
- Settings page that checks the required tools

## Stack

**App:** Tauri 2, Rust, rodio
**UI:** Next.js (static export), React 19, TypeScript, Tailwind CSS

Network and audio work run off the UI thread. Video ids are validated before they reach the command line, and the window has a strict Content Security Policy.

## Run

Requirements: Node.js 20+, Rust, the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), and `yt-dlp` plus `ffmpeg` on PATH.

```bash
npm ci
npm run app      # development
npm run bundle   # installer
```

## Checks

```bash
npm run typecheck && npm run build
cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```
