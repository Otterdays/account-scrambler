# Account Scrambler

A desktop app for managing and rotating multiple **GitHub** and **Google** accounts, built with [Tauri 2](https://tauri.app), React, and Rust. Accounts are stored locally in SQLite, with per-account session data kept isolated on disk.

> **Status:** v0.1.0 — account management works end-to-end. OAuth uses placeholder client IDs and the embedded browser is not finished yet (see [Known limitations](#known-limitations)).

## Features

- **Accounts tab**
  - Add GitHub / Google accounts (service, email, optional label — defaults to the email)
  - Accounts grouped by service, with session-valid indicator and creation info
  - Switch the active account (only one can be active at a time)
  - Remove an account — deletes both its database row and its on-disk session directory
  - **Login** button per account:
    - *GitHub:* attempts the OAuth device flow, shows a modal with the verification URL and user code (click-to-copy), and opens the verification page in your system browser. Falls back to [github.com/login](https://github.com/login) if the device flow fails (e.g. no valid client ID).
    - *Google:* generates the Google OAuth authorization URL and opens it in your system browser. Falls back to [accounts.google.com/AddSession](https://accounts.google.com/AddSession).
- **Browser tab** — shows the active account and a URL bar. Navigation is currently a placeholder (see [Known limitations](#known-limitations)).
- **Settings tab** — displays the app version (read from the Rust backend) and static security/service info.

## Tech stack

| Layer    | Technology |
|----------|------------|
| Desktop  | Tauri 2 (`tauri`, `tauri-plugin-shell`) |
| Backend  | Rust 2021 — `rusqlite` 0.31 (bundled SQLite), `ring` 0.17, `reqwest` 0.12, `tokio` 1, `serde` / `serde_json`, `chrono`, `uuid`, `dirs` |
| Frontend | React 18.3 + TypeScript 5.5, built with Vite 5.4 |
| Styling  | Hand-written CSS (`src/App.css`), dark GitHub-style theme |

## Prerequisites

- [Node.js](https://nodejs.org/) and npm
- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
- Tauri 2 platform prerequisites for your OS (WebView2 on Windows, Xcode CLT on macOS, WebKitGTK etc. on Linux) — see the [Tauri prerequisites guide](https://v2.tauri.app/start/prerequisites/)

## Getting started

```bash
# Install frontend dependencies
npm install

# Run the desktop app in development (Vite on http://localhost:1420 + Tauri shell)
npm run tauri dev

# Build a release installer / binary for your platform
npm run tauri build
```

Frontend-only workflows (no Tauri shell — Tauri commands will fail outside the app):

```bash
npm run dev      # Vite dev server on port 1420 (strict port)
npm run build    # tsc + vite build → dist/
npm run preview  # preview the production frontend build
```

## How it works

```
React UI ──invoke()──▶ Tauri commands (src-tauri/src/commands.rs)
                            │
                            ├─▶ Database (rusqlite/SQLite, WAL mode)
                            └─▶ SessionManager (JSON files per account)
```

- **Database:** SQLite at `<data_dir>/account-scrambler/accounts.db`, with `accounts` and `app_settings` tables. `data_dir` is the OS data directory (e.g. `%APPDATA%\account-scrambler\` on Windows, `~/Library/Application Support/account-scrambler/` on macOS, `~/.local/share/account-scrambler/` on Linux).
- **Sessions:** stored as plaintext JSON per account under `<data_dir>/account-scrambler/sessions/account_<id>/` (`session.json`, `cookies.json`, `local_storage.json`, plus a `browser_data/` dir).
- **Active account:** `set_active_account` deactivates every other account and stamps `last_used` on the chosen one.
- **Crypto module:** AES-256-GCM encrypt/decrypt helpers exist in `src-tauri/src/accounts/crypto.rs` (via `ring`), but are not yet wired into the account/credential flow.

### Tauri commands

Registered in `src-tauri/src/main.rs`, wrapped on the frontend in `src/services/api.ts`:

| Command | Description |
|---------|-------------|
| `get_accounts` | List all accounts with status (`session_valid`, `last_used`) |
| `add_account` | Add an account (`service`, `email`, `label`) |
| `remove_account` | Delete an account and its session files |
| `set_active_account` / `get_active_account` | Switch / read the active account |
| `launch_browser` | Create the per-account browser data dir (stub) |
| `save_session` / `load_session` | Persist / restore an account's session JSON |
| `navigate_to` | Validates that a URL starts with `http://`/`https://` (stub) |
| `start_github_login` | Start GitHub device flow; returns JSON with `verification_uri`, `user_code`, `expires_in`, `interval` |
| `start_google_login` | Return the Google OAuth authorization URL for an account |
| `open_in_browser` | Open a URL in the system default browser (shell plugin) |
| `get_login_url` | Standard login page URL for `github` / `google` |
| `get_app_version` | App version from the Rust package |

## Project structure

```
.
├── index.html                  # Vite entry page
├── package.json                # frontend scripts & deps
├── vite.config.ts              # Vite config (port 1420, Tauri env prefix)
├── tsconfig.json
├── src/
│   ├── main.tsx                # React entrypoint
│   ├── App.tsx                 # shell: header nav + Accounts / Browser / Settings tabs
│   ├── App.css                 # all UI styles
│   ├── components/
│   │   ├── AccountList.tsx     # add/list/switch/remove accounts, login modal
│   │   ├── BrowserView.tsx     # browser tab (placeholder)
│   │   └── Settings.tsx        # version + static info
│   └── services/
│       ├── api.ts              # typed wrappers around Tauri invoke()
│       └── types.ts            # Account / AccountWithStatus / ServiceType
└── src-tauri/
    ├── tauri.conf.json         # window (1000×700), identifier com.accountscrambler.app, bundling
    ├── Cargo.toml
    ├── capabilities/default.json
    └── src/
        ├── main.rs             # app setup, DB + SessionManager init, command registration
        ├── commands.rs         # Tauri command handlers
        ├── accounts/
        │   ├── model.rs        # Account, SessionData, Cookie, ServiceType types
        │   ├── storage.rs      # SQLite Database (rusqlite)
        │   └── crypto.rs       # AES-256-GCM helpers (not yet integrated)
        └── browser/
            ├── auth.rs         # GitHub device flow + Google OAuth URL/token helpers
            └── session.rs      # per-account session file management
```

## Known limitations

These are placeholders/stubs in the current code — documented here so the README doesn't overstate what works:

- **OAuth client credentials are placeholders.** `src-tauri/src/browser/auth.rs` uses `PLACEHOLDER_CLIENT_ID` / `PLACEHOLDER_CLIENT_SECRET` for both GitHub and Google. Real logins require registering your own OAuth apps and filling these in; until then the UI falls back to opening the standard login pages in your system browser. Token polling/exchange helpers (`poll_github_token`, `exchange_google_code`, `refresh_google_token`) exist but aren't called from any command yet.
- **Embedded browser is not implemented.** The Browser tab validates URLs via `navigate_to` and shows a notice; `launch_browser` only creates the per-account data directory. There is no in-app webview yet.
- **Encryption is not wired up.** `crypto.rs` provides AES-256-GCM functions and the DB has an `encrypted_creds` column, but credentials aren't encrypted through it yet, and session files are stored as plaintext JSON. The "Enabled" badges on the Settings tab are static UI text.
- **Login does not persist sessions.** Clicking Login opens the flow in your system browser; completed logins aren't captured back into the app's per-account session store yet.

## Security note

Account metadata and session JSON live in your OS data directory (see above) in plaintext. Treat that folder like a credentials store, and don't share it.

## Scripts

| Script | Description |
|--------|-------------|
| `npm run dev` | Start Vite dev server (port 1420) |
| `npm run build` | Type-check and build the frontend to `dist/` |
| `npm run preview` | Preview the frontend production build |
| `npm run tauri dev` | Run the Tauri desktop app in development |
| `npm run tauri build` | Build a release binary/installer for your platform |

App identity: `com.accountscrambler.app`, window 1000×700, bundle targets all platforms (`src-tauri/tauri.conf.json`).
