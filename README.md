# 🌾 PadiBase (Backend-as-a-Service in Rust)

**PadiBase** is a modern Backend-as-a-Service (BaaS) inspired by [PocketBase](https://pocketbase.io), built from scratch in **Rust**. PadiBase is designed for high performance, massive concurrency, low memory footprint, and is packaged as a **single executable binary** with zero external runtime dependencies.

---

## ⚡ Key Features

- **🚀 Multi-Database Engine (SQLite, MySQL, MariaDB, PostgreSQL)**:
  Supports embedded SQLite (WAL Mode) out of the box with zero setup, as well as direct connections to **MySQL**, **MariaDB**, and **PostgreSQL** via `DATABASE_URL` / `.env` / `--db-url` CLI flag.
- **🔐 Protected Admin Gateway**:
  Requires admin authentication before accessing Settings or Collections. Includes a first-time Superuser creation wizard on initial startup.
- **🛡️ Modern Security & Cryptography**:
  Uses **Argon2id** (gold-standard password hashing) and **JWT (JSON Web Token)** for secure stateless authentication.
- **📦 Dynamic Schema & Collections**:
  Create and manage collections (Base Collection & Auth Collection) at runtime. SQLite database schemas are automatically synchronized (`CREATE TABLE` and `ALTER TABLE`).
- **⚡ Real-time SSE (Server-Sent Events)**:
  Every data mutation (`create`, `update`, `delete`) is broadcast in real time to subscribed clients via SSE `/api/realtime`.
- **💾 Full System Backup & Restore**:
  Online atomic SQLite database snapshots via WAL checkpoint & `VACUUM INTO`. Supports downloading backups, restoring, and deleting snapshots.
- **💻 Embedded Admin Dashboard**:
  A modern, responsive web dashboard embedded directly inside the binary via `rust-embed` and served at `/_padibase/` (supporting SPA routes such as `/_padibase/tables` and `/_padibase/monitor`).
- **📁 File Storage System & Supabase-Style Storage Explorer**:
  Media and attachment storage management with directory traversal protection, automatic cleanup, and an interactive **Storage** dashboard menu (Buckets, File Explorer, Upload Modal, Preview Lightbox, 1-Click Copy URL).
- **🛠️ Visual SQL Query Builder & Advanced Aggregation**:
  Interactive visual SQL query designer with live preview, live parameter binding, JOINs, atomic multi-table transactions, and full calculation & aggregation support (`COUNT`, `SUM`, `AVG`, `MIN`, `MAX`, `COALESCE`, `ROUND`, `GROUP_CONCAT`, `GROUP BY`, `HAVING`, `DISTINCT`).
- **🛡️ Granular API Access Rules & RBAC (`list` vs `all` separation)**:
  Independent access control between `list` (paginated) and `all` (unpaginated list, Padi Rust style) integrated into the unified *API Endpoints & Rules* modal, with clean default roles (`admin` and `user`).
- **💎 Custom Confirmation Modal & Ergonomic Table Experience**:
  Replaces native browser dialogs with modern interactive confirmation modals (Danger, Warning, Info, Primary), keyboard shortcut support (<kbd>Esc</kbd> / <kbd>Enter</kbd>), and safe table interactions (edit drawer only opens via the Edit button).
- **📑 API Collection Exporter (Postman & REST Client)**:
  Export all collections or a single collection into standard **Postman Collection v2.1.0** format ready to import into **Postman**, **Insomnia**, **Thunder Client**, **Bruno**, or **VS Code REST Client**, complete with environment variables (`base_url`, `auth_token`, id variables), automatic sample request bodies, and post-response test scripts.

---

## 🏗️ Project Structure

```
PadiBase/
├── .github/
│   └── workflows/
│       └── release.yml     # GitHub Actions Multi-OS release build (Windows, Linux, macOS)
├── Cargo.toml
├── ui/                     # Admin Dashboard Frontend Source (Quasar / Vue 3 SPA)
├── src/
│   ├── lib.rs              # Library exports & App State
│   ├── main.rs             # Application entrypoint & Tracing logger
│   ├── core/               # BaaS Engine
│   │   ├── app.rs          # App state, directory storage & lifecycle
│   │   ├── auth.rs         # Argon2id hashing & JWT token generator
│   │   ├── db.rs           # SQLite pool & dynamic schema migrations
│   │   ├── record.rs       # Dynamic record CRUD & pagination
│   │   ├── schema.rs       # Collection & Schema field definitions
│   │   └── realtime.rs     # Pub/Sub hub tokio broadcast channel
│   ├── api/                # Axum REST & SSE Handlers
│   │   ├── router.rs       # Routing & CORS middlewares
│   │   ├── admins.rs       # Admin auth & superuser creation
│   │   ├── collections.rs  # Schema collection CRUD
│   │   ├── records.rs      # Dynamic records CRUD
│   │   ├── auth_records.rs # User/client login
│   │   ├── realtime.rs     # Realtime SSE stream
│   │   ├── files.rs        # Static file attachment serving
│   │   └── health.rs       # Health check endpoint
│   ├── ui/                 # Embedded Admin Dashboard
│   │   ├── mod.rs          # rust-embed handler
│   │   └── static/         # Quasar SPA build output (embedded into binary)
│   └── cli/                # Command Line Interface
│       └── commands.rs     # Clap commands (serve, admin create, version)
```

---

## 🚀 Getting Started

### 1. Running the BaaS Server

```bash
# Default (Embedded SQLite at ./padi_data/data.db)
cargo run -- serve --http 127.0.0.1:8085 --dir ./padi_data

# Using MySQL / MariaDB
cargo run -- serve --db-url "mysql://root:password@127.0.0.1:3306/PadiBase"
cargo run -- serve --db-url "mariadb://root:password@127.0.0.1:3306/PadiBase"

# Using PostgreSQL
cargo run -- serve --db-url "postgres://postgres:password@127.0.0.1:5432/PadiBase"
```

Or configure via a `.env` file (compatible with **Padi Rust Api Framework**):
```env
DB_DRIVER=mysql        # sqlite | mysql | mariadb | pgsql | postgres
DB_HOST=127.0.0.1
DB_PORT=3306
DB_DATABASE=PadiBase
DB_USERNAME=root
DB_PASSWORD=secret
```
Open in your browser:
- **Admin Dashboard**: [http://127.0.0.1:8085/_padibase/](http://127.0.0.1:8085/_padibase/)
- **REST API**: [http://127.0.0.1:8085/api/](http://127.0.0.1:8085/api/)

### 2. Development Mode & Release Build

#### Development Mode (Backend + Frontend HMR)
```bash
# Terminal 1: Rust Backend
cargo run

# Terminal 2: Quasar Frontend (HMR / live-reload)
cd ui
npm install
npm run dev
```

#### Local Release Build (Single Executable Binary)
Because `rust-embed` embeds assets from `src/ui/static/` at Rust compile time, build the frontend first before running `cargo build --release`:
```bash
cd ui
npm ci
npx quasar build
cd ..
cargo build --release
```
The compiled binary will be available at `target/release/padiBase` (or `target/release/padiBase.exe` on Windows).

#### Automated Multi-OS Release (Windows, Linux, macOS)
The [`.github/workflows/release.yml`](.github/workflows/release.yml) workflow automatically builds the frontend and Rust binary for:
- **Windows** (`x86_64-pc-windows-msvc`) — `.zip`
- **Linux** (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`) — `.tar.gz`
- **macOS** (`x86_64-apple-darwin`, `aarch64-apple-darwin`) — `.tar.gz`

Simply push a version tag (e.g., `v0.1.0`) to publish a GitHub Release with all binary archives and `SHA256SUMS.txt`:
```bash
git tag v0.1.0
git push origin v0.1.0
```

### 3. Creating an Admin Account via CLI

```bash
cargo run -- admin create admin@example.com "secret_password_123"
```

### 4. Exporting API Collections for REST Clients (Padi Rust Style)

Just like in **Padi Rust**, you can export API Collection specifications in **Postman Collection v2.1.0** format ready to import into **Postman**, **Insomnia**, **Thunder Client**, **Bruno**, or **VS Code REST Client**:

```bash
# Export all collections & full system API collection to ./api_collection
cargo run -- api-collection --force

# Export a specific collection only (e.g., users)
cargo run -- api-collection --collection users --force

# Customize output directory & base URL
cargo run -- api-collection --output ./my_collections --base-url "http://127.0.0.1:8085"
```

Generated files in `./api_collection/`:
- `padi_base_api_collection.json` : Complete master collection covering all system endpoints, admin gateway, schema management, backups, and all per-collection folders.
- `<collection>_collection.json` : Modular collection for each table (full CRUD, Padi Rust-style `/:collection/all` endpoints, realtime SSE, export, import, plus auto-save token/id via test scripts).

---

## 🔐 Admin Dashboard Protection Flow

1. On first visit in the browser (`/dashboard/`):
   - The system checks whether an admin exists on the backend (`/api/admins/has-admins`).
   - If no admin exists yet, the **"Create First Superuser"** screen is shown.
   - If an admin already exists, the **"Admin Authentication"** login screen is shown.
2. **Collections Data**, **Records**, and **Settings** pages are fully protected and can only be accessed after successful login.
3. The token is stored securely in the browser session and can be logged out at any time.

---

## 📡 REST API Documentation

### Health Check
- `GET /api/health`

### 📑 REST Client API Collection Export
- `GET /api/api-collection` (or `?download=true`) : Export the complete master Postman Collection v2.1.0 for all system endpoints and all collections.
- `GET /api/collections/:collection/api-collection` (or `?download=true`) : Export a Postman Collection v2.1.0 for a single collection.
- Direct download buttons are also available in the **Admin Dashboard UI** (`/dashboard/`) via the JSON dropdown menu and inside the **API Explorer** (`Endpoints`) modal.

### Admin Endpoints
- `GET /api/admins/has-admins` : Check if a superuser exists
- `POST /api/admins` : Create a new admin account
- `POST /api/admins/auth-with-password` : Admin login (`identity`, `password`)

### Collections Management
- `GET /api/collections` : List all collections
- `POST /api/collections` : Create a new collection (automatically creates the SQL table)
- `GET /api/collections/:name_or_id` : Get collection schema details
- `PATCH /api/collections/:name_or_id` : Update collection schema
- `DELETE /api/collections/:name_or_id` : Delete collection & drop table

### Dynamic Records CRUD & All Records (Padi Rust)
- `GET /api/collections/:collection/records?page=1&perPage=30&sort=-created` : List paginated records (or `?all=true` / `?perPage=-1` for all records)
- `GET /api/collections/:collection/records/all` : Fetch **all records** (List All) without pagination, just like Padi Rust
- `GET /api/collections/:collection/all` : Shortcut endpoint for List All
- `GET /api/:collection/all` (or `/:collection/all`) : Padi Rust-style route to fetch all records (`?sort_by=id&order=desc&search=...`)
- `POST /api/collections/:collection/records` : Insert a new record (requires logged-in user by default)
- `GET /api/collections/:collection/records/:id` : Fetch a single record
- `PATCH /api/collections/:collection/records/:id` : Update a record (requires logged-in user by default)
- `DELETE /api/collections/:collection/records/:id` : Delete a record (requires logged-in user by default)

### 🔐 Auth Endpoints (Login, Register, Forgot & Reset Password, Profile)
- `POST /api/auth/register` (or `POST /api/collections/:collection/register`) : Register a new user and immediately return a JWT `token` along with the user `record`.
- `POST /api/auth/login` (or `POST /api/collections/:collection/auth-with-password`) : Login using `identity` / `email` / `username` and `password`.
- `POST /api/auth/forgot-password` (or `POST /api/collections/:collection/forgot-password`) : Generate a password reset token (`reset_token`) based on email/username.
- `POST /api/auth/reset-password` (or `POST /api/collections/:collection/reset-password`) : Reset password using a one-time `token` and a new `password`.
- `POST /api/auth/change-password` (or `POST /api/collections/:collection/change-password`) : Change password for the currently logged-in user (`oldPassword`, `newPassword`).
- `GET /api/auth/me` & `POST /api/auth/refresh` (or `GET /api/collections/:collection/me`) : Fetch the currently logged-in user's profile and refresh the JWT token.

### 🔄 Atomic Database Transactions, Batch & Custom SQL
- `POST /api/transactions` (or `POST /api/batch`) : Execute multiple operations (`create`, `update`, `delete`, or `sql`) within **a single atomic database transaction (`BEGIN` ... `COMMIT` / `ROLLBACK`)**. If any step fails, all preceding operations are automatically rolled back.
- `POST /api/sql` (or `POST /api/sql/query`) : Execute parameterized custom SQL queries (`SELECT ... JOIN ... GROUP BY`, etc.) for Superadmin/Admin only.
- `ANY /api/fn/*` (plus `config.route` overrides) : Execute **Server-Side JS Functions** from `./padi_functions/*.js` with Active Record support (`ctx.collection()`), auto-realtime SSE, `ctx.db.paginate()`, and atomic transactions `ctx.db.transaction()`.

---

## 🔒 Security & API Access Rules (Default Logged-in Requirement)

By default, **PadiBase enforces authentication and RBAC-based security**:
1. **Default Create, Update, and Delete**:
   - `create`, `update`, and `delete` operations **require an authenticated user by default** (`@request.auth.id != ""`, either via an admin token or a user token from an auth collection).
   - Anonymous / public requests without an `Authorization: Bearer <token>` header are rejected with **`401 Unauthorized`**.
2. **Independent Access Control for `list` vs `all`**:
   - **`list_rule`**: Controls access for paginated reads (`GET /api/:collection?page=1&perPage=30`).
   - **`all_rule`**: Controls access specifically for **unpaginated bulk reads** (`GET /api/:collection/all` and data exports). This gives you the flexibility to keep paginated lists `public` while restricting bulk `all` reads to authenticated users or `admin`.
3. **Role-Based Authorization (`users.role` / RBAC)**:
   - Supports restricting specific actions based on the logged-in user's role (concise defaults: `admin` and `user`, plus custom roles created in Settings).
   - Roles are automatically read from the `role` column in the `users` table upon login and embedded into JWT Claims.
   - Supported rule expression formats:
     - `@request.auth.role = 'admin'` or `@request.auth.role = 'user'`
     - `@request.auth.role in ['admin', 'manager']`
     - `admin, user` (flexible shortcut format)
     - `role: admin, user`
   - Superadmins / Admins always have full access (*bypass*).
4. **Fully Integrated in the "API Endpoints & Rules" Modal**:
   - Access Rules configuration is now unified directly inside the **API Endpoints & Rules** modal (previously separated in the Structure Drawer), allowing developers to view REST endpoint specs and configure security rules side by side.
   - Quick preset buttons included:
     - `Auth (Default)`: Requires login (`@request.auth.id != ""`).
     - `Public`: Open to everyone (`public`).
     - `Owner`: Only the record owner (`id = @request.auth.id` or `user_id = @request.auth.id`).
     - `Admin`: Administrators only (`@request.auth.role = 'admin'`).

5. **API Resource & Field Projections (Padi/Laravel-style Resource Transformer)**:
   - Integrated directly inside the **API Endpoints & Rules** modal. Developers can select which columns are exposed to clients for each read endpoint:
     - `GET /api/:collection` (Paginated list)
     - `GET /api/:collection/all` (Unpaginated all records)
     - `GET /api/:collection/:id` (Single record detail)
   - **Server-Side Protection**: Columns not selected by the admin are never sent to the client, even if the client explicitly requests them via `?fields=...`. Clients can only narrow columns within the admin-allowed projection.

6. **2-Level Relations System**:
   - **Level 1 (Table Options Master Switch)**: `auto_load_relations` (ON/OFF) sets the default eager-loading behavior for table relations.
   - **Level 2 (Resource Endpoint Level)**: Each endpoint can either follow the table default (`Inherit Table Default`) or specify custom relations (e.g., load only `user` and `chapter`, or disable relations entirely on `list` for maximum performance).
   - **Client Query Precedence**: Dynamic client requests via `?with=user,chapter` or `?expand=...` take highest precedence.

7. **Modern Modal Dialogs (No Browser Native `prompt`)**:
   - Replaces all native browser dialogs (`window.prompt`) with responsive, modern modals.
   - Includes real-time table name validation (preventing illegal characters, empty names, or conflicts with system tables), auto-focus, and keyboard support (<kbd>Enter</kbd> to save, <kbd>Esc</kbd> to cancel).

---

## 🛠️ Visual SQL Builder & Advanced Aggregate Engine

PadiBase comes with an integrated **Visual SQL Builder** in `/dashboard/` to visually design complex database queries with dynamic parameter binding and live test execution:

### 1. Visual Design Features:
- **Core SQL Operations**: Supports `SELECT`, `INSERT`, `UPDATE`, `DELETE`, and `COUNT`.
- **`SELECT DISTINCT` Support**: One-click checkbox to filter duplicate rows.
- **Interactive Table JOINs**: Easily connect related tables using `LEFT JOIN`, `INNER JOIN`, or `RIGHT JOIN`.
- **Multi-Table Atomic Transactions**: Chain multiple table mutations in a single atomic transaction (`BEGIN ... COMMIT`) with automatic referencing of newly inserted IDs via `:last_insert_id`.
- **WHERE Clause Builder**: Build dynamic filters based on parameters (`:param`) or auth tokens (`@request.auth.id`), complete with an *"👤 Own Create Only"* preset button.

### 2. Full Calculation & Aggregate Functions:
Add multiple calculations directly into your query with custom aliases:
- **`COUNT(*)`**: Total row count.
- **`COUNT(col)`**: Count non-NULL rows for a column.
- **`COUNT(DISTINCT col)`**: Count unique values.
- **`SUM(col)`**: Sum numeric column values.
- **`COALESCE(SUM(col), 0)`**: Safe sum returning `0` instead of `NULL` on empty sets.
- **`AVG(col)`**: Calculate average value.
- **`ROUND(AVG(col), 2)`**: Average rounded to 2 decimal places.
- **`MIN(col)`**: Minimum value / earliest date.
- **`MAX(col)`**: Maximum value / latest date.
- **`GROUP_CONCAT(col)`**: Concatenate row text values into a comma-separated string.

### 3. Grouping & Aggregate Filtering (`GROUP BY` & `HAVING`):
- **Group By Chips**: Click column names (e.g. `is_active`, `category`, `status`) to automatically add a `GROUP BY` clause.
- **HAVING Clause**: Filter grouped aggregate results (e.g. `count > 1` or `SUM(id) >= 100`).
- **Dynamic Sorting (`ORDER BY`)**: The sort dropdown automatically detects custom aggregate aliases you defined (e.g., `ORDER BY count DESC` or `ORDER BY total_value DESC`).

### 4. Clean SQL Comment Handling (`--` & `/* */`):
- The PadiBase backend engine automatically strips leading SQL comment headers (`-- ...` and `/* ... */`) when detecting statement types, ensuring `SELECT` queries with comment headers still execute and return rows properly.
- The debug query profiler in JSON responses (`debug.queries`) automatically strips banner comment lines so query logs stay concise and focused on pure SQL.

### 5. Nested JSON Object Relations:
- **⚡ Auto-Detect Relations Button**:
  With one click on *⚡ Auto-Detect Relations* in the Table JOINs card, the builder scans foreign key columns (`user_id`, `chapter_id`, etc.) on the selected table, matches their target tables, and configures nested object JOINs automatically.
- **Output Toggle: Nested Object vs Flat Columns**:
  Each JOIN row offers output format options:
  - **📦 Nested Object**: Produces nested objects like `"user": { "id": 4, "username": "alina" }` and `"chapter": { "id": 486, "title": "Chapter 1: 18:47" }`.
  - **📄 Flat Columns**: Produces standard aliased columns like `users_username`.
- **Dynamic Object Key & Field Selector**:
  Customize the relation key name (e.g., `user`, `chapter`) and pick specific fields to include in the nested object.
- **Native `JSON_OBJECT(...)` SQL Syntax**:
  The builder generates queries using native `JSON_OBJECT('id', u.id, 'username', u.username) AS user` compatible with SQLite, MySQL, and PostgreSQL.
- **Backend Auto-Parsing JSON Response**:
  PadiBase's response serializer automatically detects JSON strings produced by `JSON_OBJECT` and parses them into native JSON objects/arrays without escaped quotes (`\"`).

---

## 💎 Modern UI Experience & Confirmation System

1. **Global Custom Confirmation Modal (`#padiConfirmModal`)**:
   - All native browser `confirm(...)` pop-ups have been replaced with modern custom modals featuring `backdrop-blur-xs`, smooth card animations, and contextual icon badges:
     - **Danger (Rose)**: Delete records, delete storage files, drop tables, delete endpoints/roles/admins.
     - **Warning (Amber)**: Restore database snapshot backups.
     - **Info (Teal)**: Send user verification emails, toggle account verification.
   - **Keyboard Navigation**: Supports <kbd>Esc</kbd> to cancel and <kbd>Enter</kbd> to confirm.
2. **Global Custom Prompt & Rename Modal (`#padiPromptModal`)**:
   - Replaces native `prompt(...)` dialogs (previously used when renaming tables/collections) with a matching interactive modal:
     - Includes an icon badge, input label with icon prefix, and helper hint text.
     - **Real-Time Input Validation**: Automatically checks for empty names, illegal characters (spaces/symbols other than underscore), or conflicting/existing table names before sending the request.
     - **Keyboard Shortcuts**: Input is auto-focused and selected on open; press <kbd>Enter</kbd> to save and <kbd>Esc</kbd> to cancel.
3. **Safe Data Table Interactions**:
   - Clicking a table row (`<tr>`) no longer accidentally opens the record edit drawer.
   - The record editor form only opens when clicking the yellow **Edit** button in the actions column.
4. **Navigation Ergonomics**:
   - **Settings & System** is neatly positioned at the bottom of the left navigation rail (below Visual SQL Builder).

---

## 🔗 Table Relations & Eager Loading

PadiBase automatically detects inter-table relationships without complex configuration, using smart database introspection and standard naming conventions (compatible with **Padi Rust** style).

### 1. How Relations Are Detected

PadiBase resolves related tables in two primary ways:

#### A. Column Naming Convention Fallback
If a column ends with `_id` or `Id` (e.g., `user_id`, `creator_id`, `category_id`, `author_id`):
1. **Base Name Extraction**: PadiBase strips the `_id` or `Id` suffix to obtain the base entity name:
   - `user_id` $\rightarrow$ `user`
   - `author_id` $\rightarrow$ `author`
   - `category_id` $\rightarrow$ `category`
2. **Automatic Table Matching**: PadiBase matches the base name against available tables in the database:
   - Singular: `user`, `author`, `category`
   - Plural (`+s`): `users`, `authors`
   - Plural (`+es`): `categories`, `classes`
3. If a matching table is found, the column is **automatically linked to that target table** on primary key `id`.

> [!TIP]
> **Professional Relations in Admin Dashboard (`/dashboard/`)**:
> When you select the **`relation`** field type (or click the **`Relation ID`** button):
> 1. The dashboard interactively displays a **`References: [Target Table] . [Target Field]`** dropdown.
> 2. PadiBase automatically introspects the target table and **matches the physical column data type** (e.g., if `teachers.id` is `INT` / `BIGINT`, the relation column is created as `INT` / `BIGINT`, not arbitrary text).
> 3. PadiBase automatically creates a physical **`FOREIGN KEY (...) REFERENCES ...`** constraint in SQL (SQLite, MySQL, PostgreSQL) when the table is created or updated!

#### B. Physical Foreign Key Constraints
If your table in SQLite, MySQL/MariaDB, or PostgreSQL already has a formal `FOREIGN KEY` constraint:
```sql
CONSTRAINT fk_user FOREIGN KEY (user_id) REFERENCES users(id)
```
PadiBase detects it natively:
- **SQLite**: Introspects via `PRAGMA foreign_key_list('table_name')`.
- **MySQL / MariaDB**: Reads `INFORMATION_SCHEMA.KEY_COLUMN_USAGE`.
- **PostgreSQL**: Reads `information_schema.table_constraints` & `constraint_column_usage`.

The target table (`target_table`) and target primary key (`target_pk`) are accurately linked according to your physical database schema.

---

### 2. Auto Load Relations & Eager Loading (No N+1 Problem)

- **Zero N+1 & Memory-Efficient**: Eager loading uses **1 batch query** (`WHERE id IN (...)`) per relation rather than per-row queries, keeping it fast and light on database connections.
- **Heuristic Display Column Resolution**: PadiBase smartly selects representative display columns (such as `name`, `username`, `title`, `nama`, `label`) alongside the target primary key:
  ```json
  {
    "id": 1,
    "user_id": 5,
    "score": 95,
    "user": {
      "id": 5,
      "name": "Budi Santoso",
      "email": "budi@example.com"
    }
  }
  ```

---

### 3. Configuration & API Usage

- **Global Setting in `.env`**:
  ```env
  AUTO_LOAD_RELATIONS=false   # true: Eager load relations for ALL tables by default
                              # false: Follow per-table settings in Dashboard
  ```
- **Per-Table Setting in Admin Dashboard (`/dashboard/`)**:
  - Open the desired table in Dashboard &rarr; open **Table Settings**.
  - Toggle **"Auto Load Relations (Eager Loading)"** (`ON` / `OFF`).
  - When enabled, every record query on this table automatically includes its relation data.
- **Explicit API Query Parameters**:
  - `?with=user,category` : Load specific relations only.
  - `?with=*` or `?auto_load=true` : Load all detected relations for this request.
  - `?with=none` or `?auto_load=false` : Disable relation loading for maximum performance and minimal payload.

---

### 4. Relation Automation Behavior: Indexes, `ON DELETE`, and `ON UPDATE`

When creating a **`Relation (FK)`** column in PadiBase, the system applies the following referential integrity and performance rules:

#### A. Is an Index Created Automatically?
Depends on the active database engine:
* **MySQL / MariaDB**: **Yes, automatically.** MySQL requires foreign key columns to be indexed, so when a `FOREIGN KEY` constraint is created, a B-Tree index on that column is automatically generated by the database engine.
* **SQLite (Default) & PostgreSQL**: **Not automatic.** SQLite and PostgreSQL do not automatically create indexes on child foreign key columns (unless **`Uniq`** is checked). For large tables frequently filtered or joined by foreign keys, adding a manual index is recommended for optimal query speed.

#### B. How `ON DELETE` Rules Are Selected
PadiBase determines `ON DELETE` behavior automatically from the **`Req` (Required)** checkbox in the schema editor:
* **If `Req` is checked (Required / NOT NULL)**:
  * Database Constraint: **`ON DELETE CASCADE`**
  * *Behavior:* When a parent row is deleted, all child rows referencing it are **automatically deleted**.
  * *Example:* `orders` $\rightarrow$ `order_items` or `posts` $\rightarrow$ `comments`.
* **If `Req` is NOT checked (Optional / Nullable)**:
  * Database Constraint: **`ON DELETE SET NULL`**
  * *Behavior:* When a parent row is deleted, the foreign key value in child rows is **automatically set to `NULL`**, keeping the child records intact.
  * *Example:* `tasks` $\rightarrow$ `assigned_to_user_id` or `documents` $\rightarrow$ `reviewer_id`.

#### C. `ON UPDATE` Rule
* Applied with the database default: **`RESTRICT` / `NO ACTION`**.
* Primary keys (`id`) in PadiBase are unique and immutable after record creation, making `RESTRICT` the safest industry standard for preserving referential integrity.

---

### Realtime SSE Stream
- `GET /api/realtime` : Server-Sent Events connection for live updates

```javascript
// Example using PadiBase SDK:
// 1. Subscribe to all events in a table:
const unsubAll = padi.table('posts').subscribe('*', (e) => console.log(e.action, e.record));

// 2. Subscribe to a specific record only (by Record ID):
const unsubSingle = padi.table('posts').subscribe('105', (e) => console.log('Single record:', e.record));

// 3. Unsubscribe:
unsubSingle();
```

### 📁 File Storage & Image Management (PocketBase / Supabase Style)

PadiBase provides high-performance file and media attachment handling with strict security protections and automatic cleanup (*zero orphaned files*):

#### 1. Storage & Database Structure
* **Physical Directory Structure**:
  Each file is stored in an isolated storage directory structured per collection and per unique record, with an 8-character random hash prefix to prevent filename collisions:
  ```text
  padi_data/storage/{collection_name}/{record_id}/{unique_prefix}_{original_filename}
  ```
* **Lean Database**: Columns of type `file` store only the filename string, not binary blobs, keeping the database compact and queries fast.

#### 2. Strict Security & Protection
* **Directory Traversal Protection**: Path segments (collection, record ID, filename) are validated with strict character rules (`is_safe_segment`) and canonical path resolution (`canonicalize()`), rejecting `..`, slashes, NUL bytes, or external absolute paths.
* **Sanitization & Unique Prefixes**: Filenames are sanitized and prefixed with a random UUID v4 segment so identical filenames from different users never collide.
* **Upload Size Limit (`MAX_UPLOAD_MB`)**: Capped at **50 MB** by default; configurable in `.env` (`MAX_UPLOAD_MB=100`).
* **Active Content / XSS Protection**: Browser-executable files (such as `.html`, `.svg`, `.xml`, `.js`) are forced to download (`Content-Disposition: attachment; filename="..."`) and served with strict isolation headers:
  - `Content-Security-Policy: default-src 'none'; sandbox`
  - `X-Content-Type-Options: nosniff`
* **Field Whitelist Verification**: Only schema columns registered as type `file` can accept file uploads, preventing tampering with sensitive columns (`role`, `status`, etc.).
* **Authentication & Authorization**: File access respects the collection's `view_rule` and supports passing the token via query parameter (`?token=...`) for easy integration with HTML `<img>` tags or direct download links.

#### 3. Automatic Cleanup & File Lifecycle (No Orphan Files)
* **Cleanup on File Override**: When updating a record with a new file (via `PATCH /records/:id` or `POST /files/...`), the previous file is **automatically deleted from disk**.
* **Full Cleanup on Record Deletion**: When a record is deleted (`DELETE /records/:id`), the record's storage directory and all physical files inside it are **automatically removed** (`remove_dir_all`).
* **Standalone File Delete Endpoint**:
  - `DELETE /api/files/:collection/:record_id/:filename`
  - Deletes the physical file from disk and sets the corresponding column value on the record to `NULL`.

#### 4. "Storage" Dashboard Menu (Supabase-Style Storage Explorer)
In the Admin Dashboard (`/dashboard/`), the **Storage** menu (`railStorageBtn`) provides an interface inspired by **Supabase Storage**:
* **Buckets / Collections Explorer**: Sub-sidebar listing all buckets/collections with file counts and total disk usage (`KB / MB / GB`).
* **Dual View Modes (Table vs Grid Cards)**: View file assets in a detailed table or a visual grid with live image thumbnails.
* **Quick Filter & Search**: Search by filename, collection name, or record ID, and filter instantly by file type (*All, Images, Documents/PDF, Video/Audio, Other*).
* **1-Click Actions**:
  - 👁️ **Preview**: Open images in a high-resolution Lightbox or a new tab.
  - 🔗 **Copy URL**: Copy the full file URL to your clipboard instantly.
  - ⬇️ **Download**: Download the original file directly.
  - 🗑️ **Delete**: Delete the file with a safe confirmation dialog.
* **Interactive Upload Modal**: Upload dialog with a drag-and-drop zone, target bucket selection, option to attach to an existing record or create a new one, and file column selector.

---

#### 🚀 Client File Upload & Access Guide

##### A. All-in-One Upload (Create / Update Record)
Send `multipart/form-data` directly to the record endpoint. PadiBase automatically saves the physical file and populates the corresponding database column (e.g., `avatar`):

* **Endpoints**:
  * Create Record + File: `POST /api/collections/:collection/records`
  * Update Record + Replace File: `PATCH /api/collections/:collection/records/:id`

* **JavaScript Example (Web / React / Vue)**:
  ```javascript
  const formData = new FormData();
  formData.append('name', 'Budi Santoso');
  formData.append('subject', 'Mathematics');
  formData.append('avatar', fileInput.files[0]); // File column

  const res = await fetch('http://127.0.0.1:8085/api/collections/teachers/records', {
    method: 'POST',
    headers: {
      'Authorization': 'Bearer ' + token // if collection requires login
    },
    body: formData
  });
  const data = await res.json();
  console.log('Record & File saved:', data);
  ```

##### B. Dedicated File Upload API (`/api/files/...`)
When a record already exists and you want to upload or replace a specific file:

* **Endpoint**: `POST /api/files/:collection/:record_id`
* **cURL Example**:
  ```bash
  curl -X POST "http://127.0.0.1:8085/api/files/teachers/rec_001" \
    -H "Authorization: Bearer YOUR_TOKEN" \
    -F "avatar=@/path/to/my_photo.png"
  ```
* **Response Output**:
  ```json
  {
    "message": "File(s) uploaded successfully.",
    "uploaded": [
      {
        "field": "avatar",
        "filename": "f1a2b3c4_my_photo.png",
        "original_name": "my_photo.png",
        "size": 182400,
        "mime": "image/png",
        "url": "/api/files/teachers/rec_001/f1a2b3c4_my_photo.png"
      }
    ],
    "record": {
      "id": "rec_001",
      "name": "Budi Santoso",
      "avatar": "f1a2b3c4_my_photo.png"
    }
  }
  ```

##### C. Displaying & Downloading Files on the Frontend:
Use the URL format:
```text
http://127.0.0.1:8085/api/files/{collection}/{record_id}/{filename}
```

1. **Display Images / Media (Inline):**
   ```html
   <!-- HTML / React / Vue -->
   <img src="http://127.0.0.1:8085/api/files/teachers/rec_001/f1a2b3c4_my_photo.png" alt="Avatar">
   ```
2. **Force Direct Download:**
   Append `?download=1` or `?download=true`:
   ```html
   <a href="http://127.0.0.1:8085/api/files/teachers/rec_001/f1a2b3c4_my_photo.png?download=1">
     Download File
   </a>
   ```
3. **Authenticate Protected Files via Query Token:**
   If the collection is protected by `view_rule`, include the JWT token:
   ```html
   <img src="http://127.0.0.1:8085/api/files/teachers/rec_001/photo.png?token=YOUR_JWT_TOKEN">
   ```

### System Backups
- `GET /api/backups` : List all database backup snapshots
- `POST /api/backups` : Create a new SQLite backup snapshot
- `GET /api/backups/:filename` : Download a `.db` backup file
- `POST /api/backups/:filename/restore` : Restore database from a backup
- `DELETE /api/backups/:filename` : Delete a backup file

---

## ⚡ Server-Side JS Functions & Route Overrides (`/api/fn/*`)

PadiBase uses **Server-Side JS Functions** (`./padi_functions/*.js`) as its custom API engine—**hot-reloading**, **AI-friendly**, and running near native Rust speed without recompiling the binary.

### Key JS Functions Features
- **File-Based & Hot-Reload**: Every `.js` file in `./padi_functions/` is automatically exposed at `/api/fn/<name>` with `mtime` caching and a pre-compiled worker pool (`rquickjs` / QuickJS-NG).
- **Route Overrides (`config.route` & `req.params`)**: Set `route: "/api/orders/:id"` or `route: "/api/collections/orders/records"` to handle custom paths or override built-in routes; path parameters are automatically available in `req.params`.
- **Active Record + Auto-Realtime SSE (`ctx.collection`)**: Supports `.list()`, `.getOne()`, `.first()`, `.create()`, `.update()`, `.save()`, `.delete()`, and **automatically emits Realtime SSE events** when `realtime` is enabled on the collection (or after `ctx.db.transaction` commits).
- **Paginated SQL (`ctx.db.paginate`)**: Executes `SELECT`/`WITH` queries with automatic `totalItems` & `totalPages` calculation (`{ page, perPage, totalItems, totalPages, items }`).
- **Atomic Transactions (`ctx.db.transaction`)**: Synchronous `BEGIN ... COMMIT` for `tx.collection()`, `tx.query()`, `tx.paginate()`, and `tx.execute()` with automatic rollback on `throw`.
- **External Integrations & Cron**: Provides `ctx.http`, `ctx.crypto` (`hmacSha256`, `sha256`, `uuid`), `ctx.env`, and can be scheduled directly as a **Cron Job (`Job Type: JS Function`)**.
- **AI-Ready (`padibase.d.ts` & `AGENTS.md`)**: Auto-generates TypeScript definitions for active tables + **Copy AI Prompt** button and 1-click **Create JS Function** conversion from the Visual SQL Query Builder.
