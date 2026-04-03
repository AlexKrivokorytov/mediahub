# yt-dlp Playback Notes

## What is fixed

The app now handles the two main Windows playback problems:

1. Tauri startup ensures the common Python Scripts directory is added to PATH.
2. The YouTube command falls back to the full `yt-dlp.exe` path if PATH lookup fails.
3. The audio player accepts both remote URLs and local temp files, which keeps YouTube extraction and playback in the same flow.

## Relevant Files

- `setup-path.js`
- `src-tauri/src/main.rs`
- `src-tauri/src/commands/music/mod.rs`
- `src-tauri/src/services/player.rs`

## Verification

```bash
npm run app
```

Then:

1. Open the Music page.
2. Search YouTube.
3. Play a result.

If playback fails, inspect `logs/app.log` or `src-tauri/logs/app.log` depending on the working directory.
