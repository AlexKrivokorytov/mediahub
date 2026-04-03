# Media Hub - Dependency Setup Guide

## Automatic Setup (Recommended)
Simply run:
```bash
npm run app
```

This automatically:
1. ✓ Verifies all system dependencies: Node.js, Rust, Python, yt-dlp
2. ✓ Adds Python/yt-dlp to Windows PATH if needed
3. ✓ Verifies npm packages are installed
4. ✓ Starts the Tauri dev app on http://localhost:3000

---

## System Dependencies

All required system tools are installed:

| Tool | Version | Purpose |
|------|---------|---------|
| Node.js | v25.1.0+ | JavaScript runtime, npm |
| npm | v11.6.2+ | Node package manager |
| Rust | 1.94.1+ | Backend build system |
| Cargo | 1.94.1+ | Rust package manager |
| Python | 3.14.3+ | yt-dlp dependency |
| yt-dlp | 2026.03.17+ | YouTube audio extraction |

---

## Project Dependencies

### Frontend (npm packages)
- React 19.2.4 - UI framework
- Next.js 16.2.2 - Framework & static export
- Tailwind CSS 4.2.2 - Utility styling
- Tauri API 2.10.1 - Desktop integration
- TypeScript 6.0.2 - Type safety

### Backend (Rust)
Auto-managed by Cargo. Key crates:
- `tokio` - Async runtime
- `reqwest` - HTTP client
- `rodio` - Audio playback
- `serde` - Serialization
- `tauri` - Desktop framework
- `tauri-plugin-sql` - SQLite database

See `src-tauri/Cargo.toml` for complete list.

---

## Troubleshooting

### "yt-dlp not found"
Run: `npm run app` (automatically adds to PATH)

Or manually add Windows PATH:
1. Press `Win + I` → Search "environment"
2. Click "Edit system environment variables"
3. Click "Environment Variables"
4. Add to PATH: `C:\Users\krivo\AppData\Local\Python\pythoncore-3.14-64\Scripts`
5. Restart terminal/app

### "npm packages missing"
Run: `npm install`

### "Rust compilation fails"
Make sure Rust is updated:
```bash
rustup update
```

### "Build fails on Windows"
Ensure you have:
- Visual Studio Build Tools (or C++ build tools)
- WebView2 runtime installed

---

## Scripts

```bash
npm run app          # Run development server
npm run build        # Build frontend
npm run bundle       # Create production .exe
npm run setup-env    # Verify all dependencies (runs before app/bundle)
npm run format       # Format code
npm run lint         # Check for errors
```

---

## What the Setup Does

`setup-path.js` runs whenever you:
- `npm run app` (development)
- `npm run bundle` (production build)

It ensures:
1. Node.js is installed
2. npm is available
3. Rust/Cargo is available  
4. Python is installed
5. yt-dlp is installed and accessible
6. npm packages are synchronized with package.json
7. Windows PATH includes Python Scripts directory (for yt-dlp)

---

## First-Time Setup

After cloning the project:

```bash
# This one command sets up everything
npm run app

# OR manually:
npm install              # Install npm packages
rustup update           # Update Rust (if needed)
npm run app             # Start development
```

That's it! Your environment is ready. 🚀
