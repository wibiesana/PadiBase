# 🌾 PadiBase (Backend-as-a-Service in Rust)

> **Language:** **English** | [Bahasa Indonesia](README_ID.md) | **Changelog:** [CHANGE_LOG.md](CHANGE_LOG.md)

**PadiBase** is a modern Backend-as-a-Service (BaaS) built from scratch in **Rust**. It is designed for high performance, low memory footprint, and ships as a **single executable binary** with an embedded Admin Studio dashboard (`/_padibase/`) and zero external runtime dependencies.

---

## 📚 Table of Contents

1. [Key Features](#-1-key-features)
2. [Download & Quick Start](#-2-download--quick-start)
   - [Download Pre-Compiled Binary](#21-download-pre-compiled-binary)
   - [Extract & Run](#22-extract--run)
   - [First-Time Setup (Admin & `.env`)](#23-first-time-setup-admin--env)
   - [Database Configuration (SQLite, MySQL, MariaDB, PostgreSQL)](#24-database-configuration)
   - [Verify Checksum (Optional)](#25-verify-checksum-optional)
   - [Self-Update to Latest Release](#26-self-update-to-latest-release)
3. [Complete CLI Command Reference](#-3-cli-command-reference)
   - [Server, Setup & Admin](#31-server-setup--admin)
   - [Roles & Table Resources](#32-roles--table-resources)
   - [Auth Methods & MFA (`padibase auth`)](#33-auth-methods--mfa-padibase-auth)
   - [Email Templates (`padibase email`)](#34-email-templates-padibase-email)
   - [Cron, Storage, Migrations & Seed](#35-cron-storage-migrations--seed)
   - [API Collection Export & Self-Update](#36-api-collection-export--self-update)
   - [Environment Safety Matrix](#37-environment-safety-matrix)
4. [Authentication & Multi-Factor Auth (MFA)](#-4-authentication--mfa)
   - [Core Auth Endpoints](#41-core-auth-endpoints)
   - [Multi-Method Auth (Password, Email OTP, OAuth2, TOTP)](#42-multi-method-auth)
   - [Two-Step MFA & `skipForOAuth2`](#43-two-step-mfa--skipforoauth2)
   - [Session Policy (`multi`, `single`, `single_per_device`)](#44-session-policy-multi-single-single_per_device)
5. [Email & SMTP Templates](#-5-email--smtp-templates)
6. [Tables, Records, Relations & Eager Loading](#-6-tables-records-relations--eager-loading)
7. [Security, RBAC & Field Projections](#-7-security-rbac--field-projections)
8. [Realtime SSE](#-8-realtime-sse)
9. [File Storage System](#-9-file-storage-system)
10. [Visual SQL Builder, Transactions & Custom SQL](#-10-visual-sql-builder-transactions--custom-sql)
11. [Server-Side JS Functions (`/api/fn/*`)](#-11-server-side-js-functions)
12. [System Backups & Restore](#-12-system-backups--restore)
14. [Production Deployment (All OS) & Best Practices](#-13-production-deployment-all-os--best-practices)
15. [Build From Source (Optional for Contributors)](#-14-build-from-source-optional-for-contributors)

---

## ⚡ 1. Key Features

- **Multi-Database Engine**: Embedded **SQLite** (WAL mode, zero setup) plus **MySQL**, **MariaDB**, and **PostgreSQL** via `DATABASE_URL`, `.env`, or `--db-url`.
- **Multi-Method Authentication & MFA**: Identity/Password, Public Register toggle (`allowRegister`), **Email OTP**, **OAuth2** (15 built-in presets + custom OIDC with PKCE), **Google Authenticator / TOTP (RFC 6238)**, **2-step MFA** with optional **`skipForOAuth2`**, and configurable **Session Policy** (`multi`, `single`, `single_per_device`).
- **Live Email Templates Editor**: Customize **Welcome**, **Verification**, **OTP Code**, **Forgot Password**, **Password Changed**, and **Admin Created** email subject & HTML body from **Studio UI** or **`padibase email` CLI** with no restart required.
- **Dynamic Tables, Relations & Eager Loading**: Create Base & Auth tables at runtime, automatic physical `FOREIGN KEY` detection, batch eager loading (no N+1), field-level Resource Projections, and optional raw foreign-key hiding (`hideForeignKeys` / `--hide-fk`).
- **Granular RBAC & Security**: **Argon2id** hashing, **JWT** auth, independent `list` vs `all` access rules, and auth rate limiting.
- **Realtime SSE**: Broadcasts `create`, `update`, and `delete` events to subscribed clients via `/api/realtime`.
- **Bucket File Storage**: Isolated storage explorer (local or S3) with drag-and-drop upload, image preview, and XSS-safe download headers.
- **Server-Side JS Functions**: Hot-reloading QuickJS-NG functions in `./padi_functions/*.js` with route overrides, Active Record (`ctx.collection`), pagination, atomic transactions, `ctx.http`, `ctx.crypto`, and Cron scheduling.
- **Embedded Admin Studio**: Single-binary web dashboard served at `/_padibase/`.
- **AI-Ready Context**: Auto-generates TypeScript definitions (`padibase.d.ts`) and Agent Skills (`.agents/skills/padibase/`).
- **Postman Collection Export**: Export all tables or a single table to Postman v2.1.0 format.

---

## 🚀 2. Download & Quick Start

No Rust, Node.js, or compilation needed — just download the pre-compiled single binary for your operating system and run it.

### 2.1 Download Pre-Compiled Binary

Download the latest archive from **[GitHub Releases](https://github.com/wibiesana/padi_baas/releases)**:

| Operating System | Architecture          | File to Download                      |
| ---------------- | --------------------- | ------------------------------------- |
| **Windows**      | x64 (Intel/AMD)       | `padibase-vX.Y.Z-windows-x86_64.zip`  |
| **Windows**      | ARM64                 | `padibase-vX.Y.Z-windows-arm64.zip`   |
| **Linux**        | x64 (Intel/AMD)       | `padibase-vX.Y.Z-linux-x86_64.tar.gz` |
| **Linux**        | ARM64                 | `padibase-vX.Y.Z-linux-arm64.tar.gz`  |
| **macOS**        | Apple Silicon (M1–M4) | `padibase-vX.Y.Z-macos-arm64.tar.gz`  |
| **macOS**        | Intel                 | `padibase-vX.Y.Z-macos-x86_64.tar.gz` |

### 2.2 Extract & Run

**Windows (PowerShell):**

```powershell
Expand-Archive padibase-v0.1.6-windows-x86_64.zip -DestinationPath .\padibase
cd .\padibase
.\padibase.exe serve
```

**Linux / macOS:**

```bash
tar -xzf padibase-v0.1.6-linux-x86_64.tar.gz
chmod +x padibase
./padibase serve
```

_(On macOS, if Gatekeeper blocks the downloaded binary, run `xattr -d com.apple.quarantine ./padibase` once.)_

Open in your browser:

- **Admin Studio:** `http://127.0.0.1:8085/_padibase/`
- **REST API:** `http://127.0.0.1:8085/api/`
- **Health Check:** `GET http://127.0.0.1:8085/api/health`
- **Public App / Static Site (`padi_public`):** `http://127.0.0.1:8085/` _(when `PADI_PUBLIC_ENABLED=true` in `.env`)_

#### Hosting Your Frontend (Same Server or Separate Domain)

You have two flexible options for deploying your frontend (Vue, React, Vite, HTML, etc.):

- **Option A — Same server (`padi_public`):** Serve your built frontend directly from `/` on the same port as PadiBase:
  ```env
  PADI_PUBLIC_ENABLED=true
  PADI_PUBLIC_DIR=./padi_public
  ```
  - When enabled, PadiBase automatically creates `./padi_public/index.html` if missing and serves static files with SPA fallback to `index.html`.
  - Copy your built frontend files (`dist/*`) into `./padi_public/` and open `http://127.0.0.1:8085/`.
  - Avoid dots (`.`) in client-side route parameters (e.g. `/profile/john.doe`), because paths whose last segment contains a dot other than `.html`/`.htm` are treated as static asset requests.

- **Option B — Separate host / domain:** Host your frontend anywhere else (such as Vercel, Netlify, Cloudflare Pages, shared hosting, or another server), point your app's API base URL to your PadiBase server (e.g. `https://api.yourdomain.com`), and allow that origin in `.env`:
  ```env
  CORS_ALLOWED_ORIGINS=https://app.yourdomain.com
  ```

### 2.3 First-Time Setup (Admin & `.env`)

You can run the interactive setup wizard before starting the server (or `serve` will run it automatically if `.env` does not exist):

```bash
padibase init
```

Or create the first superuser directly:

- Open `http://127.0.0.1:8085/_padibase/` and complete **Create First Superuser**, **or**
- Run from the terminal:
  ```bash
  padibase admin create admin@example.com "StrongPassword123!"
  ```

### 2.4 Database Configuration

By default, PadiBase uses embedded **SQLite** at `./padi_data/data.db` with zero setup.

To use an external database, pass `--db-url` or configure `.env`:

```bash
# MySQL / MariaDB
padibase serve --db-url "mysql://root:password@127.0.0.1:3306/PadiBase"
padibase serve --db-url "mariadb://root:password@127.0.0.1:3306/PadiBase"

# PostgreSQL
padibase serve --db-url "postgres://postgres:password@127.0.0.1:5432/PadiBase"
```

```env
APP_ENV=development    # development | production
DB_DRIVER=sqlite       # sqlite | mysql | mariadb | pgsql | postgres
DB_HOST=127.0.0.1
DB_PORT=3306
DB_DATABASE=PadiBase
DB_USERNAME=root
DB_PASSWORD=secret
```

### 2.5 Verify Checksum (Optional)

Each GitHub Release includes `SHA256SUMS.txt`:

```bash
# Linux / macOS
sha256sum -c SHA256SUMS.txt --ignore-missing
```

```powershell
# Windows (PowerShell)
Get-FileHash .\padibase-v0.1.6-windows-x86_64.zip -Algorithm SHA256
```

### 2.6 Self-Update to Latest Release

```bash
# Check if a newer release is available
padibase update --check

# Automatically back up current binary and install the latest release
padibase update
```

---

## 🖥️ 3. CLI Command Reference

Run all commands using the downloaded binary (`padibase` on Linux/macOS, or `.\padibase.exe` on Windows).

### 3.1 Server, Setup & Admin

```bash
# Interactive setup wizard (.env, database driver, first superuser)
padibase init

# Start server
padibase serve --http 127.0.0.1:8085 --dir ./padi_data

# Refresh running server caches (tables, settings, cron, JS functions, AI context) without restarting
padibase refresh

# Manage Realtime SSE per table or globally (run `padibase refresh` afterward)
padibase realtime status
padibase realtime off posts
padibase realtime off --all
padibase realtime on --all

# Manage Blameable Behaviour (created_by / updated_by) per table or globally (run `padibase refresh` afterward)
padibase blameable status
padibase blameable off posts
padibase blameable off --all
padibase blameable on --all

# Create or update a superuser account
padibase admin create admin@example.com "StrongPassword123!"

# Print installed version
padibase version
```

### 3.2 Roles & Table Resources

```bash
# RBAC roles
padibase role list
padibase role add manager
padibase role remove manager

# Table resource projection & relation mode
padibase resource get posts
padibase resource set posts --mode custom
padibase resource set posts --mode custom --fields "id,title" --hide-fk true
```

### 3.3 Auth Methods & MFA (`padibase auth`)

> **Development mode only (`APP_ENV=development`).** All changes are saved directly into `_tables.options.authOptions` and mask `clientSecret` by default.

```bash
# Inspect current authOptions (add --reveal-secrets to unmask OAuth2 secrets)
padibase auth show --table users

# Toggle public registration (POST .../register) & require email verification
padibase auth register --table users --enable
padibase auth register --table users --require-verification true
padibase auth register --table users --disable

# Identity / Password login & allowed identity columns
padibase auth password --table users --enable --identity-fields email,username
padibase auth password --table users --disable

# Email OTP options (duration: 30..=3600s, length: 4..=8 digits)
padibase auth otp --table users --enable --duration 180 --length 6

# Google Authenticator / TOTP options
padibase auth totp --table users --enable --issuer "MyApp"

# OAuth2 toggle & provider management (built-in preset URLs auto-fill)
padibase auth oauth2 --table users --enable
padibase auth oauth2-set google --table users --client-id "..." --client-secret "..."
padibase auth oauth2-set github --table users --client-id "..." --client-secret "..." --pkce true
padibase auth oauth2-remove github --table users

# MFA (2FA) options (requires at least 2 distinct enabled auth methods)
padibase auth mfa --table users --enable --duration 1800

# MFA with standalone OAuth2 bypass (password requires OTP/TOTP, Google/GitHub logs in directly)
padibase auth mfa --table users --enable --duration 1800 --skip-for-oauth2 true

# Disable OAuth2 bypass (require 2 factors for ALL methods again)
padibase auth mfa --table users --skip-for-oauth2 false

# Session policy (concurrent login control: multi | single | single_per_device)
padibase auth session --table users --mode single_per_device
padibase auth session --table users --mode single
padibase auth session --table users --mode multi
```

### 3.4 Email Templates (`padibase email`)

> **Development mode only (`APP_ENV=development`).** Stored in system settings (`email_templates`) and applied immediately without restart.

Valid template keys: `welcome`, `verification`, `otp`, `forgot_password`, `password_changed`, `admin_created`.

```bash
# List all templates and their status (DEFAULT / CUSTOM)
padibase email show

# View full subject & HTML body for one template
padibase email show otp

# Update subject only (keeps current HTML body)
padibase email set welcome --subject "Selamat datang di {appName}!"

# Update subject & inline HTML body
padibase email set otp --subject "Kode Login {APP_NAME}" --body "<h2>{OTP_CODE}</h2><p>Berlaku {EXPIRES_LABEL}</p>"

# Update HTML body from an HTML file
padibase email set verification --body-file ./templates/verify.html

# Reset one template or all templates back to built-in defaults
padibase email reset otp
padibase email reset all
```

### 3.5 Cron, Storage, Migrations & Seed

```bash
# Cron jobs
padibase cron list
padibase cron add daily-cleanup -s "0 0 * * *" -t sql
padibase cron enable daily-cleanup
padibase cron disable daily-cleanup
padibase cron run daily-cleanup
padibase cron remove daily-cleanup

# Storage inspection (local & S3)
padibase storage info
padibase storage list
padibase storage list avatars
padibase storage read avatars/example.png

# Schema migrations (development only)
padibase migrate make add_products_table
padibase migrate

# Context-aware mock data seeding (development only)
padibase seed products --count 10
padibase seed users --count 5 --fresh
```

### 3.6 API Collection Export & Self-Update

```bash
# Export Postman v2.1.0 API collection (development only; Admin & Schema folders excluded by default)
padibase api-collection --force
padibase api-collection --collection users --force
padibase api-collection --include-admin --force
padibase api-collection --output ./my_collections --base-url "http://127.0.0.1:8085"

# Check / install latest GitHub release
padibase update --check
padibase update
```

### 3.7 Environment Safety Matrix

| Command                               | Environment       | Notes                                                           |
| ------------------------------------- | ----------------- | --------------------------------------------------------------- |
| `serve`, `version`, `admin create`    | **Dev & Prod**    | Production refuses to boot if `JWT_SECRET` < 32 chars.          |
| `role`, `resource`, `cron`, `storage` | **Dev & Prod**    | Safe operational commands.                                      |
| `init`                                | **Initial Setup** | Overwriting an existing `.env` is blocked in production.        |
| `auth`                                | **Dev Only**      | Modifies `_tables.options.authOptions`; blocked in prod.        |
| `email`                               | **Dev Only**      | Modifies `email_templates` in system settings; blocked in prod. |
| `migrate`, `seed`, `api-collection`   | **Dev Only**      | Blocked when `APP_ENV=production`.                              |

---

## 🔐 4. Authentication & MFA

### 4.1 Core Auth Endpoints

Shortcut `/api/auth/*` routes target the default `users` auth table; replace with `/api/:authTable/*` or `/api/collections/:authTable/*` for any other auth table.

| Method         | Endpoint                                  | Description                                                                                  |
| -------------- | ----------------------------------------- | -------------------------------------------------------------------------------------------- |
| `GET`          | `/api/auth/methods`                       | Discover enabled methods & public OAuth2 providers (never exposes `clientSecret`)            |
| `POST`         | `/api/auth/register`                      | Register a new user (controlled by `authOptions.allowRegister`, independent of `createRule`) |
| `POST`         | `/api/auth/login`                         | Login with `identity` / `email` / `username` + `password`                                    |
| `POST`         | `/api/auth/forgot-password`               | Request password reset token                                                                 |
| `POST`         | `/api/auth/reset-password`                | Reset password with one-time token                                                           |
| `POST`         | `/api/auth/change-password`               | Change password for authenticated user                                                       |
| `GET`          | `/api/auth/me`                            | Get current user profile                                                                     |
| `POST`         | `/api/auth/refresh`                       | Refresh JWT token                                                                            |
| `POST`         | `/api/auth/logout`                        | Logout / clear current auth session                                                          |
| `POST`         | `/api/auth/request-verification`          | Send email verification link/token to user                                                   |
| `GET` / `POST` | `/api/auth/confirm-verification`          | Confirm user email address using verification token                                          |
| `POST`         | `/api/admins/users/:id/verify`            | _(Admin)_ Manually mark a user as verified                                                   |
| `POST`         | `/api/admins/users/:id/send-verification` | _(Admin)_ Send verification email to a user                                                  |

### 4.2 Multi-Method Auth

| Method                          | Endpoints                                                                                                                                                       | Key Payload / Notes                                                                                                                                                                                                                                                                                            |
| ------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Email OTP**                   | `POST /api/auth/request-otp`<br>`POST /api/auth/auth-with-otp`                                                                                                  | `{ "email": "..." }` → `{ "otpId", "expiresIn" }`<br>`{ "otpId": "...", "password": "123456", "mfaId"?: "..." }`                                                                                                                                                                                               |
| **OAuth2**                      | `POST /api/auth/auth-with-oauth2`                                                                                                                               | `{ "provider": "google", "code": "...", "redirectUrl": "...", "codeVerifier"?: "...", "mfaId"?: "..." }`<br>15 built-in presets: `apple`, `google`, `microsoft`, `yandex`, `facebook`, `github`, `gitlab`, `bitbucket`, `discord`, `twitter`, `spotify`, `slack`, `twitch`, `linkedin`, `kakao` + custom OIDC. |
| **TOTP (Google Authenticator)** | `GET /api/auth/totp/status`<br>`POST /api/auth/totp/setup`<br>`POST /api/auth/totp/confirm`<br>`POST /api/auth/totp/disable`<br>`POST /api/auth/auth-with-totp` | Pure-Rust RFC 6238 (6 digits, 30s window, ±30s skew, replay protection). Render `otpauthUrl` as a QR code during enrollment.                                                                                                                                                                                   |

### 4.3 Two-Step MFA & `skipForOAuth2`

- When **`mfa.enabled = true`**, completing factor 1 returns **`401 Unauthorized`**:
  ```json
  {
    "code": 401,
    "message": "Multi-factor authentication is required. Complete a second distinct auth method with this mfaId.",
    "mfaId": "abc123...",
    "expiresIn": 1800,
    "firstMethod": "password"
  }
  ```
- Submit a **different** enabled method (`otp`, `totp`, `oauth2`, or `password`) including `"mfaId": "abc123..."` to consume the single-use `_mfas` session and receive the JWT token.
- **`mfa.skipForOAuth2`** (default `true`):
  - When **`true`**, standalone OAuth2 logins (e.g., Google/GitHub **without** `mfaId`) sign in immediately without requiring a second factor, while email/password logins still require MFA (OTP or TOTP).
  - Explicitly passing `mfaId` to `auth-with-oauth2` still validates MFA step 2 as normal.

```javascript
// JavaScript example: Password -> Email OTP (with optional OAuth2 direct login)
const loginRes = await fetch("http://127.0.0.1:8085/api/auth/login", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ identity: "user@example.com", password: "secret" }),
});
const loginData = await loginRes.json();

if (loginRes.status === 401 && loginData.mfaId) {
  // Step 2A: Request Email OTP
  const otpRes = await fetch("http://127.0.0.1:8085/api/auth/request-otp", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ email: "user@example.com" }),
  });
  const { otpId } = await otpRes.json();

  // Step 2B: Verify OTP with mfaId
  const verifyRes = await fetch(
    "http://127.0.0.1:8085/api/auth/auth-with-otp",
    {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        otpId,
        password: "123456",
        mfaId: loginData.mfaId,
      }),
    },
  );
  const session = await verifyRes.json(); // { token, record }
}
```

### 4.4 Session Policy (`multi`, `single`, `single_per_device`)

Control concurrent logins per auth table via **Studio → Tables → API & Rules → Settings → Session Policy** or the CLI (`padibase auth session --table users --mode <mode>`):

- **`multi`** *(default)*: Unlimited concurrent active sessions across browsers and devices.
- **`single`**: Only **1 active session** allowed globally across all devices. Logging in on a new device automatically revokes all previous sessions.
- **`single_per_device`**: Only **1 active session per device channel** (e.g. `web`, `mobile`, `desktop`, `tablet`, or any custom channel sent via the `deviceType` field in the login JSON body or the `X-Device-Type` HTTP header). Logging in on a second browser revokes only the previous `web` session while keeping `mobile` logged in.
- **Logout & Password Changes**: `POST /api/auth/logout` revokes only the current channel when using `single_per_device`, while `change-password` and `reset-password` always revoke **all** active channels.

---

## 📧 5. Email & SMTP Templates

- **SMTP connection** (`SMTP_ENABLED`, `SMTP_HOST`, `SMTP_PORT`, `SMTP_USERNAME`, `SMTP_PASSWORD`, `SMTP_ENCRYPTION`, `SMTP_FROM_NAME`, `SMTP_FROM_ADDRESS`) is configured strictly in `.env` and requires a server restart to apply.
- **Email templates** (`email_templates` in system settings) can be edited live in **Studio → Settings → Mail & SMTP → Email Templates** or via **`padibase email`** CLI (no restart required).

| Template Key       | Purpose               | Available Variables                                          |
| ------------------ | --------------------- | ------------------------------------------------------------ |
| `welcome`          | New user registration | `{appName}`, `{appUrl}`, `{name}`, `{email}`, `{collection}` |
| `verification`     | Email verification    | `{appName}`, `{appUrl}`, `{email}`, `{token}`, `{verifyUrl}` |
| `otp`              | One-time login code   | `{APP_NAME}`, `{EMAIL}`, `{OTP_CODE}`, `{EXPIRES_LABEL}`     |
| `forgot_password`  | Password reset token  | `{appName}`, `{appUrl}`, `{email}`, `{token}`                |
| `password_changed` | Password change alert | `{appName}`, `{appUrl}`, `{email}`, `{date}`                 |
| `admin_created`    | New admin notice      | `{appName}`, `{appUrl}`, `{email}`                           |

**Studio editor controls:**

- **Insert variable** chips to append placeholders into the HTML body.
- **Load Example** loads the built-in default template into the editor without saving.
- **Reset to Default** deletes the custom override and restores the built-in template.
- **Send Test Email** (`POST /api/settings/test-email`) previews `test`, `welcome`, `verification`, `otp`, `forgot_password`, `password_changed`, or `admin_created`.

---

## 📦 6. Tables, Records, Relations & Eager Loading

### Table Management (Admin)

- `GET /api/tables` — List all tables
- `POST /api/tables` — Create a table (auto-creates SQL table)
- `GET /api/tables/:name_or_id` — Inspect table schema
- `PATCH /api/tables/:name_or_id` — Update table schema
- `DELETE /api/tables/:name_or_id` — Drop table

### Dynamic Record CRUD

- `GET /api/tables/:table/records?page=1&perPage=30&sort=-created` — Paginated list
- `GET /api/tables/:table/records/all` (or `GET /api/:table/all`) — Unpaginated list
- `POST /api/tables/:table/records` — Create record
- `GET /api/tables/:table/records/:id` — Get single record
- `PATCH /api/tables/:table/records/:id` — Update record
- `DELETE /api/tables/:table/records/:id` — Delete record

### Relations & Eager Loading (No N+1)

- Detected natively from physical `FOREIGN KEY` constraints or `*_id` naming convention.
- Batch-loaded using a single `WHERE id IN (...)` query per relation.
- Control per request:
  - `?with=user,category` — Load specific relations
  - `?with=*` or `?auto_load=true` — Load all relations
  - `?with=none` or `?auto_load=false` — Disable relation loading
- `ON DELETE` behavior when adding a `relation` field:
  - **Required (`NOT NULL`)**: `ON DELETE CASCADE`
  - **Optional (Nullable)**: `ON DELETE SET NULL`

---

## 🔒 7. Security, RBAC & Field Projections

- **Default mutations (`create`, `update`, `delete`)** require authentication (`@request.auth.id != ""`). Anonymous calls return `401 Unauthorized`.
- **Independent `list_rule` vs `all_rule`**: Keep paginated reads public while restricting bulk `/all` endpoints to authenticated users or admins.
- **Role expressions**: `@request.auth.role = 'admin'`, `@request.auth.role in ['admin', 'manager']`, or shortcut `admin, user`.
- **Owner rule**: `id = @request.auth.id` or `user_id = @request.auth.id`.
- **Server-side Field Projections**: Configure exposed columns per endpoint (`list`, `all`, `view`) inside **API Endpoints & Rules**; unexposed columns are never returned even if requested with `?fields=...`.
- **Auth Rate Limiting**: Automatically covers login, register, OTP, OAuth2, and TOTP endpoints.

---

## ⚡ 8. Realtime SSE (via JS/TS SDK)

Install the official PadiBase JS/TS SDK:

```bash
npm install padibase
```

```javascript
import PadiBase from "padibase";

const padi = new PadiBase("http://127.0.0.1:8085");

// Subscribe to all events on a table (SSE: GET /api/realtime)
const unsubAll = padi.table("posts").subscribe("*", (e) => {
  console.log(e.action, e.record);
});

// Subscribe to a single record
const unsubOne = padi.table("posts").subscribe("105", (e) => {
  console.log("Updated:", e.record);
});

// Unsubscribe
unsubOne();
```

---

## 📁 9. File Storage System

- Supports **Local** (`padi_data/storage/`) and **S3-compatible** storage drivers (`STORAGE_DRIVER=local|s3`).
- Upload size limit controlled by `MAX_UPLOAD_MB` (default `50` MB).
- Directory traversal protection, UUID prefixing, active-content XSS headers (`Content-Security-Policy: default-src 'none'; sandbox`, `X-Content-Type-Options: nosniff`), and automatic cleanup on record update/delete.
- **Upload via `multipart/form-data`:**

  ```javascript
  const formData = new FormData();
  formData.append("name", "Budi Santoso");
  formData.append("avatar", fileInput.files[0]);

  await fetch("http://127.0.0.1:8085/api/tables/teachers/records", {
    method: "POST",
    headers: { Authorization: `Bearer ${token}` },
    body: formData,
  });
  ```

- **Bucket & storage listing endpoints:**
  - `GET /api/storage` — Overview of buckets and stored files
  - `GET /api/storage/buckets` / `POST /api/storage/buckets` — List or create buckets
  - `GET /api/storage/files` — List stored files across buckets
- **Dedicated file endpoints:**
  - `POST /api/files/:table/:record_id`
  - `GET /api/files/:table/:record_id/:filename` (`?download=1` to force download, `?token=...` for protected files)
  - `DELETE /api/files/:table/:record_id/:filename`

---

## 🛠️ 10. Visual SQL Builder, Transactions & Cron REST API

- **Atomic Multi-Step Transactions:** `POST /api/transactions` (alias: `POST /api/batch`) executes `create`, `update`, `delete`, or `sql` inside one `BEGIN ... COMMIT` / `ROLLBACK` transaction:
  ```json
  {
    "operations": [
      {
        "type": "create",
        "table": "orders",
        "data": { "customer_id": 1, "total": 150000 }
      },
      {
        "type": "sql",
        "query": "UPDATE products SET stock = stock - 1 WHERE id = ?",
        "params": [10]
      }
    ]
  }
  ```
- **Parameterized SQL (Admin only):** `POST /api/sql` (aliases: `POST /api/sql/query`, `POST /api/sql/execute`).
- **Cron Jobs REST API (Admin only):**
  - `GET /api/cron/jobs` / `POST /api/cron/jobs` — List or create scheduled jobs
  - `PATCH /api/cron/jobs/:id` / `DELETE /api/cron/jobs/:id` — Update or delete a job
  - `POST /api/cron/jobs/:id/run` — Trigger a job immediately
- **Visual SQL Builder** inside `/_padibase/`: Supports `SELECT DISTINCT`, `JOIN`s (auto-detect relations + nested `JSON_OBJECT(...)` output), `COUNT`/`SUM`/`AVG`/`MIN`/`MAX`/`COALESCE`/`ROUND`/`GROUP_CONCAT`, `GROUP BY`, `HAVING`, and 1-click conversion into a **Server-Side JS Function**.

---

## ⚡ 11. Server-Side JS Functions (`/api/fn/*`)

Create any `.js` file in `./padi_functions/`. PadiBase hot-reloads it automatically via QuickJS-NG with zero recompilation.

### `config` Fields (`PadiFunctionConfig`)

| Field         | Type       | Description                                                                            |
| ------------- | ---------- | -------------------------------------------------------------------------------------- |
| `methods`     | `string[]` | Allowed HTTP methods, e.g. `["GET"]`, `["POST", "PATCH"]`                              |
| `rule`        | `string`   | Access rule: `"public"`, `'@request.auth.id != ""'`, `"admin"`, or any RBAC expression |
| `route`       | `string`   | Optional custom route or built-in override (e.g. `"/api/orders/summary/:status"`)      |
| `description` | `string`   | Short description shown in Studio & Postman exports                                    |
| `timeoutMs`   | `number`   | Optional execution timeout in milliseconds                                             |

### `ctx` Context API Reference

| Object / Method                     | Available Methods                                                                                                                                                                                                                                                                                                                              |
| ----------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ctx.table(name)`                   | Fluent query & Active Record: `.where()`, `.sort()` / `.orderBy()`, `.expand()` / `.with()`, `.fields()` / `.select()`, `.raw()`, `.realtime()`, `.page()`, `.perPage()`, `.limit()`, `.skipTotal()`, `.list()`, `.get()`, `.getOne()` / `.findById()`, `.first()`, `.count()`, `.create()`, `.update()`, `.save()`, `.delete()` / `.remove()` |
| `ctx.db`                            | `.query()`, `.queryOne()`, `.execute()`, `.paginate(sql, params, page, perPage)`, `.transaction((tx) => ...)`                                                                                                                                                                                                                                  |
| `ctx.http`                          | `.request(method, url, opts)`, `.get()`, `.post()`, `.put()`, `.patch()`, `.delete()`                                                                                                                                                                                                                                                          |
| `ctx.crypto`                        | `.hmacSha256(secret, data)`, `.sha256(data)`, `.uuid()`                                                                                                                                                                                                                                                                                        |
| `ctx.cache`                         | `.get(key)`, `.set(key, val, ttlSeconds?)`, `.del(key)`, `.delPrefix(prefix)`, `.remember(key, ttlSeconds, fn)`, `.isRedis()`                                                                                                                                                                                                                  |
| `ctx.auth`                          | Authenticated user/admin object or `null`                                                                                                                                                                                                                                                                                                      |
| `ctx.env(key, fallback?)`           | Read environment variable from `.env`                                                                                                                                                                                                                                                                                                          |
| `ctx.log(...args)`                  | Write structured log output                                                                                                                                                                                                                                                                                                                    |
| `ctx.json(data, status?, headers?)` | Return JSON response                                                                                                                                                                                                                                                                                                                           |
| `ctx.error(message, status?)`       | Return JSON error response                                                                                                                                                                                                                                                                                                                     |

### Example 1: `GET` with `ctx.db.paginate`

```javascript
// padi_functions/orders_summary.js
export const config = {
  methods: ["GET"],
  rule: '@request.auth.id != ""',
  route: "/api/orders/summary/:status",
  description: "Paginated orders summary by status",
};

export default function (req, ctx) {
  const status = req.params.status || "paid";
  const page = Number(req.query.page || 1);

  const data = ctx.db.paginate(
    "SELECT id, total, status, created FROM orders WHERE status = ? ORDER BY created DESC",
    [status],
    page,
    20,
  );

  return ctx.json({ status, ...data });
}
```

### Example 2: `POST` with `ctx.db.transaction` & `ctx.table`

```javascript
// padi_functions/create_order.js
export const config = {
  methods: ["POST"],
  rule: '@request.auth.id != ""',
  description: "Create order and decrement product stock atomically",
};

export default function (req, ctx) {
  const { product_id, qty } = req.body || {};
  if (!product_id || !qty || qty <= 0) {
    return ctx.error("Invalid product_id or qty", 400);
  }

  const order = ctx.db.transaction((tx) => {
    const product = tx.table("products").getOne(product_id);
    if (!product || product.stock < qty) {
      throw new Error("Insufficient stock");
    }
    tx.table("products").update(product_id, { stock: product.stock - qty });
    return tx.table("orders").create({
      user_id: ctx.auth.id,
      product_id,
      qty,
      total: product.price * qty,
      status: "pending",
    });
  });

  return ctx.json({ order }, 201);
}
```

### Example 3: Webhook Signature (`ctx.crypto`) + External Call (`ctx.http`)

```javascript
// padi_functions/payment_webhook.js
export const config = {
  methods: ["POST"],
  rule: "public",
  description: "Verify HMAC-SHA256 webhook signature and notify Slack",
};

export default function (req, ctx) {
  const secret = ctx.env("WEBHOOK_SECRET");
  const signature = req.headers["x-signature"] || "";
  const expected = ctx.crypto.hmacSha256(
    secret,
    JSON.stringify(req.body || {}),
  );

  if (signature !== expected) {
    return ctx.error("Invalid signature", 401);
  }

  const webhookUrl = ctx.env("SLACK_WEBHOOK_URL");
  if (webhookUrl) {
    ctx.http.post(webhookUrl, {
      body: { text: `Payment received: ${req.body.order_id}` },
    });
  }

  return ctx.json({ received: true, id: ctx.crypto.uuid() });
}
```

### Example 4: Caching with `ctx.cache.remember`

```javascript
// padi_functions/stats.js
export const config = {
  methods: ["GET"],
  rule: "public",
  description: "Cached dashboard stats (60s TTL)",
};

export default function (req, ctx) {
  const stats = ctx.cache.remember("public:stats", 60, () => ({
    users: ctx.table("users").count(),
    posts: ctx.table("posts").count(),
  }));

  return ctx.json({ cached: true, redis: ctx.cache.isRedis(), stats });
}
```

---

## 💾 12. System Backups & Restore

- `GET /api/backups` — List backup snapshots
- `POST /api/backups` — Create atomic SQLite snapshot
- `GET /api/backups/:filename` — Download backup
- `POST /api/backups/:filename/restore` — Restore snapshot
- `DELETE /api/backups/:filename` — Delete backup

---

## 🔧 13. Build From Source (Optional for Contributors)

## 🚀 13. Production Deployment (All OS) & Best Practices

### 13.1 Recommended Production `.env`

Create a `.env` file next to the `padibase` binary (never expose `.env` publicly):

```env
APP_ENV=production
APP_DEBUG=false
APP_HOST=127.0.0.1
APP_PORT=8085

# REQUIRED in production (minimum 32 random characters; server refuses to boot otherwise)
JWT_SECRET=replace_with_a_long_random_secret_at_least_32_characters_long

# Restrict CORS to your real frontend domains
CORS_ALLOWED_ORIGINS=https://app.yourdomain.com

# Database (sqlite default, or mysql / mariadb / postgres)
DB_DRIVER=sqlite
# DB_HOST=127.0.0.1
# DB_PORT=3306
# DB_DATABASE=padibase
# DB_USERNAME=padibase
# DB_PASSWORD=strong_db_password

# Optional: host your built frontend SPA at /
PADI_PUBLIC_ENABLED=true
PADI_PUBLIC_DIR=./padi_public

# Optional: S3-compatible object storage & Redis cache
# STORAGE_DRIVER=s3
# S3_ENDPOINT=https://...
# S3_BUCKET=my-bucket
# REDIS_URL=redis://127.0.0.1:6379
# REDIS_URL=redis://:your_password@127.0.0.1:6379
# REDIS_URL=redis://your_username:your_password@127.0.0.1:6379/0
# REDIS_URL=rediss://your_username:your_password@your-redis-host:6379   # TLS (e.g. Upstash / Redis Cloud)
# Note: URL-encode special chars in Redis passwords (e.g. @ -> %40, : -> %3A, / -> %2F, # -> %23).

# Email / SMTP (for OTP, password reset, verification)
SMTP_ENABLED=true
SMTP_HOST=smtp.yourdomain.com
SMTP_PORT=587
SMTP_USERNAME=noreply@yourdomain.com
SMTP_PASSWORD=your_smtp_password
SMTP_ENCRYPTION=starttls
SMTP_FROM_NAME=MyApp
SMTP_FROM_ADDRESS=noreply@yourdomain.com
```

### 13.2 Linux (`systemd` Service)

```bash
# 1. Create dedicated directory & non-root user
sudo useradd -r -s /sbin/nologin padibase
sudo mkdir -p /opt/padibase
sudo cp ./padibase /opt/padibase/padibase
sudo cp ./.env /opt/padibase/.env
sudo chown -R padibase:padibase /opt/padibase
sudo chmod 600 /opt/padibase/.env
sudo chmod +x /opt/padibase/padibase
```

Create `/etc/systemd/system/padibase.service`:

```ini
[Unit]
Description=PadiBase BaaS Server
After=network.target

[Service]
Type=simple
User=padibase
Group=padibase
WorkingDirectory=/opt/padibase
ExecStart=/opt/padibase/padibase serve
Restart=always
RestartSec=3
LimitNOFILE=65536

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now padibase
sudo systemctl status padibase
sudo journalctl -u padibase -f
```

### 13.3 Windows Server (Service via NSSM)

Place `padibase.exe` and `.env` inside `C:\padibase\`, then install it as a persistent Windows Service using [NSSM](https://nssm.cc/):

```powershell
nssm install PadiBase "C:\padibase\padibase.exe" "serve"
nssm set PadiBase AppDirectory "C:\padibase"
nssm set PadiBase AppStdout "C:\padibase\logs\stdout.log"
nssm set PadiBase AppStderr "C:\padibase\logs\stderr.log"
nssm set PadiBase Start SERVICE_AUTO_START
nssm start PadiBase
```

_(Alternatively, run `C:\padibase\padibase.exe serve` via **Task Scheduler** set to "Run whether user is logged on or not" on startup.)_

### 13.4 macOS (`launchd` Service)

Place `padibase` and `.env` in `/opt/padibase/` (run `xattr -d com.apple.quarantine /opt/padibase/padibase` once if needed), then create `~/Library/LaunchAgents/com.padibase.server.plist`:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.padibase.server</string>
  <key>ProgramArguments</key>
  <array>
    <string>/opt/padibase/padibase</string>
    <string>serve</string>
  </array>
  <key>WorkingDirectory</key><string>/opt/padibase</string>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>StandardOutPath</key><string>/opt/padibase/stdout.log</string>
  <key>StandardErrorPath</key><string>/opt/padibase/stderr.log</string>
</dict>
</plist>
```

```bash
launchctl load -w ~/Library/LaunchAgents/com.padibase.server.plist
```

### 13.5 Reverse Proxy & HTTPS (Required for Production)

Always bind PadiBase to `127.0.0.1:8085` and terminate HTTPS with **Caddy**, **Nginx**, or **Apache**.

**Caddy (`Caddyfile` — automatic Let's Encrypt HTTPS):**

```caddyfile
api.yourdomain.com {
    reverse_proxy 127.0.0.1:8085 {
        flush_interval -1
    }
}
```

**Nginx (SSE-safe for `/api/realtime`):**

```nginx
server {
    listen 80;
    server_name api.yourdomain.com;
    client_max_body_size 50m;

    location /api/realtime {
        proxy_pass http://127.0.0.1:8085;
        proxy_http_version 1.1;
        proxy_set_header Connection "";
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_buffering off;
        proxy_cache off;
        proxy_read_timeout 24h;
    }

    location / {
        proxy_pass http://127.0.0.1:8085;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

**Apache (enable `proxy`, `proxy_http`, and `headers`; SSE-safe for `/api/realtime`):**

```apache
<VirtualHost *:80>
    ServerName api.yourdomain.com

    ProxyPreserveHost On
    RequestHeader set X-Forwarded-Proto "https" env=HTTPS

    # Disable buffering & allow long-lived connections for Realtime SSE
    <Location "/api/realtime">
        ProxyPass http://127.0.0.1:8085/api/realtime flushpackets=on timeout=86400
        ProxyPassReverse http://127.0.0.1:8085/api/realtime
    </Location>

    ProxyPass / http://127.0.0.1:8085/
    ProxyPassReverse / http://127.0.0.1:8085/
</VirtualHost>
```

*(On Debian/Ubuntu, run `sudo a2enmod proxy proxy_http headers && sudo systemctl reload apache2`, then enable HTTPS with Certbot: `sudo certbot --apache -d api.yourdomain.com`.)*

### 13.6 Production Best Practices Checklist

- **Security:**
  - Set `APP_ENV=production` and `APP_DEBUG=false` (disables dev-only CLI commands `auth`, `email`, `migrate`, `seed`, `api-collection` and hides SQL debug output).
  - Use a strong random `JWT_SECRET` (≥ 32 chars) and restrict file permissions on `.env` (`chmod 600 .env`).
  - Only expose ports `80`/`443` through your firewall — keep port `8085` bound to `127.0.0.1`.
  - Keep `CORS_ALLOWED_ORIGINS` locked to your real frontend domains.
  - Enable **MFA** and/or **TOTP** for auth tables requiring extra protection; use `mfa.skipForOAuth2: true` if you want Google/GitHub logins to bypass OTP while password logins still require MFA.
  - Configure **Session Policy** (`single` or `single_per_device`) for auth tables that require strict concurrent-login control.
- **Files & Folders:**
  - Only deploy runtime folders alongside the binary: `padi_data/`, `padi_functions/`, and (if used) `padi_public/`. Omit dev-only folders (`.agents/`, `migrations/`, `api_collection/`).
  - Never lose `padi_data/` — it contains SQLite DB (`data.db`) and local uploaded files (`storage/`).
- **Backups & Monitoring:**
  - Schedule regular backups via **Studio → Settings → Backups** (or Cron Job) and store copies off-server (e.g. S3/object storage).
  - Monitor uptime against `GET /api/health`.
- **Safe Upgrades:**
  - Back up `padi_data/` first, then run `padibase update` (automatically backs up the previous binary) and restart the service (`sudo systemctl restart padibase` / `nssm restart PadiBase`).
- **Optimal Database Tuning (All Engines):**
  - Shared baseline: `APP_ENV=production`, `APP_DEBUG=false`, `SCHEMA_PREWARM=true`, `SCHEMA_CACHE_TTL_SECS=0` (`30` for multi-node), `CACHE_SEARCH_TTL_SECS=5`–`60` for hot lookup tables, `RATE_LIMIT_PER_MINUTE=300`, `AUTH_RATE_LIMIT_PER_MINUTE=15`, and `ADMIN_2FA_SKIP_LOCAL=true`.
  - **SQLite:** keep `padi_data/` on local SSD/NVMe (single writer) and set `SQLITE_CACHE_SIZE_KB=16000`–`64000` on 2–4 GB+ servers.
  - **MariaDB / MySQL (4 GB VPS):** set `innodb_buffer_pool_size=1G`, `innodb_log_file_size=256M`, `max_connections=200`; keep port `3306` private and back up with `mariadb-dump` / `mysqldump --single-transaction`.
  - **PostgreSQL (4 GB VPS):** set `shared_buffers=1GB`, `effective_cache_size=2560MB`, `work_mem=16MB`, `random_page_cost=1.1` (SSD); use PgBouncer for multi-node clusters and back up with `pg_dump -Fc`.
  - Always index explicit `relation` columns and add composite `"indexes"` in migrations for multi-tenant queries.

---

## 🔧 14. Build From Source (Optional for Contributors)

If you prefer to compile PadiBase yourself instead of using the pre-compiled GitHub Releases binary:

```bash
cd ui
npm ci
npm run build
cd ..
cargo build --release
```

Multi-OS release archives are built automatically via [`.github/workflows/release.yml`](.github/workflows/release.yml) when a version tag (`v*`) is pushed.
