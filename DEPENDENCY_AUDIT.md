# Dependency Audit

Audit date: March 31, 2026

This file records the safe dependency pass applied to this repo and the remaining upgrades that should be handled as separate migrations.

## Frontend

### Current

- `@tauri-apps/api`: `^2.10.0`
- `@tauri-apps/cli`: `^2.10.0`
- `next`: `^16.1.0`
- `@testing-library/jest-dom`: `^6.6.3`
- `@testing-library/react`: `^16.0.1`
- `prettier`: `^3.3.3`

### Safe patch/minor upgrade now

- `@tauri-apps/plugin-opener`: `^2.5.2` -> `^2.5.3`
- `autoprefixer`: `^10.4.20` -> `^10.4.27`
- `postcss`: `^8.4.47` -> `^8.5.8`

### Major upgrade, separate migration

- `react`: `^18.3.1` -> `19.2.4`
- `react-dom`: `^18.3.1` -> `19.2.4`
- `@types/react`: `^18.3.5` -> `19.2.x`
- `@types/react-dom`: `^18.3.0` -> `19.2.x`
- `tailwindcss`: `^3.4.14` -> `4.2.x`
- `typescript`: `^5.7.0` -> `6.0.x`
- `eslint`: `^9.15.0` -> `10.1.x`
- `jest`: `^29.7.0` -> `30.3.x`
- `jest-environment-jsdom`: `^29.7.0` -> `30.3.x`
- `@types/jest`: `^29.5.14` -> `30.0.x`
- `lucide-react`: `^0.461.0` -> `1.7.x`
- `@types/node`: `^24.11.0` -> `25.5.x`

## Rust

### Current

- `oauth2`: `5.0.0`
- `sqlx`: `0.8`
- `serde`, `serde_json`, `chrono`, `anyhow`, `async-trait`, `thiserror`, `base64`, `serde_urlencoded`, `dotenvy`, `validator`, `lazy_static`, `regex`, `tracing`, `tracing-subscriber`, `tracing-appender`, `parking_lot`, `uuid`, `once_cell`, `backoff`

### Safe patch/minor upgrade now

- `tauri`: `2.10.0` -> `2.10.3`
- `tauri-plugin-log`: `2.7.1` -> `2.8.0`
- `tauri-plugin-opener`: `2` -> `2.5.3`

### Major upgrade, separate migration

- `reqwest`: `0.12.28` -> `0.13.2`
- `rodio`: `0.17` -> `0.22.2`

### Deferred minor upgrade

- `tokio`: `1.43` -> `1.50.0`

## API Notes

- Keep the Pages Router. `next/router` remains valid for the current app structure.
- Keep Tauri v2 IPC via `@tauri-apps/api/core`.
- The old `next export` CLI step has been removed. Static export now relies on `output: 'export'` plus `next build`.
- Tauri now consumes the static frontend from `out/` via `frontendDist`.

## Verification Notes

- `npm run build` succeeds with Next 16 and exports static pages to `out/`.
- `cargo check` succeeds after the safe Rust dependency bumps.
- `npm test` currently fails because `jest.config.js` references `ts-jest`, but `ts-jest` is not installed.
