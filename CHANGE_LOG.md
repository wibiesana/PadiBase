# 📜 PadiBase Studio Changelog

All notable changes to **PadiBase Studio** and the **PadiBase JS/TS SDK** are documented in this file.

---

## [Unreleased]

---

## [0.1.11] - 2027-01-02

### 🗄️ Schema Sync & Validation

- **Cross-DB `VARCHAR(N)` / `sqlType` Introspection & Length Validation (`src/core/db.rs`, `src/core/record.rs`, `ui/src/pages/table/_record.vue`)**:
  - Updated `map_column_to_schema_field` and `sync_collections_from_database` to preserve `options.sqlType` and `options.length` for physical `VARCHAR(N)` / `CHAR(N)` / numeric columns (including backfilling existing non-relation columns during **Sync from Database**).
  - Updated PostgreSQL column introspection (`introspect_table_columns`) to read `c.character_maximum_length` and reconstruct `varchar(N)` / `char(N)` in `column_type`, matching SQLite, MySQL, and MariaDB.
  - Added server-side length validation (`validate_payload_lengths`) in `create_record`, `update_record`, `create_record_tx`, and `update_record_tx` (returning HTTP `400` when exceeded, including on SQLite) and `:maxlength` binding on `text`, `email`, and `url` inputs in `_record.vue`.
- **Skip Auto-Populating `created_by` / `updated_by` for `_admins` (`src/api/records.rs`)**: Superuser actions (create, update, batch create) now leave blame columns `NULL` regardless of column type (`INT` or `VARCHAR`/`TEXT`), preventing `_admins` IDs from colliding with or violating foreign keys referencing app `users`.
- **Database Indexes Viewer in Table Structure UI (`src/core/db.rs`, `src/api/tables.rs`, `src/api/router.rs`, `ui/src/pages/table/_structure.vue`)**: Added `introspect_table_indexes` (supporting SQLite `PRAGMA index_list`/`index_info`, PostgreSQL `pg_index`, and MySQL/MariaDB `information_schema.statistics`), admin endpoint `GET /api/tables/{name_or_id}/indexes` (and `/api/collections/.../indexes`), a **Database Indexes** panel inside Table Structure (showing index name, `PRIMARY`/`UNIQUE`/`INDEX` badge, and ordered columns), and an inline **`Idx`** badge with index-name tooltip next to `Uniq` on indexed columns.
- **Full-Height Client JSON Preview (`ui/src/components/ApiEndpointsDrawer.vue`)**: Stretched the **Client JSON Preview** `CodeEditor` in the **Resources** tab using flex layout so its height automatically matches the adjacent **Exposed Columns** and **Embedded Relations** column.
- **Added `padibase realtime` Console Command (`src/cli/commands.rs`, `README.md`, `README_ID.md`, `.agents/skills/padibase/SKILL.md`, `src/core/functions.rs`)**: Added `padibase realtime status [table]` and `padibase realtime on|off <table|--all>` to inspect or toggle Realtime SSE per table or across all tables (follow with `padibase refresh` for live reload).
- **Added `padibase blameable` Console Command (`src/cli/commands.rs`, `README.md`, `README_ID.md`, `.agents/skills/padibase/SKILL.md`, `src/core/functions.rs`)**: Added `padibase blameable status [table]` and `padibase blameable on|off <table|--all>` to inspect or toggle Blameable Behaviour (`created_by` / `updated_by`) per table or across all tables (follow with `padibase refresh` for live reload).
- **Expanded Console CLI Parity (`src/cli/commands.rs`, `.agents/skills/padibase/SKILL.md`, `src/core/functions.rs`)**:
  - `padibase table list|sync|indexes <table>|rules get|set <table>|rename <old> <new>|delete <table> --yes`
  - `padibase admin list|delete|passwd|2fa status|disable <email|id>` (including 2FA recovery)
  - `padibase record list|get|create|update|delete <table>`
  - `padibase backup list|create|restore <filename>`
  - `padibase sql "<query>" [--execute]`, `padibase fn list|sync-types|test <name>`, `padibase settings get|set <key> <value>`, and `padibase storage bucket-create|bucket-delete|delete`
  - **Production Safety Guard (`require_dev_mode`)**: restricted high-risk/destructive CLI commands (`sql`, `record`, `table rules set`, `table rename`, `table delete`, `admin delete`, `settings set`, `fn test`, `storage bucket-delete`, `storage delete`) to `APP_ENV=development` only, while keeping ops/recovery/read commands safe in production.
- **Enabled `CACHE_SEARCH_TTL_SECS` on `GET /api/{table}/all` (`src/api/records.rs`)**: Wired `Cache::record_search_ttl_secs()` into the `/all` endpoint using the same `search:{table}:` prefix for automatic invalidation on mutations, isolated by auth identity/role, `limit`, `offset`, `sort`, `filter`, `with`, and `fields`. Also cleared `search:*` entries in `POST /api/admins/cache/refresh` (`padibase refresh`).
- **Standardized `ctx.cache.remember` in Agent JS Function Guidance (`.agents/skills/padibase/security-and-performance.md`, `src/core/functions.rs`)**: Instructed agents to wrap read-heavy, aggregation, reporting, and lookup JS function queries in `ctx.cache.remember(key, ttlSeconds, () => ...)` with scoped keys and explicit invalidation after mutations.
- **Fixed Table Sort Icon Alignment (`ui/src/css/app.css`)**: Kept Buefy `b-table` `.sort-icon` inline and vertically centered beside column header text with no overlap or vertical shift, while preserving smooth `0deg`/`180deg` ASC/DESC rotation.

### 🔐 Security Hardening

- **SSRF Guard for `ctx.http` & HTTP Cron Jobs (`src/core/net_guard.rs`, `src/core/functions.rs`, `src/core/cron.rs`)**: outbound requests to loopback, private (RFC 1918), link-local (cloud metadata `169.254.169.254`), CGNAT, IPv6 unique-local/link-local, and `localhost`/`*.local`/`*.internal` hosts are now blocked (URL pre-check, DNS-result filtering against DNS rebinding, and redirect validation). Relative `/api/...` self-calls stay allowed. Set `HTTP_ALLOW_PRIVATE_NETWORKS=true` to opt out.
- **Strict Content-Security-Policy for Studio UI (`src/ui/mod.rs`)**: HTML served under `/_padibase/` now sends a same-origin CSP (no inline/eval scripts, `object-src 'none'`, `frame-ancestors 'self'`). Public site (`padi_public`) responses are unchanged.

### 🔐 Admin Studio 2FA (Google Authenticator / TOTP)

- **Added Two-Factor Authentication for PadiBase Studio Admin Login (`src/api/admins.rs`, `src/api/router.rs`, `ui/src/stores/auth.js`, `ui/src/pages/auth/IndexPage.vue`, `ui/src/pages/settings/IndexPage.vue`)**:
  - Added per-admin RFC 6238 TOTP 2FA stored in system settings (`admin_totp` / `admin_totp_pending`) — zero schema migration required across SQLite, MySQL, MariaDB, and PostgreSQL, with automatic cleanup on `delete_admin`.
  - Added endpoints `POST /api/admins/auth-verify-2fa`, `GET /api/admins/2fa/status`, `POST /api/admins/2fa/setup`, `POST /api/admins/2fa/verify-enable`, and `POST /api/admins/2fa/disable` (with short-lived 5-minute `admin_2fa_pending` challenge JWT and replay protection via `lastUsedStep`).
  - Added `ADMIN_2FA_SKIP_LOCAL` support in `.env` (default `true`) to bypass 2FA on direct loopback connections while always enforcing it on remote/proxied requests (never trusting proxied `X-Forwarded-For` / `X-Real-IP` / `CF-Connecting-IP` / `Forwarded` headers).
  - Updated Studio login screen (`/_padibase/`) with a 2-step 6-digit authenticator verification form, and added a **Two-Factor Authentication (Google Authenticator)** card under **Settings → Superusers** (keeps secrets 100% local with copyable Base32 key & `otpauth://` URI — no external QR API calls).
  - **Hardening**: the `admin_2fa_pending` challenge token is rejected as a normal session (`is_session_role`), `/auth-verify-2fa` + `/2fa/*` are covered by the auth brute-force rate limiter with a per-admin lockout (5 failed codes → 10 min), and `ADMIN_2FA_SKIP_LOCAL` now only applies for direct loopback requests with a loopback `Host` header, no forwarding headers, and `TRUST_PROXY=false` (prevents a same-host reverse proxy from bypassing 2FA).

---

## [0.1.10] - 2027-01-01

### 🛠️ CLI & Cache Refresh

- **Added Zero-Downtime `padibase refresh` Command & `POST /api/admins/cache/refresh` (`src/api/admins.rs`, `src/api/router.rs`, `src/core/functions.rs`, `src/cli/commands.rs`, `.agents/skills/padibase/SKILL.md`)**:
  - Added admin-protected endpoint `POST /api/admins/cache/refresh` (covered by `ADMIN_ALLOWED_IPS` and `require_admin`) that clears schema/settings/cron caches (`clear_all_schema_cache`), clears `FUNCTION_SOURCE_CACHE` (`clear_function_cache`), regenerates AI context (`sync_ai_context`), and re-prewarms schema cache when `SCHEMA_PREWARM=true` — with zero polling and without interrupting active requests or SSE streams.
  - Added `padibase refresh [--url <url>] [--token <jwt>]` CLI command so agents and developers can reload migrations, tables, roles, settings, cron jobs, and JS functions immediately after CLI changes.
  - Updated `SKILL.md` (and `generate_agents_index_md`) instructing agents to always run `padibase refresh` after console/CLI modifications (and only ask for a manual restart when `.env` changes).

### 📦 Storage & JS SDK

- **Nested Subfolder Support in Storage (`src/api/router.rs`, `src/api/files.rs`, `ui/src/stores/storage.js`, `src/core/functions.rs`, `.agents/skills/padibase/{api-list.md,js-sdk.md}`, `padi_js_sdk`)**:
  - Updated storage file routes to `GET` / `DELETE /api/storage/{bucket}/{*path}` so buckets can serve and delete nested paths such as `chapters/<chapter-name>/<file>`.
  - Added optional `?folder=<subpath>` query parameter support on `POST /api/storage/{bucket}` (upload) and `GET /api/storage` (list), returning `folder` in upload/list responses and recursively scanning nested subfolders for both local disk and S3 storage.
  - Added strict path validation (`parse_safe_relative_path`, `parse_optional_folder`, `MAX_STORAGE_PATH_DEPTH = 16`) rejecting traversal (`..`), hidden segments (leading `.`), backslashes, empty segments, and symlinks (during list), while keeping `canonicalize()` + `storage_root` prefix checks on serve and delete.
  - Updated Admin UI storage store (`deleteFile`) and `padi_js_sdk` (`FileService.upload`, `list`, `getUrl`, `delete`) to accept `options.folder` and encode nested path segments per `/`.

---

## [0.1.9] - 2026-12-31

### 🔐 Security

- **Configurable Session Policy (`multi`, `single`, `single_per_device`) (`src/core/schema.rs`, `src/core/db.rs`, `src/core/auth.rs`, `src/api/auth_records.rs`, `src/cli/commands.rs`, `ui/src/components/ApiEndpointsDrawer.vue`, `padi_js_sdk`)**: Added per-auth-table `authOptions.sessionMode` (default `multi`):
  - `multi`: Allows multiple simultaneous sessions across devices and browsers.
  - `single`: Rotates `tokenKey` on every login so signing in on a new device immediately revokes all previous sessions for that account.
  - `single_per_device`: Stores per-channel session keys in `_auth_sessions` keyed by `(collection_id, record_id, channel)`. Clients identify their device channel via `deviceType` (or `X-Device-Type` header, e.g. `web`, `android`, `ios`, `desktop`, defaulting to `web`), so a new login on the same channel revokes the previous session on that channel while keeping other channels active.
  - Password change/reset revokes all channels; logout revokes only the active channel for `single_per_device` tokens. Exposed in Studio **Auth Methods → Session Policy**, `GET .../auth-methods`, dev-only CLI `padibase auth session --table users --mode <multi|single|single_per_device>`, and `deviceType` option in `padi_js_sdk`.
- **Mass-Assignment Protection on Auth Register & Profile Update (`src/api/auth_records.rs`)**: Expanded `strip_privileged_fields_ci` to always strip `role`, `status`, `verified`, `email_verified_at`, `password_hash`, `passwordHash`, `token_key`, `tokenKey`, `reset_token`, `remember_token`, `last_login_at`, `created_by`, and `updated_by` for non-admin callers on `POST /api/auth/register` and `PATCH/PUT /api/auth/me`.
- **Numeric Account Status Check on Token Refresh (`src/api/auth_records.rs`)**: `handle_auth_refresh` now handles integer/boolean `status` values (e.g. `0` / `false`) so suspended accounts cannot refresh JWT sessions.
- **Hardened Access Rule Evaluation & Function Rule Context (`src/core/auth.rs`, `src/api/functions.rs`)**: `evaluate_atomic_condition` now evaluates literal comparisons (e.g. `0 = 1`) directly and requires authentication for column checks without an existing record instead of allowing anonymous access. Function handlers no longer populate access-rule context from untrusted query/body payloads (only matched route path parameters are passed for route overrides).

### ⚡ Performance & Caching

- **In-Memory Cron Jobs Cache (`src/core/db.rs`, `src/core/cron.rs`)**: Cached `cron_jobs` in `SchemaCache` (updated on save and cleared on full cache invalidation), eliminating 1,440 idle `_params` queries/day.
- **Metadata-Aware Single Login Update & Session Cache Priming (`src/api/auth_records.rs`, `src/api/admins.rs`, `src/core/auth.rs`)**: `issue_auth_session` now checks `TableMetadata` before writing `last_login_at` / `tokenKey` (merging into at most one `UPDATE`), primes `SESSION_CACHE` immediately on login/password change/admin login, and uses metadata-aware PK lookup in `fetch_token_key` (with legacy no-`tokenKey` support). Throttled opportunistic `_otps` / `_mfas` cleanup deletes to at most once per 60 seconds.
- **Single-Pass Per-Request JWT Verification (`src/core/auth.rs`, `src/core/response.rs`)**: Added `REQUEST_AUTH_STATE` task-local so middleware decodes JWT and checks revocation once per request inside the `REQUEST_QUERIES` profiler scope; handlers reuse the verified `Claims` without redundant HMAC decoding or `SESSION_CACHE` locking.
- **Cached Storage Quota Checks (`src/api/files.rs`)**: Cached total `storage/` byte usage for 10 seconds with incremental updates on upload (`record_uploaded_bytes`) to avoid recursive disk walks on every upload when `STORAGE_MAX_TOTAL_MB > 0`.
- **Cross-DB Relation Auto-Indexing & JSON Migration Composite Indexes (`src/core/db.rs`, `src/cli/commands.rs`, `src/core/functions.rs`)**:
  - Updated auto-indexing in `create_or_update_collection_table` to match **only** explicit `FieldType::Relation` fields (no longer guessing from `_id` / `Id` suffixes) and extended it to **MySQL/MariaDB** (checking `information_schema.statistics` and safely applying `(64)` prefixes for `TEXT`/`BLOB` columns).
  - Added optional `"indexes"` array support in `./migrations/*.json` via `apply_custom_indexes` for declarative composite and unique indexes across SQLite, PostgreSQL, MySQL, and MariaDB.

### 🛠️ Developer Experience

- **Dev-Only Startup Error Logging & Pause (`src/main.rs`)**: In `APP_ENV=development`, fatal startup/CLI errors (such as a wrong `DB_DATABASE` name) now print a clear error block with active DB target info (excluding `DB_PASSWORD`), append a timestamped entry to `dev_error.log`, and wait for Enter in interactive terminals so Windows console windows do not close immediately before you can read the error. In production, the process still exits cleanly with code `1` without pausing or writing `dev_error.log`.
- **AI Skill Generator & README Sync (`src/core/functions.rs`, `.agents/skills/padibase/{SKILL.md,auth-api.md,js-sdk.md}`, `README.md`, `README_ID.md`)**: Synced `sync_ai_context` templates and documentation with Session Policy (`sessionMode`, `padibase auth session`, `deviceType` / `X-Device-Type`), `--hide-fk`, and `padibase api-collection` Environment exports so every newly initialized app receives them automatically.

### 🎨 Studio UI & API Export

- **API Collection Environment Export (Postman & Insomnia v4) (`ui/src/utils/apiExporter.js`, `ui/src/components/ApiExportModal.vue`, `src/core/api_collection.rs`, `src/cli/commands.rs`)**: Added Postman Environment export (`Download Env` in Studio UI and `padi_base_environment.json` via `padibase api-collection`) and native **Insomnia v4 Workspace (Includes Environment)** (`padi_base_api_collection_insomnia.json`) with `Base Environment` and a `Development` sub-environment (`base_url` and `auth_token` pre-wired to all authenticated endpoints).
- **Studio UI Refinements (`ui/src/pages/settings/IndexPage.vue`, `ui/src/components/ApiEndpointsDrawer.vue`, `ui/src/layouts/MainLayout.vue`, `ui/src/pages/table/IndexPage.vue`, `ui/src/stores/table.js`)**: Full-width Settings layout across all tabs; separated **Session Policy** from **Auth Methods** into 3 selectable mode cards with dynamic descriptions; always-visible `PadiBase` + `STUDIO v{{ appVersion }}` branding in the top header bar; default **Records per page** changed from `25` to `10`.

---

## [0.1.8] - 2026-12-28

### 🎨 Studio Code Editors

- **Syntax-Highlighted Code Editor (`ui/src/components/CodeEditor.vue`, `ui/src/pages/settings/IndexPage.vue`, `ui/src/pages/endpoints/_functionEditor.vue`, `ui/src/pages/queryBuilder/IndexPage.vue`, `ui/src/components/ApiEndpointsDrawer.vue`)**: Added a lightweight syntax-highlighted code editor with line numbers, `Tab` indentation, `Ctrl/Cmd + S` save shortcut, `readonly` mode, and `insertAtCursor()` support.
  - **HTML (`lang="html"`)**: Integrated into **Settings → Mail & SMTP → Email Templates** (tags, attributes, strings, highlighted `{variable}` placeholders, comments, and entities).
  - **JavaScript (`lang="js"`)**: Integrated into **JS Functions Editor** (`_functionEditor.vue`) and **Visual SQL Builder** (`AR (JS)` & `SQL (JS)` preview tabs).
  - **SQL (`lang="sql"`)**: Integrated into **Visual SQL Builder** (`Raw SQL` preview tab with SQL keywords, strings, comments, `:param` / `?` placeholders, and numbers).
  - **JSON (`lang="json"`)**: Integrated into **Table Setup & API → Resources → Client JSON Preview** (keys, strings, numbers, booleans, and `null`).

### 🐛 Bug Fixes

- **Blameable Column Type Sanitization (`src/core/record.rs`)**: Added `sanitize_blame_column` across `create_record`, `update_record`, `create_record_tx`, and `update_record_tx` so auto-populated `created_by` / `updated_by` values (such as a 15-character alphanumeric admin ID) no longer fail with MySQL strict-mode `1265: Data truncated for column 'updated_by'` on legacy/introspected tables with `INT`/`BIGINT`, decimal, `UUID`, `ENUM`, or bounded `VARCHAR(N)`/`CHAR(N)` blame columns. Numeric string IDs are coerced to integers, bounded strings are truncated safely, and incompatible values are omitted so updates preserve existing values and inserts fall back to DB defaults/`NULL`.
- **Automatic Payload Normalization for REST & `padi_functions` Active Record (`src/core/record.rs`)**: Added `normalize_payload_for_metadata` across `create_record`, `update_record`, `create_record_tx`, and `update_record_tx` (covering both REST CRUD and `ctx.table()` / `tx.table()`). Empty strings `""` on nullable numeric (`int`/`bigint`/`decimal`/`float`), `bool`/`tinyint(1)`, `date`/`datetime`/`timestamp`/`time`, and `uuid` columns are automatically normalized to `NULL` (avoiding MariaDB strict-mode `1366` errors), boolean/integer strings coerce cleanly, and invalid or empty `NOT NULL` values return descriptive validation errors before hitting the database.

### ✨ Resource Projection & JS SDK Ergonomics

- **Resource Field Projection Preserves Relations & `--hide-fk` (`src/core/schema.rs`, `src/core/db.rs`, `src/core/record.rs`, `src/api/records.rs`, `src/core/functions.rs`, `src/cli/commands.rs`, `ui/src/stores/table.js`)**:
  - Added `hideForeignKeys` collection option (CLI: `padibase resource set <table> --hide-fk true|false`, shown in `padibase resource get <table>`). When enabled, raw FK columns (e.g., `berth_id`) are omitted from JSON output when their embedded relation object (e.g., `berth`) is active.
  - Added `append_active_relation_names` so admin `resourceFields` projection (`padibase resource set <table> --fields "..."`) preserves active embedded relation objects instead of stripping them from REST API and Active Record responses.
- **PadiBase JS SDK Interceptors & Envelope Control (`padi_js_sdk/src/PadiBase.ts`, `padi_js_sdk/src/types.ts`, `padi_js_sdk/src/services/AuthService.ts`)**:
  - Added global `beforeRequest`, `afterResponse`, and `onError` hooks (sync or async) to `new PadiBase(url, config)` for dynamic header injection (e.g. `X-Terminal-Id`, `X-Port-Id`), dev logging, and centralized error handling across all services.
  - Added `unwrap` option (global default `true`, overridable per request via `SendOptions.unwrap`) plus `padi.lastMeta` and `padi.lastDebug` properties for inspecting `RESPONSE_FORMAT=full` envelopes without custom wrapper helpers.
  - Updated `AuthService` token persistence (`login`, `register`, `authWithOtp`, `authWithOAuth2`, `authWithTotp`) to read `res.item` when `unwrap: false`.
  - Synced AI skill context (`padiBase/src/core/functions.rs`, `.agents/skills/padibase/SKILL.md`, `.agents/skills/padibase/js-sdk.md`) and landing page docs (`docs/03-advanced/JS_SDK.md`).

### ⚡ Performance & Caching

- **Record Write & Eager-Loading Query Optimization (`src/core/record.rs`, `src/api/records.rs`, `src/core/db.rs`)**:
  - Added `get_record_raw` (without eager-loading relations) and switched pre-write permission/file-cleanup checks in `update`, `delete`, and `batch_delete` to use it, eliminating redundant pre-update/pre-delete relation queries.
  - Grouped eager-load relation fetches in `eager_load_relations_with_auth` by `(target_table, target_pk, display_col, requested_fields)` so multiple FK columns pointing to the same table (e.g., `created_by` and `updated_by` → `users`) execute a single batched `IN (...)` query.
  - Updated `get_table_relations` to reuse the in-memory `get_table_metadata` cache instead of calling `get_existing_table_columns` directly, and to call `list_physical_tables` lazily only when unhandled `*_id` / `*Id` convention columns remain.
- **Schema Cache TTL Default (`src/core/env.rs`)**: Changed the default `SCHEMA_CACHE_TTL_SECS` to `0` (never expire) in both `development` and `production` environments when omitted, avoiding periodic metadata re-introspection overhead during development.
- **Negative Table Cache (`src/core/db.rs`)**: Added `missing_tables` negative caching to `SchemaCache` so `get_collection_by_name_or_id` does not repeatedly query `_tables` for unregistered legacy/relation tables; invalidated automatically by `invalidate_schema_cache`, `set_cached_table`, and `clear_all_schema_cache`. Also renamed internal cache symbols (`collections` → `tables`, `collections_list` → `tables_list`, `get_cached_collection` → `get_cached_table`, `set_cached_collection` → `set_cached_table`).
- **Single-Query Batch Delete Permission Check (`src/core/record.rs`, `src/api/records.rs`)**: Added `get_records_raw_by_ids` (chunked `WHERE pk IN (...)`, no eager load) and switched `batch_delete` to fetch all target records in bulk instead of running an N+1 `get_record_raw` query per ID.
- **Background Schema Prewarm (`src/core/db.rs`, `src/cli/commands.rs`, `src/core/env.rs`)**: Added `prewarm_schema_cache` spawned in the background on HTTP server startup (controlled by `SCHEMA_PREWARM`, default `true`) so the first user requests do not pay `information_schema` / `KEY_COLUMN_USAGE` cold-start queries.
- **SQL Profiler Forwarding for JS Functions (`src/core/functions.rs`)**: Forwarded the HTTP request's `REQUEST_QUERIES` `Arc<Mutex<Vec<QueryLog>>>` into the QuickJS worker thread via `REQUEST_QUERIES.sync_scope(...)`, so `/api/fn/*` responses now report accurate `debug.queries_count` and `debug.queries` when `APP_DEBUG=true`.
- **Complete Multi-Method Auth Export in API Collection (`src/core/api_collection.rs`)**: Added `auth-methods`, `request-otp`, `auth-with-otp`, `auth-with-oauth2`, `totp/status`, `totp/setup`, `totp/confirm`, `totp/disable`, and `auth-with-totp` (with sample JSON bodies) to Postman/Insomnia/OpenAPI exports for `auth` tables.
- **Exclude Admin & Schema Folders by Default in API Exports (`src/core/api_collection.rs`, `src/api/api_collection.rs`, `src/cli/commands.rs`, `ui/src/components/ApiExportModal.vue`, `ui/src/utils/apiExporter.js`)**: API collection exports (CLI, HTTP endpoint, and Studio UI download modal) now exclude **Admin Gateway & Settings** and **Tables Schema Management** folders by default to avoid sharing superuser/schema endpoints with frontend clients. Opt in via `--include-admin` (CLI), `?include_admin=true` (API), or toggling the checkbox in the Studio Export modal.

---

## [0.1.7] - 2026-12-25

### 📧 Email Template Editor

- **Studio Email Templates Editor (`src/core/email.rs`, `src/api/admins.rs`, `ui/src/pages/settings/IndexPage.vue`)**: Added a live **Email Templates** editor inside **Settings → Mail & SMTP** allowing admins to customize the subject and HTML body for **Welcome**, **Verification**, **OTP Code**, **Forgot Password**, **Password Changed**, and **Superuser Created** (internal key `admin_created`) emails without restarting the server or editing `.env`. Overrides are stored in system settings (`email_templates`), loaded automatically by `get_smtp_config`, and support clickable variable insertion, **Load Example** (populates the built-in default template for editing without saving), and 1-click **Reset to Default**. Also added **Email Verification** and **Email OTP Code** to the **Send Test Email** modal (`POST /api/settings/test-email`).
- **Contextual Email Notification Toggles & Superuser Created Email (`src/core/email.rs`, `src/api/admins.rs`, `src/api/auth_records.rs`, `src/core/schema.rs`, `ui/src/components/ApiEndpointsDrawer.vue`, `ui/src/pages/settings/IndexPage.vue`)**:
  - Moved email/registration toggles directly into each matching **`AUTH & SECURITY`** tab (removing duplicate cards from **Settings → Mail & SMTP** and **Auth Methods**): **`Register`** (`Allow Public Register`, `Require Email Verification`, per-table `Send Welcome Email` default `false` shown only when verification is OFF), **`Forgot Pw`** (`Send Forgot Password Email`), and **`Reset Pw` / `Change Pw`** (`Send Password Changed Email`).
  - Renamed **Admin Accounts** → **Superusers** and **Admin Created** email template label → **Superuser Created** (keeping internal key `admin_created` for backwards compatibility).
  - Added **Send Superuser Created Email** toggle (default `false`) with optional custom recipient input (`email_events.admin_created_to`) inside **Settings → Superusers → Add New Superuser**. When `SMTP_ENABLED=false`, all automatic emails are skipped asynchronously (`tokio::spawn`, 15s timeout).
- **Development-Only Email Templates CLI (`src/cli/commands.rs`)**: Added `padibase email` (`show`, `set`, `reset`) gated to `APP_ENV=development` (same safety gate as `padibase auth`) so developers and AI agents can inspect, customize (`--subject`, `--body`, `--body-file`), and reset (`<template>` or `all`) email templates directly from the terminal.

### 🔐 Authentication & MFA

- **Skip MFA for OAuth2 (`mfa.skipForOAuth2`) (`src/core/schema.rs`, `src/api/auth_records.rs`, `src/cli/commands.rs`, `ui/src/components/ApiEndpointsDrawer.vue`, `padi_js_sdk/src/types.ts`)**: Added optional `mfa.skipForOAuth2` toggle (default `true`). When enabled, standalone OAuth2 logins (without `mfaId`) bypass the MFA challenge and issue a session immediately while password logins continue requiring a second factor (OTP/TOTP). Explicitly passing `mfaId` to `auth-with-oauth2` still validates MFA step 2. Exposed in `GET .../auth-methods`, Studio **Auth Methods → MFA → Skip MFA for OAuth2 logins**, and dev-only CLI `padibase auth mfa --skip-for-oauth2 true|false`.
- **Require Email Verification on Register (`requireEmailVerification`) (`src/core/schema.rs`, `src/api/auth_records.rs`, `src/cli/commands.rs`, `ui/src/components/ApiEndpointsDrawer.vue`, `padi_js_sdk/src/types.ts`)**: Added optional `authOptions.requireEmailVerification` toggle (default `false`). When enabled, `POST .../register` (for non-admins) automatically dispatches a verification email (Welcome Email is skipped) and returns `{ verificationRequired: true, message, record }` without issuing a JWT token, while password/TOTP logins return `403 Forbidden` until `verified` is true. Exposed in `GET .../auth-methods`, Studio **`AUTH & SECURITY → Register`**, and dev-only CLI `padibase auth register --require-verification true|false`.

---

## [0.1.6] - 2026-12-25

### 🔐 Multi-Method Authentication (Identity/Password, Email OTP, OAuth2, TOTP & MFA)

- **Per-Table `authOptions` Configuration (`src/core/schema.rs`, `src/core/db.rs`, `ui/src/stores/table.js`)**: Added `AuthOptions` (`password`, `otp`, `totp`, `oauth2`, `mfa`) persisted per auth table inside `_tables.options.authOptions` (no `.env` changes or `_tables` column migrations required). Preserved `authOptions` in `sanitizeTablePayload`.
- **Identity/Password Controls (`src/api/auth_records.rs`)**: Enforced `password.enabled` and dynamic `identityFields` (validated against `IntrospectedColumn.name` metadata, prioritizing exact `email` matches). Extracted shared `issue_auth_session` helper.
- **Email OTP Login (`src/core/db.rs`, `src/core/email.rs`, `src/api/auth_records.rs`, `src/api/router.rs`)**: Added `_otps` table, `SmtpEvents.otp` / `SmtpTemplates.otp` / `render_otp_email`, and endpoints `GET .../auth-methods`, `POST .../request-otp`, and `POST .../auth-with-otp` (salted SHA-256 hash, constant-time verification, single-use, max 5 attempts, duration `30..=3600s`, length `4..=8` digits, anti-enumeration in production).
- **OAuth2 Social Login (`src/core/oauth2.rs`, `src/core/db.rs`, `src/api/auth_records.rs`, `src/api/router.rs`)**: Added `_external_auths` table, 15 built-in provider presets (**Apple**, **Google**, **Microsoft**, **Yandex**, **Facebook**, **GitHub** with `/user/emails` fallback, **GitLab**, **Bitbucket**, **Discord**, **X/Twitter**, **Spotify**, **Slack**, **Twitch**, **LinkedIn**, **Kakao**) plus OpenID Connect / Custom providers with optional PKCE, `POST .../auth-with-oauth2`, verified-email account linking, auto user creation, and public-only provider projection in `auth-methods` (never exposing `clientSecret`).
- **Two-Step MFA / 2FA (`src/core/db.rs`, `src/api/auth_records.rs`)**: Added `_mfas` table and `finalize_auth_or_mfa` shared across `password`, `otp`, `totp`, and `oauth2` endpoints. Step 1 returns `401` with a single-use `mfaId`; step 2 verifies a distinct auth method with `{ mfaId }` before issuing the JWT.
- **Google Authenticator / TOTP (`src/core/totp.rs`, `src/core/schema.rs`, `src/core/db.rs`, `src/api/auth_records.rs`, `src/api/router.rs`)**: Added zero-dependency RFC 6238 TOTP (SHA-1, HMAC-SHA1, Base32, `otpauth://` URI, ±30s skew, replay protection via `last_used_step`), `_totp_secrets` table, and endpoints `GET .../totp/status`, `POST .../totp/setup`, `POST .../totp/confirm`, `POST .../totp/disable`, and `POST .../auth-with-totp` (standalone or MFA step 2).
- **Studio Auth Methods UI (`ui/src/components/ApiEndpointsDrawer.vue`, `ui/src/main.ts`)**: Added an **Auth Methods** accordion inside **Table Setup & API → Settings** (for `auth` tables) with full configuration panels for **Identity/Password**, **OAuth2** (searchable `+ Add provider` picker dialog with 15 brand presets + OpenID Connect / Custom, and `autocomplete="off"` / `autocomplete="new-password"` to prevent browser autofill on `Client ID` / `Client Secret`), **One-time password (OTP)**, **Authenticator App (Google Authenticator / TOTP)**, and **Multi-factor authentication (MFA)** (with 2-method warning). Added FontAwesome `brands.min.css` import for provider icons.
- **AI Context Docs (`src/core/functions.rs`, `.agents/skills/padibase/auth-api.md`)**: Documented `auth-methods`, `request-otp`, `auth-with-otp`, `auth-with-oauth2`, `totp/*`, `auth-with-totp`, the 2-step `mfaId` flow, ready-to-use JS/Fetch client examples, and `padibase auth` CLI commands in the generated auth API reference.
- **Development-Only Auth Settings CLI (`src/cli/commands.rs`)**: Added `padibase auth` (`show`, `password`, `otp`, `totp`, `mfa`, `oauth2`, `oauth2-set`, `oauth2-remove`) strictly gated to `APP_ENV=development` (`!Env::is_development()` refuses execution) so agents and developers can manage `authOptions` safely from the terminal. Masks `clientSecret` by default unless `--reveal-secrets` is passed.

### 🎨 Studio UI, Dev Workflow & CI Fixes

- **Production Glass Blur Fix (`ui/src/layouts/MainLayout.vue`)**: Reordered `-webkit-backdrop-filter` before standard `backdrop-filter` on `.padi-glass-sidebar` and `.padi-slim-topbar` so Vite 8 / LightningCSS no longer drops the standard property during production builds.
- **Strict Dev Server Port & Auto-Open (`ui/vite.config.ts`)**: Set `port: 5173`, `strictPort: true`, and `open: '/_padibase/'` for reliable live-reload development.
- **Release CI macOS Runner Fix (`.github/workflows/release.yml`)**: Switched `macos-x86_64` from `macos-latest` (arm64 capacity pool) to `macos-15-intel`.
- **Auto-Refresh Schema Cache in Dev (`src/core/env.rs`)**: Changed default `SCHEMA_CACHE_TTL_SECS` to `2` seconds when `APP_ENV=development` (remains `0` / never expire in production) so CLI changes (`padibase migrate`, `padibase auth`, etc.) appear without restarting the server.
- **Auth Rate-Limit Coverage (`src/core/response.rs`)**: Added `/request-otp`, `/auth-with-otp`, `/auth-with-oauth2`, `/auth-with-totp`, `/totp/setup`, `/totp/confirm`, and `/totp/disable` to `is_auth_sensitive_path`.
- **Public Register Toggle (`allowRegister`) & Separate Route (`src/core/schema.rs`, `src/api/auth_records.rs`, `src/cli/commands.rs`, `ui/src/components/ApiEndpointsDrawer.vue`)**: Separated `POST .../register` from `createRule` so user sign-up works independently of `POST /api/{table}`, and added `authOptions.allowRegister` (default **`true` / ON**). When toggled **OFF**, non-admins receive `403 Forbidden` while admins can still create users. Exposed via Studio **Auth Methods → Allow Public Register**, `GET .../auth-methods`, and dev-only CLI `padibase auth register --table users --enable|--disable`.
- **JS/TS SDK Auth Sync (`padi_js_sdk/src/types.ts`, `AuthService.ts`, `RecordService.ts`)**: Added `listAuthMethods`, `requestOtp`, `authWithOtp`, `authWithOAuth2`, `totpStatus`, `totpSetup`, `totpConfirm`, `totpDisable`, `authWithTotp`, and optional `mfaId` support on `login` / `authWithPassword`, plus synced `.agents/skills/padibase/js-sdk.md` and dedicated `docs/03-advanced/JS_SDK.md`.
- **MFA `401` Error Field Preservation (`src/core/response.rs`)**: Updated `wrap_json_response` so structured extra error fields (`mfaId`, `expiresIn`, `firstMethod`) are preserved on non-2xx responses in both `full` and `simple` response formats.
- **OTP Verify Duplicate Field Fix (`src/api/auth_records.rs`, `padi_js_sdk/src/services/AuthService.ts`, `RecordService.ts`)**: Separated `password` and `code` fields in `AuthWithOtpRequest` (preventing Serde 422 `duplicate field`) and updated SDK `authWithOtp` to send `password` only.
- **SDK Envelope Auto-Unwrap (`padi_js_sdk/src/PadiBase.ts`)**: `PadiBase.send()` now automatically unwraps PadiBase `item` (and paginated `item` + `meta`) envelopes so all SDK auth and record methods work seamlessly across `full`, `simple`, and `raw` response formats.
- **No Auto-Filled Recipient Email (`ui/src/pages/settings/IndexPage.vue`)**: Cleared `testEmailForm.email` on opening the **Send Test Email** modal (removed `admins.value?.[0]?.email` default) and added `autocomplete="off"` to prevent browser autofill.
- **Context-Aware Mock Data Seeding (`src/cli/commands.rs`)**: Updated `padibase seed` (`generate_mock_value`) to inspect table and column names and use international English sample data—product/item/menu tables (e.g., `pos_products`, `product_name`) generate product names and categories (`Beverages`, `Food`, `Snacks`, `Desserts`), chat/room tables generate group names, and person tables/columns generate international person names, addresses, and phone numbers.
- **Unused Import Cleanup (`src/api/auth_records.rs`)**: Removed unused `check_permission` and `RecordAction` imports.

---

## [0.1.5] - 2026-12-23

### 🖼️ Studio Storage Upload: Lightweight Image Cropper & Bucket Validation

- **Zero-Dependency Image Cropper (`ui/src/pages/storage/_imageCropper.vue`, `_upload.vue`)**: Added an optional inline HTML5 Canvas image cropper inside the **Upload to Storage** drawer for raster images (`PNG`, `JPG`, `WebP`, `BMP`).
- **Crop Controls & Preview**: Includes aspect ratio presets (`Free`, `1:1`, `4:3`, `16:9`, `3:4`), live output dimension readout (`px`), thumbnail preview with dimensions, `Reset`, and 1-click `Original` revert after cropping while keeping the existing optional **WebP** optimizer (`max 2048px`, quality `0.85`) intact.
- **Cross-Device & Touch Responsiveness**: Uses Pointer Events with `pointerId` isolation for multi-touch safety, enlarged invisible hit targets (`::after`) and larger corner handles on touch/mobile (`pointer: coarse` / `≤ 640px`), unclipped handles at image edges, responsive viewport-clamped height (`min(360px, 46vh)` / `min(300px, 40vh)`), `ResizeObserver` rescaling, and ellipsis truncation for long filenames in narrow drawers.
- **Explicit Bucket Validation & Mutual Exclusion (`ui/src/pages/storage/_upload.vue`)**: Left **Select Bucket** empty when opening the Upload drawer from **All Buckets** (`__all__`), added inline `required` validation on submit, and made **Select Bucket** and **Or New Bucket Name** mutually exclusive (filling one clears the other).

### 🛡️ Studio Confirm Dialogs, Safety & Edit UX

- **Fixed-Width Confirm Dialogs & Text Wrapping (`ui/src/css/app.css`, `ui/src/utils/buefyUi.ts`, `ui/src/components/ConfirmDialog.vue`, `ui/src/pages/storage/_deleteBucket.vue`)**: Locked all Buefy confirm/prompt dialogs (`.dialog.modal .modal-card`) and `ConfirmDialog` to `width: min(460px, 95vw)` so dialogs no longer expand with text length, applied `overflow-wrap: anywhere` / `word-break: break-word` to titles and messages, and replaced non-wrapping `.tag.is-danger.is-light` alert notes with wrapping `.padi-dialog-warning-note` / `<b-message type="is-danger">` boxes.
- **Consistent Type-`delete` Safety Modals (`ui/src/pages/endpoints/_functionEditor.vue`, `ui/src/pages/table/_deleteTable.vue`, `ui/src/pages/table/IndexPage.vue`, `ui/src/pages/table/_structure.vue`)**: Standardized **Delete Server-Side Function** and **Drop Table** to match **Delete Bucket** (fixed `modal-w-460` card, danger alert message, and disabled confirm button until `delete` is typed). Extracted shared `_deleteTable.vue` used by both the **Tables** sidebar delete icon and the **Structure** drawer **Drop Table** button.
- **Skip No-Op Record Saves (`ui/src/pages/table/_record.vue`)**: In edit mode, clicking **Save Changes** when no editable field has changed now closes the drawer immediately without sending an `updateRecord` API request.
- **AI Context Doc Templates (`src/core/functions.rs`)**: Removed legacy record-bound `/api/files/{table}/{record_id}` documentation and updated JS SDK examples for `padi.storage` (`upload`, `getUrl`, `delete`) and `padi.fn` / `padi.custom`.

---

## [0.1.4] - 2026-12-20

### 🎨 Studio UI Redesign, Typography & Visual Polish

- **Settings Redesign (`ui/src/pages/settings/IndexPage.vue`, `_cron.vue`)**: Redesigned all Settings tabs with a section hero header, unified `.settings-card` / `.env-grid` / `.env-tile` / `.cron-stats-grid` cards, pill role chips, dashed empty states, and fixed flex/footer alignment typos.
- **Unified Global Form & Font Scale (`ui/src/css/app.css`)**: Standardized `.input.is-small` / `select.input.is-small` (`34px` height, `12px` font), `.button.is-small` (`32px` min-height, `12px` font), and field labels (`11px`) across all Studio pages.
- **Glass Sidebar Tuning (`ui/src/layouts/MainLayout.vue`)**: Adjusted sidebar background opacity (`0.86`/`0.90` default, `0.82`/`0.88` on desktop hover) with `backdrop-filter: blur(18px) saturate(145%)` for a balanced frosted-glass look.
- **Visual Query Builder Fixes (`ui/src/pages/queryBuilder/IndexPage.vue`)**: Added `display: flex; flex-direction: column; gap: 10px;` to `.qb-card`, aligned `+ Custom Expr` with `tag` sizing, added `mb-2` spacing on `GROUP BY`/`ORDER BY` sections, and added mobile responsive rules.

### 📱 Full Mobile Responsiveness & Unified Tables

- **Unified Responsive Tables (`<b-table mobile-cards>`)**: Converted **Storage**, **Admin Accounts**, **Backups & Restore**, and **Cron Tasks** tables to `<b-table mobile-cards class="padi-buefy-table">` matching **Tables**, added dark-mode mobile card styling in `app.css`, moved **Storage** `ACTIONS` to the first/top position for consistency, and fixed the `fa-play` icon class typo in `_cron.vue`.
- **Drawer Tab Scroll Controls**: Added mobile-only left/right (`‹`/`›`) scroll arrow buttons and mouse-wheel horizontal scrolling to split-sidebar drawer tabs (`ApiEndpointsDrawer`, Storage `_apiDocs`, Storage `_apiPreview`).
- **Standardized Mobile Sub-Sidebar Toggle Bars**: Upgraded mobile toggle bars across **Tables** (`Tables (N) ›`), **API Functions** (`List API (N) ›`), **Storage** (`Buckets (N) ›`), and **Settings** (`Settings (N) ›`) with quick `+` create actions and a shared `.padi-sub-close-btn` (`×`) drawer close button.

### 🔍 Consistent Search & Debounced Filtering

- **Unified Search Inputs (`app.css`)**: Standardized `.padi-search-wrap` (`34px` height, `8px` radius, clear `×` buttons) across Tables, Storage, and Settings.
- **Smart Debounced Auto-Filter (`Tables` & `Storage`)**: Applied `600ms` debounce with instant **Enter** (canceling pending timers and preventing duplicate fetches) on both **Tables** and **Storage**, and streamlined the **Tables** filter bar (magnifying-glass icon, removed `filter:` text, placeholder, and Search button).

### 🔒 Backend Security Hardening (`padiBase/src`)

- **RLS, Filter & Sort Hardening (`core/auth.rs`, `core/record.rs`)**: Added `has_balanced_parens` (max depth 16) before merging `client_filter` with RLS expressions, tracked parenthesis depth in `tokenize_filter`, removed the `admin`/`superadmin` short-circuit in `check_role_rule`, required the `tk` session claim in `check_claims_session`, blocked hidden sensitive columns from `sort`, and emitted canonical column names from `meta.columns`.
- **Path Traversal & Mass-Assignment Protection (`core/record.rs`, `api/records.rs`, `api/transactions.rs`, `api/auth_records.rs`)**: Validated custom record `id` values with `is_safe_segment` (including `create_record_tx` and multipart file uploads in `records::create`), added case-insensitive key stripping (`remove_key_ci` / `retain`) for protected fields, expanded `PRIVILEGED_AUTH_FIELDS` (`email_verified_at`, `password_hash`, `token_key`, `reset_token`), enforced `check_session` on `delete`, `import_records`, `delete_batch`, and `create_batch`, and hardened `first` to use `view_rule` with post-fetch permission checks.
- **Relation, Cache Key & Auth Flow Fixes (`api/records.rs`, `api/transactions.rs`, `api/auth_records.rs`)**: Deduplicated and capped `?with=` (max 16), intersected `?with=` with `admin_resource_relations`, scoped `build_search_cache_key` by `all`, `is_admin()`, and `collection_id`, invalidated table search caches on transaction commit, aligned email verification JWTs to store `col.id`, removed the inverted-timing `burn_dummy_verify` on forgot-password/request-verification, and fixed the verification message copy.
- **Storage Bucket, JS Functions & Middleware Safety (`api/files.rs`, `core/functions.rs`, `api/router.rs`, `core/response.rs`, `ui/mod.rs`)**: Normalized bucket names to lowercase with case-insensitive `storage_rules` lookup, added canonical path containment checks on bucket/file deletion, forced active MIME types to `application/octet-stream` on S3 uploads, replaced naive JS `config` parsing with string/comment-aware `extract_braced_object`, expanded protected override route prefixes, blocked sensitive env keys in `__padi_env` (unless `FUNCTIONS_ALLOW_SENSITIVE_ENV=true`), moved `admin_access_guard` outside `padi_response_middleware`, trusted `X-Forwarded-For` only when `TRUST_PROXY=true` (with zero-alloc `rsplit`), restricted disk `src/ui/static` lookups to development mode, and set `immutable` caching on hashed `assets/*` files.
- **Email, Realtime SSE & Self-Updater Hardening (`core/email.rs`, `api/realtime.rs`, `cli/updater.rs`)**: Applied `escape_html` in verification, password-changed, and admin-created email templates, validated `http://`/`https://` schemes for `app_url` links, re-validated JWT expiry and `check_claims_session` per SSE event with `list` field projection for non-admins, enforced `.https_only(true)` + GitHub host checks + 256 MiB caps + UUID temp names in the CLI self-updater.

### ⚡ Performance & Resource Efficiency (`padiBase/src`)

- **Bounded Caches, Backups & Anti-OOM (`core/cache.rs`, `api/backups.rs`, `core/functions.rs`, `api/router.rs`)**: Capped in-memory cache (`10,000` entries, `1 MiB`/value) with oldest-25% eviction and `shrink_to`, added 5s Redis connect/command timeouts and glob escaping in `del_prefix`, switched `.json` backup upload validation from DOM `serde_json::Value` to streaming `serde::de::IgnoredAny`, skipped symlinks in backup zipping, hid temp files in `list_backups`, added `private, no-store` + `nosniff` on backup downloads, added `+ 2 MiB` multipart framing headroom on `/api/backups/upload`, capped JS function `logs` (`200` entries / `64 KiB`) and response size (`10 MiB`), and added `HANDLER_GENERATION` eviction with `rt.run_gc()`.
- **Pooled S3, Streaming, Email Limit & Graceful Shutdown (`core/storage_s3.rs`, `api/files.rs`, `core/email.rs`, `api/records.rs`, `cli/commands.rs`)**: Cached `S3Client` in `from_env()`, streamed S3 downloads via `get_object_stream` (using `futures::stream::unfold` over `resp.chunk()`), moved `EMAIL_SEMAPHORE` acquisition into `send_email_with_config`, made `export_records` compact/projected without auto-loaded relations (plus `no-store`/`nosniff`), and added Unix `SIGTERM` handling with SQLite `PRAGMA wal_checkpoint(TRUNCATE);` on shutdown.
- **Runtime & Database Throughput (`core/auth.rs`, `core/response.rs`, `core/env.rs`, `core/functions.rs`, `core/db.rs`, `api/records.rs`)**: Added async Argon2 helpers (`hash_password_async` / `verify_password_async`) using `tokio::sync::Semaphore` + `spawn_blocking`, deduplicated `require_admin` session verification via `check_claims_session`, skipped response buffering when `RESPONSE_FORMAT=raw`, ensured `Env::ensure_loaded()` in `schema_cache_ttl_ms`, replaced round-robin JS worker queues with a bounded shared MPMC `SharedJobQueue` (max 256) that skips closed replies, switched SQLite transactions to `BEGIN IMMEDIATE`, added `acquire_timeout(10s)` / `idle_timeout(120s)` across DB pools (default `SQLITE_CACHE_SIZE_KB = 8_000`), added type-dispatched decoding in `mysql_row_to_json` / `pg_row_to_json`, avoided redundant `to_value` in `records::list` when search cache is off, and wrapped `create_batch` in a single DB transaction (`create_record_tx`).

---

## [0.1.3] - 2026-12-19

### 🔗 Physical Foreign Key Introspection on Sync

- **Automatic Foreign Key Detection (`src/core/db.rs`)**: Added `introspect_physical_foreign_keys()` to read physical database foreign key constraints during `sync_existing_tables()` across **MySQL/MariaDB** (`INFORMATION_SCHEMA.KEY_COLUMN_USAGE`), **PostgreSQL** (`information_schema`), and **SQLite** (`PRAGMA foreign_key_list`).
- **Auto-Populate Relation Metadata**: Added `apply_fk_to_schema_field()` to mark detected FK columns as `FieldType::Relation` with `options.targetTable`, `options.targetField`, and `options.sqlType = "FOREIGN KEY"` for both existing and newly synced tables, and invalidate the schema cache when updated.

### 🛠️ Studio UI Refactor (`collection` → `table`) & Fixes

- **Consistent `table` Naming Across Frontend (`ui/src/`)**: Renamed `useCollectionsStore` → `useTablesStore`, `sanitizeCollectionPayload` → `sanitizeTablePayload`, `collections` → `tables`, `activeCollection` → `activeTable`, `fetchCollections` → `fetchTables`, `selectCollection` → `selectTable`, `saveCollectionSchema` → `saveTableSchema`, `patchCollection` → `patchTable`, and `deleteCollection` → `deleteTable` across 12 UI files, plus `ApiExportModal` prop `activeCollection` / `:active-collection` → `activeTable` / `:active-table`.
- **Centralized Relation Normalization (`ui/src/stores/table.js`)**: Normalized legacy relation keys (`target_table`, `collectionId`, `collection_id`) into `options.targetTable` (and `targetField`) on load and stripped legacy keys on read/save.
- **Table Structure Relation Display (`ui/src/pages/table/_structure.vue`)**: Added case-insensitive name/ID target table resolution, `target_field` fallback, a `(not found)` dropdown fallback when a referenced table is missing from `store.tables`, and `{ immediate: true }` on the `props.modelValue` watcher for reliable async modal initialization.
- **Refined Sidebar Glass Effect (`ui/src/layouts/MainLayout.vue`)**: Increased sidebar background opacity (`0.94`/`0.97` default, `0.95`/`0.98` on desktop hover) and reduced blur/saturation (`blur(12px) saturate(120%)`) for better menu readability.

---

## [0.1.2] - 2026-12-17

### 📦 Storage Optimization & Bucket-First Architecture

- **Server-Side Pagination & Bucket-Scoped Scan (`GET /api/storage`)**: Added `page`, `limit` (default `60`, max `500`), and `type` (`image`, `pdf`, `media`, `other`, `all`) query parameters. `list_storage` now scans only the selected bucket directory (or S3 `prefix`) and evaluates search/type filters before calling local `metadata()` syscalls, returning `filtered_total`, `page`, `limit`, and `total_pages`.
- **Pure Bucket Storage (Removed Record-Bound File Routes)**: Removed legacy `/api/files/{collection}/{record_id}` and `/api/files/{collection}/{record_id}/{filename}` endpoints (`get_file`, `upload_file`, `delete_file`) as well as the `RECORD ID` column from the Storage UI; all uploads now target Storage Buckets (`/api/storage/{bucket}/{filename}`).
- **Lazy Thumbnails & Auto-WebP Upload**: Added `loading="lazy" decoding="async"` on Storage table/grid thumbnails, a pagination bar, and optional client-side raster image (`PNG`/`JPG`/`BMP`) optimization to **WebP** (max `2048px`, `0.85` quality) prior to upload.

### 🎨 Studio UI Redesign, Glass Sidebar & Mobile Responsiveness

- **PadiBase Brand Theme & Favicon**: Updated `new_ui` color palette to **Midnight Navy + Padi Gold + Electric Cyan** matching the new PadiBase logo and favicon, including dark-mode `.button.is-*.is-light` variations and high-contrast code/editor text.
- **Glassmorphism Hover Sidebar**: Replaced the top navigation bar with a collapsible `62px` → `244px` hover-to-open glass sidebar (`backdrop-filter: blur(24px) saturate(185%)`) and a slim glass topbar.
- **Responsive Drawers, Modals & Smooth Scroll**: Added mobile-responsive horizontal tab strips for split-pane drawers (`ApiEndpointsDrawer`, Storage API Docs/Preview), fixed flex wrapping on page headers, fixed inherited text color in nested `.padi-inline-menu` popups, and added smooth scroll-to-top when switching tabs.
- **Backup & Restore Docs**: Added SQLite vs MySQL/MariaDB/PostgreSQL backup & restore best practices to `PRODUCTION.md`, `MULTI_DATABASE.md`, and the Studio Quick Guide modal.

### ⚡ Realtime SSE Performance & Lag Reduction

- **Zero-Copy Broadcast & Pre-Serialization (`RealtimeEvent`)**: `RealtimeHub` now serializes each mutation payload **once** into a shared `Arc<str>` (`RealtimeEvent`) and distributes `Arc<RealtimeEvent>` across all local SSE subscribers without cloning `serde_json::Value` or re-serializing JSON per connection.
- **No-Subscriber Short-Circuit**: `RealtimeHub::broadcast` returns immediately when no local SSE subscribers or Redis Pub/Sub are active, and uses `RedisRealtimeEnvelopeRef` to avoid cloning payloads when publishing to Redis.
- **Configurable Broadcast Buffer (`REALTIME_CHANNEL_CAPACITY`)**: increased default broadcast channel capacity from `1024` to `4096` (configurable via `.env`, clamped to `256..=65536`) to prevent slow-consumer `lagged` drops under bursty writes.
- **Redis Pub/Sub Pipelining & Faster Reconnect**: `redis_publisher_loop` batches up to 64 queued `PUBLISH` commands into a single write/flush pipeline, while `redis_subscriber_loop` uses bounded exponential reconnect backoff (`500ms` → `3000ms`) and skips allocation when there are no local subscribers.
- **Server-Side Table Filtering & Fast-Path Auth on `GET /api/realtime`**:
  - Added optional `?tables=orders,messages` / `?table=orders` query filters to drop unrelated table events before collection lookup or permission checks.
  - Added admin fast-path (skips collection lookup and `check_permission`) and synchronous `db.get_cached_collection(...)` fast-path for non-admin subscribers.
  - Added `Cache-Control: no-cache, no-transform` and `X-Accel-Buffering: no` response headers to prevent proxy/CDN buffering.

### 🛠️ Studio UI, CLI Self-Updater & AI Context

- **CLI Self-Updater (`padiBase update`)**: Added `padiBase update` (with `--check` and `--force` flags) to check GitHub Releases (`wibiesana/PadiBase`), download the matching OS/architecture release archive or binary, create an automatic backup of the current executable (e.g. `padiBase.v0.1.1.bak.exe`), and extract/replace the binary safely.
- **Unified Visual Rule Builder & Single-Source RBAC Presets**: Extracted `VisualRuleBuilderModal.vue` and `accessRulePresets.js` as a single source of truth shared by both **Table Access Rules** (`ApiEndpointsDrawer`) and **API Functions** (`_functionEditor`), ensuring identical generated expressions (`public`, `@request.auth.id != ""`, `@request.auth.id != "" && created_by = @request.auth.id`, `@request.auth.role = "..."`), searchable Field & Value dropdowns, and responsive 3-column / 4-column CSS grids.
- **Removed Realtime Monitor Page**: removed the **Realtime Monitor** sidebar item, `/realtime` and `/logs` routes, and `pages/realtime/IndexPage.vue` from PadiBase Studio (`/_padibase/`). Backend `/api/realtime` SSE and per-table realtime toggles remain intact.
- **Standard Agent Skill Structure (`.agents/skills/padibase/SKILL.md`)**: `sync_ai_context` now generates PadiBase's auto-generated docs (`SKILL.md` with YAML frontmatter + `tables.md`, `api-list.md`, `auth-api.md`, `migrations.md`, `js-examples.md`, `js-sdk.md`, `roles.md`, `security-and-performance.md`, `reverse-proxy.md`) inside `.agents/skills/padibase/` and cleans up legacy flat `.agents/*.md` files so Antigravity and other Agent Skills-compatible tools auto-discover them.

### ⚙️ New Environment Variables

| Variable                    | Default | Purpose                                                      |
| --------------------------- | ------- | ------------------------------------------------------------ |
| `REALTIME_CHANNEL_CAPACITY` | `4096`  | In-memory Realtime SSE broadcast buffer size (`256..=65536`) |
| `REALTIME_MAX_CONNECTIONS`  | `1000`  | Maximum concurrent `/api/realtime` SSE connections           |

---

## [0.1.1] - 2026-12-13

### 🔒 Security Hardening

#### Client IP Resolution & Admin Access Guard

- **Spoof-Proof Client IP (`resolve_client_ip`)**: Rate limiter and `ADMIN_ALLOWED_IPS` now share a single resolver. `X-Forwarded-For` is read from the **right** (entries appended by your own proxies) instead of the left-most, client-controlled entry, so attackers can no longer bypass login rate limits or the admin IP allowlist by rotating the header. Forwarding headers are only honoured behind `TRUST_PROXY=true` or a loopback peer.
- **`TRUST_PROXY_HOPS`** (default `1`): number of trusted proxies in front of PadiBase (e.g. `2` for Cloudflare → nginx).
- **Fail-Closed Admin Allowlist**: when `ADMIN_ALLOWED_IPS` is set and the client IP cannot be determined, the request is rejected with `403` instead of being allowed through.
- **Complete Admin Route Coverage**: `ADMIN_ALLOWED_IPS` now also guards `/api/sql/*` (`/api/sql/query`, `/api/sql/execute`) and the per-collection `…/api-collection` / `…/export-api-collection` export routes.

#### Authentication & Account Safety

- **No Secrets in API Responses**: password-reset and e-mail-verification tokens are echoed back in responses only for local development (`APP_ENV` ≠ production **and** `APP_HOST` bound to loopback). Public deployments deliver them by e-mail only, preventing account takeover on servers left in `development` mode.
- **Verification Tokens Are Not Sessions**: JWTs with role `verification` (the e-mailed link) are rejected as Bearer / `?token=` credentials on every API route.
- **Anti-Enumeration**: `forgot-password` and `request-verification` return the same generic message for unknown accounts in production.
- **Login/Reset Identity Priority**: an exact e-mail match always wins over a `username` match, so nobody can lock out or hijack an address by registering it as their username.
- **Reset Token Validation**: tokens must be alphanumeric (≤ 128 chars), keeping LIKE wildcards out of the lookup pattern.
- **Immediate Admin Revocation**: deleting a superuser now immediately invalidates `SESSION_CACHE` so the deleted admin's token stops working right away instead of waiting for the 15s cache TTL.
- **Remember Me & Configurable Session Lifetimes**:
  - `POST /api/admins/auth-with-password` and `POST /api/{collection}/auth-with-password` (and `/login`) now accept optional `remember?: boolean`: `false` issues a short **1-day** session, `true` issues `JWT_REMEMBER_DAYS` (default **30 days** for users, `ADMIN_JWT_EXPIRY_DAYS` for admins), and omitted uses `JWT_EXPIRY_DAYS` (default **14 days**) / `ADMIN_JWT_EXPIRY_DAYS` (default **7 days**).
  - Token refresh (`auth-refresh`) and `change-password` now preserve the original session's duration so a non-remembered 1-day session is never silently extended to 14/30 days.
  - Added **Remember me** checkbox to the PadiBase Studio sign-in page (`/_padibase/`); unchecked sessions store tokens in `sessionStorage` only instead of `localStorage`.
  - Added `remember?: boolean` option to `padi.auth.login(...)`, `padi.admins.authWithPassword(...)`, and `padi.table(...).authWithPassword(...)` in `padi_js_sdk` (`AuthService`, `AdminService`, `RecordService`).

#### Backups, Storage & Cron

- **Backups Never Silently Truncate**: MySQL/MariaDB/PostgreSQL JSON dumps now abort with `500` (naming the failing table, temp file removed) when listing collections or fetching a chunk fails, instead of producing an incomplete "successful" backup.
- **Safer File Replacement**: when an upload replaces or clears an existing attachment (via `/api/files/*` or multipart record `PATCH`/`PUT`), the old file is deleted only **after** the record update succeeds (local & S3), and local upload errors are no longer silently ignored.
- **Optional Storage Quota (`STORAGE_MAX_TOTAL_MB`)**: default `0` (unlimited). When set, local uploads (bucket, `/api/files/*`, and multipart record create/update) are rejected with `507 Insufficient Storage` once the quota is reached.
- **Cron Reliability**: corrupt `cron_jobs` JSON now raises an error instead of being treated as "no jobs" (which wiped all jobs on the next save); a job still running on the node is skipped instead of piling up every minute; multi-statement SQL jobs are split with quote-awareness (semicolons inside string literals no longer break statements).

### ⚡ Performance & Stability

- **Bounded `ctx.http` Responses**: server-side JS `fetch`/`ctx.http` responses are capped at **5 MiB** (checked via `Content-Length` and while streaming) so large downloads cannot exhaust host RAM.
- **Bounded Redis Realtime Queue**: cross-node Realtime publishing uses a bounded channel (10 000 events); events are dropped instead of growing memory when Redis is slow or unreachable. Local SSE delivery is unaffected.

### ⚙️ New / Updated Environment Variables

| Variable                | Default | Purpose                                                           |
| ----------------------- | ------- | ----------------------------------------------------------------- |
| `TRUST_PROXY_HOPS`      | `1`     | Trusted reverse-proxy hops for `X-Forwarded-For`                  |
| `STORAGE_MAX_TOTAL_MB`  | `0`     | Total local storage quota (0 = unlimited)                         |
| `JWT_EXPIRY_DAYS`       | `14`    | Default user session lifetime (days)                              |
| `JWT_REMEMBER_DAYS`     | `30`    | User session lifetime when `remember: true` (days)                |
| `ADMIN_JWT_EXPIRY_DAYS` | `7`     | Superuser session lifetime when `remember` is true/omitted (days) |

> **Upgrade notes**: behind nginx, make sure the proxy _appends_ to `X-Forwarded-For` (`proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;`). Local development with `APP_HOST=0.0.0.0` no longer returns `reset_token` / verification `token` in responses — use `127.0.0.1` or read the e-mail.

### 🌐 Public SPA & Static Site Hosting (`padi_public`)

- **Env-Controlled Public Hosting (`PADI_PUBLIC_ENABLED` & `PADI_PUBLIC_DIR`)**:
  - Added `PADI_PUBLIC_ENABLED` (default `false`) and `PADI_PUBLIC_DIR` (default `./padi_public`) in `.env` to host a built SPA or static website directly at `/`, and exposed both in `runtime_env` via `GET /api/settings`.
- **First-Run Console Setup & Lightweight "Under Development" Page**:
  - Added `PADI_PUBLIC_ENABLED` and `PADI_PUBLIC_DIR` prompts to the first-run interactive console setup wizard (`padiBase init` / initial `padiBase serve` without `.env`), and logged `public: on/off` plus the active public URL and directory on startup.
  - When `PADI_PUBLIC_ENABLED=true`, PadiBase automatically initializes `PADI_PUBLIC_DIR` with a lightweight default _"Under Development"_ `index.html` if `index.html` does not already exist (without overwriting existing files).
- **High-Throughput Static & SPA Serving (`serve_padi_public`)**:
  - Serves static files via `ReaderStream` with `Content-Length`, `GET`/`HEAD`-only enforcement (bodyless `HEAD` responses), proxy/CDN-compatible `ETag` / `304 Not Modified` (including weak `W/` and multi-ETag matching), `text/html; charset=utf-8`, `Cache-Control` (`must-revalidate` for HTML, `immutable` for `assets/`, `_app/`, and `.woff`/`.woff2`), path traversal & dotfile protection, and SPA fallback to `index.html` for non-asset routes.
  - Serves `/favicon.ico` and `/favicon.svg` from `padi_public` when enabled and present, falling back to the Admin UI favicon.
- **Explicit Admin Routing & API Isolation**:
  - Removed automatic `/` redirect to `/_padibase/`; when `PADI_PUBLIC_ENABLED=false` (or `index.html` is absent), `/` returns `404 Not Found` and `/_padibase/` is only accessible when explicitly visited.
  - Updated `is_admin_ui_route` so `ADMIN_UI_ENABLED=false` and `ADMIN_ALLOWED_IPS` only guard `/_padibase` and `/dashboard`, not `/`.
  - Bypassed API rate-limiter and session checks in `padi_response_middleware` for non-API/static routes so SPA asset traffic does not contend with `/api/*`.

### 🛡️ Studio & API Improvements

- **Superuser Password Management in Studio UI**:
  - Added a dedicated **Change Password** button and modal dialog in **Settings → Admin Accounts** (`/_padibase/`) to update any superuser's password and rotate their `tokenKey`.
- **Streamlined API Root (`GET /api/`)**:
  - Simplified `/api/` to return concise service metadata (`name` from `APP_NAME`, `description`, `version`, `status`, `app_env`, `is_production`) without exposing internal endpoint maps or database driver details.

---

## [0.1.0] - 2026-12-09

### 🚀 Initial Release — PadiBase BaaS Engine in Rust, Studio UI & JS SDK

#### ⚙️ Core BaaS Engine & Multi-Database

- Single executable binary powered by **Axum 0.8**, **Tokio**, **SQLx 0.8**, and **`rust-embed`**.
- **Multi-Database Driver Support**: Embedded **SQLite (WAL Mode)**, **MySQL**, **MariaDB**, and **PostgreSQL**.
- **Argon2id + JWT Authentication**: Protected Admin Gateway, Superuser creation wizard, and complete user auth flows.
- **Realtime SSE Broadcaster**: Live `/api/realtime` streaming on record creations, updates, and deletions.
- **Online Atomic SQLite Backups**: Snapshot creation (`VACUUM INTO`), download, upload, and 1-click restore.
- **1-Click Postman v2.1.0 Exporter**: CLI (`padiBase api-collection --force`) and Dashboard JSON exporter.

#### ⚡ Server-Side JS Functions & Route Overrides (`/api/fn/*`)

- Embedded pure-Rust JavaScript engine with **in-memory source cache**, **pre-compiled JS worker pool**, and automatic **hot-reload** from `./padi_functions/*.js` without recompiling the binary.
- Full `ctx` API: `ctx.db.query`, `ctx.db.queryOne`, `ctx.db.execute`, `ctx.db.paginate` / `tx.paginate`, atomic `ctx.db.transaction`, `ctx.http`, `ctx.crypto` (`hmacSha256`, `sha256`, `uuid`), `ctx.env`, `ctx.auth`, `ctx.log`, `ctx.json`, and `ctx.error`.
- **Route Overrides (`config.route` & `req.params`)**: Expose custom routes or override built-in collection endpoints (e.g. `route: "/api/orders/:id"` or `route: "/api/collections/orders/records"`), supporting multi-line/single-line `export const config = { ... }` and `// @route` / `// @description` directives.
- **Active Record Auto-Realtime SSE**: `ctx.collection(name).create / update / save / delete` automatically broadcasts `RealtimeMessage` events when `realtime` is enabled (queuing inside `ctx.db.transaction(...)` until commit).
- **AI-Ready Context**: Auto-generates `padi_functions/padibase.d.ts` and `padi_functions/AGENTS.md` on startup and schema changes, plus **Copy AI Prompt**, **Path Params (`req.params`)** in the Live Test Runner, and 1-click **Create JS Function** conversion from Visual Query Builder.

#### 🛠️ PadiBase Studio (`/_padibase/`)

- **Visual SQL Query Builder & Advanced Aggregate Engine**: Interactive SQL designer (`SELECT`, `SELECT DISTINCT`, `INSERT`, `UPDATE`, `DELETE`, `COUNT`), **1-Click Auto-Detect Relations**, **Nested JSON Object Relations (`JSON_OBJECT`)** vs **Flat Columns**, full aggregate suite (`COUNT`, `SUM`, `COALESCE`, `AVG`, `ROUND`, `MIN`, `MAX`, `GROUP_CONCAT`, `GROUP BY`, `HAVING`), and **Multi-Table Atomic Transactions** (`:last_insert_id`).
- **Unified Custom API (`SQL & JS`)**: Consolidated SQL & JS Functions workspace with `ALL | SQL | JS FN | OVERRIDE` filters, **Access Rule + Visual Rule Builder**, **Quick Query Builder (`ctx.db`)**, **Starter Templates**, and **Live Test Runner** (replacing legacy `/api/endpoints`, `/api/custom/*`, and `/api/e/*` endpoints while keeping admin-only `/api/sql` and `/api/transactions`).
- **Bucket Storage Explorer (`railStorageBtn`)**: Buckets sidebar, disk usage metrics, Table & Grid Cards view, MIME type filters, Lightbox preview, 1-Click Copy URL, Upload Slide-Over Drawer, and **Zero Orphaned Files** lifecycle cleanup.
- **Unified API Endpoints & Access Rules Modal**: Independent `list_rule` vs `all_rule`, quick role presets (`Auth`, `Public`, `Owner`, `Admin`), RBAC expressions, **Server-Side Field Projections**, and **2-Level Relations System** (`auto_load_relations`, per-endpoint overrides, `?with=`).
- **Cron & Scheduled Tasks UI + Visual Schedule Builder**: **Settings → Cron & Tasks** tab with live stats, execution logs, Visual Schedule Builder (_Interval_, _Daily_, _Specific Days_, _Monthly_, _Yearly_, _Custom_), and `function`, `sql`, and `http` job types.
- **SMTP Mailer & Ergonomic UI**: Customizable HTML Email Templates with live iframe preview modal, SMTP test sender, and custom `#padiConfirmModal` / `#padiPromptModal` dialogs.

#### 🌾 Official PadiBase JavaScript / TypeScript SDK (`padi_js_sdk`)

- Zero external dependencies, Shared Singleton pattern, Direct HTTP methods (`padi.get`, `padi.post`, `padi.patch`, `padi.delete`), `padi.table()` CRUD, reactive `authStore`, Auto Realtime SSE subscriptions (`subscribe`), `padi.cron` (`CronService`), and `padi.functions` / `padi.fn()` (`FunctionService`).
