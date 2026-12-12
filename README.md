# 🌾 PadiBase (Backend-as-a-Service in Rust)

**PadiBase** adalah Backend-as-a-Service (BaaS) modern terinspirasi dari [PocketBase](https://pocketbase.io), dibangun dari nol menggunakan bahasa pemrograman **Rust**. PadiBase dirancang untuk performa tinggi, konkurensi masif, memori rendah, dan dikemas dalam **single executable binary** tanpa dependensi eksternal.

---

## ⚡ Fitur Utama

- **🚀 Multi-Database Engine (SQLite, MySQL, MariaDB, PostgreSQL)**:
  Mendukung embedded SQLite (WAL Mode) secara default tanpa setup, maupun koneksi langsung ke **MySQL**, **MariaDB**, dan **PostgreSQL** via `DATABASE_URL` / `.env` / CLI `--db-url` seperti pada `padi_rust_api_framework`.
- **🔐 Protected Admin Gateway**:
  Wajib autentikasi admin sebelum mengakses Settings maupun Collections. Terdapat wizard pembuatan Superuser pertama saat inisialisasi awal.
- **🛡️ Modern Security & Cryptography**:
  Menggunakan **Argon2id** (standar emas hashing password) dan **JWT (JSON Web Token)** untuk otentikasi stateless yang aman.
- **📦 Dynamic Schema & Collections**:
  Buat dan kelola koleksi (Base Collection & Auth Collection) secara runtime. Skema database SQLite otomatis tersinkronisasi (`CREATE TABLE` dan `ALTER TABLE`).
- **⚡ Real-time SSE (Server-Sent Events)**:
  Setiap operasi perubahan data (`create`, `update`, `delete`) langsung dipancarkan secara real-time ke semua klien via SSE `/api/realtime`.
- **💾 Full System Backup & Restore**:
  Snapshot database SQLite atomik secara online via WAL checkpoint & `VACUUM INTO`. Mendukung unduh backup, restore, dan hapus snapshot.
- **💻 Embedded Admin Dashboard**:
  Dashboard web yang modern dan responsif ter-embed langsung di dalam binary via `rust-embed` dan dapat diakses di `/_padibase/` (mendukung SPA routes seperti `/_padibase/tables` dan `/_padibase/monitor`).
- **📁 File Storage System & Supabase-Style Storage Explorer**:
  Manajemen penyimpanan media & attachments dengan proteksi directory traversal, pembersihan otomatis, serta menu dashboard **Storage** interaktif (Buckets, File Explorer, Upload Modal, Preview Lightbox, 1-Click Copy URL).
- **🛠️ Visual SQL Query Builder & Advanced Aggregation**:
  Perancang query SQL interaktif visual dengan live preview, live parameter binding, JOINs, atomic multi-table transactions, serta dukungan fungsi kalkulasi & agregasi lengkap (`COUNT`, `SUM`, `AVG`, `MIN`, `MAX`, `COALESCE`, `ROUND`, `GROUP_CONCAT`, `GROUP BY`, `HAVING`, `DISTINCT`).
- **🛡️ Granular API Access Rules & RBAC (Pemisahan 'list' vs 'all')**:
  Kontrol hak akses independen antara `list` (paginasi) dan `all` (unpaginated list gaya Padi Rust) yang terintegrasi di modal terpadu *API Endpoints & Rules*, dengan default role bersih (`admin` dan `user`).
- **💎 Custom Confirmation Modal & Ergonomic Table Experience**:
  Menggantikan dialog browser bawaan dengan modal konfirmasi interaktif bergaya modern (Danger, Warning, Info, Primary), dukungan keyboard shortcut (<kbd>Esc</kbd> / <kbd>Enter</kbd>), dan interaksi tabel aman (drawer edit hanya dipicu via tombol Edit).
- **📑 API Collection Exporter (Postman & REST Client)**:
  Ekspor seluruh koleksi atau per-koleksi ke format standar **Postman Collection v2.1.0** yang langsung dapat diimpor ke **Postman**, **Insomnia**, **Thunder Client**, **Bruno**, maupun **VS Code REST Client**, lengkap dengan environment variable (`base_url`, `auth_token`, id variable), dummy sample body otomatis, dan post-response test script.

---

## 🏗️ Struktur Proyek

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
│   ├── core/               # Engine BaaS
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
│   │   └── static/         # Quasar SPA build output (di-embed ke binary)
│   └── cli/                # Command Line Interface
│       └── commands.rs     # Clap commands (serve, admin create, version)
```

---

## 🚀 Cara Menjalankan

### 1. Menjalankan Server BaaS

```bash
# Default (Embedded SQLite di ./padi_data/data.db)
cargo run -- serve --http 127.0.0.1:8085 --dir ./padi_data

# Menggunakan MySQL / MariaDB
cargo run -- serve --db-url "mysql://root:password@127.0.0.1:3306/PadiBase"
cargo run -- serve --db-url "mariadb://root:password@127.0.0.1:3306/PadiBase"

# Menggunakan PostgreSQL
cargo run -- serve --db-url "postgres://postgres:password@127.0.0.1:5432/PadiBase"
```

Atau konfigurasi melalui file `.env` (kompatibel dengan **Padi Rust Api Framework**):
```env
DB_DRIVER=mysql        # sqlite | mysql | mariadb | pgsql | postgres
DB_HOST=127.0.0.1
DB_PORT=3306
DB_DATABASE=PadiBase
DB_USERNAME=root
DB_PASSWORD=secret
```
Akses di browser:
- **Admin Dashboard**: [http://127.0.0.1:8085/_padibase/](http://127.0.0.1:8085/_padibase/)
- **REST API**: [http://127.0.0.1:8085/api/](http://127.0.0.1:8085/api/)

### 2. Development Mode & Build Release

#### Mode Development (Backend + Frontend HMR)
```bash
# Terminal 1: Backend Rust
cargo run

# Terminal 2: Frontend Quasar (HMR / live-reload)
cd ui
npm install
npm run dev
```

#### Build Release Lokal (Single Executable Binary)
Karena `rust-embed` menyematkan asset dari `src/ui/static/` saat kompilasi Rust, build frontend terlebih dahulu sebelum `cargo build --release`:
```bash
cd ui
npm ci
npx quasar build
cd ..
cargo build --release
```
Hasil binary tersedia di `target/release/padiBase` (atau `target/release/padiBase.exe` di Windows).

#### Release Multi-OS Otomatis (Windows, Linux, macOS)
Workflow [`.github/workflows/release.yml`](.github/workflows/release.yml) otomatis mem-build frontend dan binary Rust untuk:
- **Windows** (`x86_64-pc-windows-msvc`) — `.zip`
- **Linux** (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`) — `.tar.gz`
- **macOS** (`x86_64-apple-darwin`, `aarch64-apple-darwin`) — `.tar.gz`

Cukup push tag versi (contoh `v0.1.0`) untuk menerbitkan GitHub Release beserta `SHA256SUMS.txt`:
```bash
git tag v0.1.0
git push origin v0.1.0
```

### 3. Membuat Akun Admin via CLI

```bash
cargo run -- admin create admin@example.com "password_rahasia_123"
```

### 4. Ekspor API Collection untuk REST Client (Padi Rust Style)

Sama seperti di **Padi Rust**, Anda dapat mengekspor spesifikasi API Collection dalam format **Postman Collection v2.1.0** yang langsung dapat diimpor ke **Postman**, **Insomnia**, **Thunder Client**, **Bruno**, maupun **VS Code REST Client**:

```bash
# Ekspor semua koleksi & full system API collection ke folder ./api_collection
cargo run -- api-collection --force

# Ekspor koleksi tertentu saja (contoh: users)
cargo run -- api-collection --collection users --force

# Kustomisasi output direktori & base URL
cargo run -- api-collection --output ./my_collections --base-url "http://127.0.0.1:8085"
```

File yang dihasilkan di folder `./api_collection/`:
- `padi_base_api_collection.json` : Master koleksi lengkap mencakup seluruh endpoint sistem, admin gateway, schema management, backups, serta semua folder per-koleksi.
- `<collection>_collection.json` : Koleksi modular untuk masing-masing tabel (CRUD lengkap, endpoints gaya Padi Rust `/:collection/all`, realtime SSE, export, import, serta auto-save token/id via test scripts).

---

## 🔐 Alur Proteksi Admin Dashboard

1. Saat pertama kali dibuka di browser (`/dashboard/`):
   - Sistem memeriksa ketersediaan admin di backend (`/api/admins/has-admins`).
   - Jika belum ada admin, muncul layar **"Create First Superuser"**.
   - Jika sudah ada admin, muncul layar **"Admin Authentication"**.
2. Halaman **Collections Data**, **Records**, dan **Settings** terproteksi penuh dan baru bisa diakses setelah login berhasil.
3. Token tersimpan aman di sesi browser dan dapat di-logout kapan saja.

---

## 📡 Dokumentasi REST API

### Health Check
- `GET /api/health`

### 📑 REST Client API Collection Export
- `GET /api/api-collection` (atau `?download=true`) : Ekspor master Postman Collection v2.1.0 lengkap untuk seluruh endpoint sistem & semua koleksi.
- `GET /api/collections/:collection/api-collection` (atau `?download=true`) : Ekspor Postman Collection v2.1.0 khusus untuk satu koleksi.
- Tersedia juga tombol unduh langsung di **Admin Dashboard UI** (`/dashboard/`) pada menu dropdown JSON dan di dalam modal **API Explorer** (`Endpoints`).

### Admin Endpoints
- `GET /api/admins/has-admins` : Cek ketersediaan superuser
- `POST /api/admins` : Buat akun admin baru
- `POST /api/admins/auth-with-password` : Login admin (`identity`, `password`)

### Collections Management
- `GET /api/collections` : Daftar semua koleksi
- `POST /api/collections` : Buat koleksi baru (otomatis membuat tabel SQLite)
- `GET /api/collections/:name_or_id` : Dapatkan detail skema koleksi
- `PATCH /api/collections/:name_or_id` : Update skema koleksi
- `DELETE /api/collections/:name_or_id` : Hapus koleksi & drop tabel

### Dynamic Records CRUD & All Records (Padi Rust)
- `GET /api/collections/:collection/records?page=1&perPage=30&sort=-created` : List records terpaginasi (atau `?all=true` / `?perPage=-1` untuk semua data)
- `GET /api/collections/:collection/records/all` : Ambil **semua data** (List All) tanpa paginasi sama seperti di Padi Rust
- `GET /api/collections/:collection/all` : Shortcut endpoint List All
- `GET /api/:collection/all` (atau `/:collection/all`) : Route gaya Padi Rust untuk mendapatkan semua data (`?sort_by=id&order=desc&search=...`)
- `POST /api/collections/:collection/records` : Insert record baru (memerlukan user login secara default)
- `GET /api/collections/:collection/records/:id` : Ambil satu record
- `PATCH /api/collections/:collection/records/:id` : Update record (memerlukan user login secara default)
- `DELETE /api/collections/:collection/records/:id` : Hapus record (memerlukan user login secara default)

### 🔐 Auth Endpoints (Login, Register, Forgot & Reset Password, Profile)
- `POST /api/auth/register` (atau `POST /api/collections/:collection/register`) : Registrasi user baru dan langsung mengembalikan JWT `token` beserta `record` user.
- `POST /api/auth/login` (atau `POST /api/collections/:collection/auth-with-password`) : Login menggunakan `identity` / `email` / `username` dan `password`.
- `POST /api/auth/forgot-password` (atau `POST /api/collections/:collection/forgot-password`) : Buat token reset password (`reset_token`) berdasarkan email/username.
- `POST /api/auth/reset-password` (atau `POST /api/collections/:collection/reset-password`) : Reset password menggunakan `token` sekali pakai dan `password` baru.
- `POST /api/auth/change-password` (atau `POST /api/collections/:collection/change-password`) : Ganti password untuk user yang sedang login (`oldPassword`, `newPassword`).
- `GET /api/auth/me` & `POST /api/auth/refresh` (atau `GET /api/collections/:collection/me`) : Ambil profil user yang sedang login sekaligus perbarui JWT token.

### 🔄 Atomic Database Transactions, Batch & Custom SQL
- `POST /api/transactions` (atau `POST /api/batch`) : Jalankan banyak operasi (`create`, `update`, `delete`, atau `sql`) dalam **satu transaksi database atomik (`BEGIN` ... `COMMIT` / `ROLLBACK`)**. Jika ada satu langkah gagal, seluruh operasi sebelumnya otomatis di-*rollback*.
- `POST /api/sql` (atau `POST /api/sql/query`) : Eksekusi query SQL kustom berparameter (`SELECT ... JOIN ... GROUP BY`, dll.) khusus untuk Superadmin/Admin.
- `ANY /api/fn/*` (serta `config.route` override) : Eksekusi **Server-Side JS Functions** dari `./padi_functions/*.js` dengan dukungan Active Record (`ctx.collection()`), auto-realtime SSE, `ctx.db.paginate()`, dan transaksi atomik `ctx.db.transaction()`.

---

## 🔒 Security & API Access Rules (Default Logged-in Requirement)

Secara default, **PadiBase menerapkan proteksi keamanan berbasis autentikasi dan RBAC**:
1. **Default Create, Update, dan Delete**:
   - Operasi `create`, `update`, dan `delete` **secara default wajib dilakukan oleh user yang telah login** (`@request.auth.id != ""`, baik sebagai admin token maupun user token dari auth collection).
   - Request dari user anonymous / publik tanpa header `Authorization: Bearer <token>` akan ditolak dengan response **`401 Unauthorized`**.
2. **Pemisahan Akses Mandiri untuk `list` vs `all`**:
   - **`list_rule`**: Mengatur izin untuk pembacaan data terpaginasi (`GET /api/:collection?page=1&perPage=30`).
   - **`all_rule`**: Mengatur izin khusus untuk penarikan **seluruh data tanpa paginasi** (`GET /api/:collection/all` dan ekspor data). Hal ini memberi fleksibilitas jika Anda ingin paginasi terbuka untuk publik (`public`), namun penarikan seluruh data massal (`all`) dibatasi khusus pengguna terotentikasi atau `admin`.
3. **Otorisasi Berbasis Role (`users.role` / RBAC)**:
   - Mendukung pembatasan aksi spesifik berdasarkan role pengguna yang login (default ringkas: `admin` dan `user`, serta role tambahan yang dapat dibuat di Settings).
   - Role dibaca otomatis dari kolom `role` di tabel `users` saat user login dan disematkan ke dalam JWT Claims.
   - Format ekspresi rule yang didukung:
     - `@request.auth.role = 'admin'` atau `@request.auth.role = 'user'`
     - `@request.auth.role in ['admin', 'manager']`
     - `admin, user` (format shortcut fleksibel)
     - `role: admin, user`
   - Superadmin / Admin selalu memiliki hak akses penuh (*bypass*).
4. **Terintegrasi Penuh pada Modal "API Endpoints & Rules"**:
   - Konfigurasi Access Rules kini disatukan langsung di dalam modal **API Endpoints & Rules** (sebelumnya terpisah di Structure Drawer), sehingga developer dapat melihat spesifikasi REST endpoint dan mengatur aturan keamanannya secara berdampingan.
   - Tersedia tombol preset cepat:
     - `Auth (Default)`: Wajib login (`@request.auth.id != ""`).
     - `Public`: Terbuka untuk umum / siapapun (`public`).
     - `Owner`: Hanya pemilik record yang bersangkutan (`id = @request.auth.id` atau `user_id = @request.auth.id`).
     - `Admin`: Khusus administrator (`@request.auth.role = 'admin'`).

5. **API Resource & Field Projections (Resource Transformer ala Padi/Laravel)**:
   - Terintegrasi langsung di dalam modal **API Endpoints & Rules**. Developer dapat memilih kolom mana saja yang diekspos ke klien untuk tiap endpoint read:
     - `GET /api/:collection` (Daftar terpaginasi)
     - `GET /api/:collection/all` (Seluruh data unpaginated)
     - `GET /api/:collection/:id` (Detail single record)
   - **Proteksi Server-Side**: Kolom yang tidak dipilih oleh admin tidak akan pernah dikirimkan ke klien, meskipun klien mencoba memintanya via `?fields=...`. Klien hanya dapat mempersempit kolom di dalam batas proyeksi yang diizinkan admin.

6. **Sistem Relasi 2 Tingkat (2-Level Relations System)**:
   - **Tingkat 1 (Default Master Switch di Table Options)**: `auto_load_relations` (ON/OFF) menentukan perilaku default eager-loading relasi tabel.
   - **Tingkat 2 (Resource Endpoint Level)**: Setiap endpoint dapat memilih apakah mengikuti default tabel (`Inherit Table Default`) atau menentukan relasi kustom spesifik (misalnya hanya memuat relasi `user` dan `chapter`, atau mematikan relasi sepenuhnya untuk performa maksimal pada `list`).
   - **Client Query Precedence**: Permintaan dinamis dari klien via `?with=user,chapter` atau `?expand=...` memiliki prioritas tertinggi.

7. **Modern Modal Dialogs (Tanpa Browser Native `prompt`)**:
   - Mengganti seluruh dialog browser native bawaan (`window.prompt`) dengan modal Tailwind modern yang responsif.
   - Dilengkapi validasi nama tabel real-time (mencegah karakter ilegal, nama kosong, atau bentrok dengan tabel sistem), auto-focus, dan dukungan keyboard (`Enter` untuk simpan, `Esc` untuk batal).

---

## 🛠️ Visual SQL Builder & Advanced Aggregate Engine

PadiBase dilengkapi dengan **Visual SQL Builder** terintegrasi di `/dashboard/` untuk mendesain query database yang kompleks secara visual dengan sinkronisasi parameter dinamis dan eksekusi live test:

### 1. Fitur Perancangan Visual:
- **Operasi SQL Utama**: Mendukung `SELECT`, `INSERT`, `UPDATE`, `DELETE`, dan `COUNT`.
- **Dukungan `SELECT DISTINCT`**: Checkbox satu-klik untuk memfilter duplikasi baris.
- **Table JOINs Interaktif**: Hubungkan tabel relasi dengan mudah menggunakan `LEFT JOIN`, `INNER JOIN`, atau `RIGHT JOIN`.
- **Multi-Table Atomic Transactions**: Tambahkan beberapa mutasi tabel dalam satu transaksi atomik (`BEGIN ... COMMIT`) dengan referensi otomatis ID yang baru dibuat via `:last_insert_id`.
- **WHERE Clause Builder**: Buat filter dinamis berbasis parameter (`:param`) maupun token autentikasi (`@request.auth.id`), lengkap dengan preset tombol *"👤 Own Create Only"*.

### 2. Fungsi Kalkulasi & Agregasi Lengkap (*Aggregate Functions*):
Anda dapat menambahkan multi-kalkulasi langsung ke dalam query dengan alias kustom:
- **`COUNT(*)`**: Total seluruh baris data.
- **`COUNT(col)`**: Menghitung baris kolom yang tidak bernilai NULL.
- **`COUNT(DISTINCT col)`**: Menghitung nilai unik (*unique count*).
- **`SUM(col)`**: Menjumlahkan total nilai kolom numerik.
- **`COALESCE(SUM(col), 0)`**: Penjumlahan aman (*safe sum*) untuk menghindari nilai NULL saat data kosong.
- **`AVG(col)`**: Menghitung nilai rata-rata.
- **`ROUND(AVG(col), 2)`**: Nilai rata-rata yang dibulatkan hingga 2 desimal.
- **`MIN(col)`**: Mengambil nilai terkecil / tanggal terawal.
- **`MAX(col)`**: Mengambil nilai terbesar / tanggal terakhir.
- **`GROUP_CONCAT(col)`**: Menggabungkan teks baris menjadi string berkoma.

### 3. Pengelompokan & Filter Agregat (`GROUP BY` & `HAVING`):
- **Group By Chips**: Cukup klik nama kolom (misal `is_active`, `category`, `status`), query akan otomatis menambahkan klausa `GROUP BY`.
- **HAVING Clause**: Tuliskan kondisi filter untuk kelompok agregat (misal `count > 1` atau `SUM(id) >= 100`).
- **Dynamic Sorting (`ORDER BY`)**: Dropdown pengurutan otomatis mendeteksi nama alias agregasi yang Anda buat (misal: Anda dapat langsung mengurutkan `ORDER BY count DESC` atau `ORDER BY total_value DESC`).

### 4. Eksekusi Komentar SQL (`--` & `/* */`) yang Bersih:
- Engine backend PadiBase secara otomatis mengabaikan header komentar SQL (`-- ...` dan `/* ... */`) saat mendeteksi tipe statement, memastikan query `SELECT` yang memiliki header catatan/komentar tetap mengeksekusi pengambilan data baris secara utuh.
- Logger profiler debug pada response JSON (`debug.queries`) otomatis dibersihkan dari baris komentar banner agar tampilan log query tetap ringkas dan fokus pada SQL murninya.

### 5. Relasi Objek JSON Bertingkat (*Nested JSON Object Relations*):
- **⚡ Tombol Auto-Detect Relations**:
  Cukup satu klik tombol *⚡ Auto-Detect Relations* di card Table JOINs, builder akan memindai kolom foreign key (`user_id`, `chapter_id`, dll.) pada tabel yang dipilih, mencocokkan tabel relasinya, dan menyusun JOIN nested object secara otomatis.
- **Toggle Output: Nested Object vs Flat Columns**:
  Tiap baris JOIN menyediakan opsi format:
  - **📦 Nested Object**: Menghasilkan objek bersarang seperti `"user": { "id": 4, "username": "alina" }` dan `"chapter": { "id": 486, "title": "Bab 1: 18:47" }`.
  - **📄 Flat Columns**: Menghasilkan kolom biasa ber-alias seperti `users_username`.
- **Kunci Objek & Field Selector Dinamis**:
  Dapat menentukan key nama relasi (misalnya `user`, `chapter`) dan memilih field spesifik mana saja yang ingin disematkan ke dalam objek.
- **Sintaks SQL Native `JSON_OBJECT(...)`**:
  Builder menyusun query menggunakan fungsi native `JSON_OBJECT('id', u.id, 'username', u.username) AS user` yang kompatibel dengan SQLite, MySQL, dan PostgreSQL.
- **Auto-Parsing JSON Response di Backend**:
  Serializer response PadiBase otomatis mengenali string JSON hasil `JSON_OBJECT` dan mem-parsingnya menjadi objek JSON asli (*native JSON object/array*), tanpa karakter escape (`\"`).

---

## 💎 Pengalaman UI & Sistem Konfirmasi Modern

1. **Global Custom Confirmation Modal (`#padiConfirmModal`)**:
   - Seluruh pop-up `confirm(...)` bawaan browser telah digantikan oleh modal kustom modern dengan efek `backdrop-blur-xs`, animasi kartu halus, serta ikon badge kontekstual:
     - **Danger (Rose)**: Hapus record, hapus file storage, drop tabel, hapus endpoint/role/admin.
     - **Warning (Amber)**: Restore backup database snapshot.
     - **Info (Teal)**: Kirim email link verifikasi user, toggle verifikasi akun.
   - **Keyboard Navigation**: Mendukung tombol <kbd>Esc</kbd> untuk membatalkan dialog dan tombol <kbd>Enter</kbd> untuk langsung mengonfirmasi aksi.
2. **Global Custom Prompt & Rename Modal (`#padiPromptModal`)**:
   - Menggantikan dialog native `prompt(...)` browser (yang sebelumnya muncul saat rename nama tabel/koleksi) dengan modal dialog interaktif modern berdesain senada:
     - Dilengkapi badge ikon, label input dengan icon prefix `<i class="fa-solid fa-table-columns"></i>`, serta teks bantuan (*hint*).
     - **Validasi Input Real-Time**: Otomatis mengecek jika nama kosong, mengandung karakter ilegal (spasi/simbol selain underscore), atau nama tabel yang bentrok/sudah ada sebelum request dikirim ke backend.
     - **Keyboard Shortcuts**: Input langsung terfokus dan terseleksi otomatis saat modal terbuka; tekan <kbd>Enter</kbd> untuk menyimpan perubahan nama dan <kbd>Esc</kbd> untuk membatalkan.
3. **Interaksi Tabel Data yang Aman**:
   - Baris data tabel (`<tr>`) tidak lagi memicu drawer edit record saat diklik secara tidak sengaja.
   - Form editor record kini hanya muncul jika pengguna menekan tombol **Edit** kuning di kolom aksi secara eksplisit.
3. **Ergonomi Navigasi**:
   - Menu **Settings & System** diposisikan rapi di bagian paling bawah left rail navigasi (di bawah Visual SQL Builder).

---

## 🔗 Relasi Tabel & Eager Loading (Relations & Eager Loading)

PadiBase mendukung deteksi relasi antar-tabel secara otomatis tanpa perlu konfigurasi rumit, menggunakan mekanisme introspeksi database cerdas dan konvensi penamaan standar (kompatibel dengan gaya **Padi Rust**).

### 1. Cara Menentukan & Mendeteksi Relasi Antar-Tabel

PadiBase menentukan tabel relasi melalui 2 cara utama:

#### A. Konvensi Penamaan Kolom (*Naming Convention Fallback*)
Jika sebuah kolom berakhiran `_id` atau `Id` (misalnya `user_id`, `creator_id`, `kategori_id`, `author_id`):
1. **Pemotongan Kata Dasar**: PadiBase memotong akhiran `_id` atau `Id` untuk mendapatkan nama entitas dasarnya.
   - `user_id` $\rightarrow$ `user`
   - `author_id` $\rightarrow$ `author`
   - `category_id` $\rightarrow$ `category`
2. **Pencocokan Nama Tabel Otomatis**: PadiBase kemudian mencocokkan kata dasar tersebut dengan tabel-tabel yang tersedia di database:
   - Bentuk tunggal (*singular*): `user`, `author`, `category`
   - Bentuk jamak (*plural* `+s`): `users`, `authors`
   - Bentuk jamak (*plural* `+es`): `categories`, `classes`
3. Jika ditemukan tabel yang cocok, kolom tersebut **otomatis ditetapkan berelasi ke tabel target tersebut** dengan primary key `id`.

> [!TIP]
> **Relasi Profesional di Admin Dashboard (`/dashboard/`)**:
> Ketika Anda memilih tipe **`relation`** (atau mengklik tombol **`Relation ID`**):
> 1. Dashboard menampilkan dropdown **`References: [Target Table] . [Target Field]`** secara interaktif.
> 2. PadiBase otomatis mengintrospeksi tabel target dan **menyamakan tipe data fisik kolom** (misal jika `teachers.id` bertipe `INT` / `BIGINT`, kolom relasi otomatis dibuat `INT` / `BIGINT`, bukan teks acak).
> 3. PadiBase otomatis membuat constraint fisik **`FOREIGN KEY (...) REFERENCES ...`** di database SQL (SQLite, MySQL, PostgreSQL) saat tabel dibuat atau diperbarui!

#### B. Foreign Key Fisik Database (*Physical Foreign Key Constraint*)
Jika tabel Anda di SQLite, MySQL/MariaDB, atau PostgreSQL sudah memiliki constraint `FOREIGN KEY` formal:
```sql
CONSTRAINT fk_user FOREIGN KEY (user_id) REFERENCES users(id)
```
PadiBase langsung mendeteksinya secara native:
- **SQLite**: Menjalankan introspeksi `PRAGMA foreign_key_list('table_name')`.
- **MySQL / MariaDB**: Membaca metadata `INFORMATION_SCHEMA.KEY_COLUMN_USAGE`.
- **PostgreSQL**: Membaca `information_schema.table_constraints` & `constraint_column_usage`.

Tabel referensi target (`target_table`) dan target primary key (`target_pk`) langsung dihubungkan secara akurat sesuai skema database fisik Anda.

---

### 2. Auto Load Relations & Eager Loading (No N+1 Problem)

- **Bebas Masalah N+1 & Hemat Memori**: Eager loading menggunakan **1 batch query** (`WHERE id IN (...)`) per relasi, bukan query per-baris, sehingga sangat cepat dan hemat koneksi database.
- **Resolusi Kolom Display Heuristik**: PadiBase secara cerdas memilih kolom representatif untuk ditampilkan (seperti `name`, `username`, `title`, `nama`, `label`) di samping primary key target:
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

### 3. Konfigurasi & Penggunaan di API

- **Pengaturan Global di `.env`**:
  ```env
  AUTO_LOAD_RELATIONS=false   # true: Eager load relasi untuk SEMUA tabel secara default
                              # false: Ikuti pengaturan per-tabel di Dashboard
  ```
- **Pengaturan Per-Tabel di Admin Dashboard (`/dashboard/`)**:
  - Buka tabel yang diinginkan di Dashboard &rarr; pilih tab/bagian **Table Settings**.
  - Aktifkan toggle **"Auto Load Relations (Eager Loading)"** (`ON` / `OFF`).
  - Ketika aktif, setiap query record tabel ini akan otomatis menyertakan data relasinya.
- **Query Parameter Eksplisit di API**:
  - `?with=user,category` : Muat relasi tertentu secara spesifik.
  - `?with=*` atau `?auto_load=true` : Muat seluruh relasi yang terdeteksi untuk request ini.
  - `?with=none` atau `?auto_load=false` : Matikan loading relasi untuk performa maksimal dan payload minimal.

---

### 4. Perilaku Otomatisasi Relasi: Index, `ON DELETE`, dan `ON UPDATE`

Saat membuat kolom bertipe **`Relation (FK)`** di PadiBase, sistem menerapkan aturan integritas referensial dan optimasi performa berikut:

#### A. Apakah Otomatis Dibuatkan Index?
Tergantung pada database engine yang aktif:
* **MySQL / MariaDB**: **Ya, otomatis.** MySQL mewajibkan kolom foreign key memiliki index, sehingga saat constraint `FOREIGN KEY` dibuat, B-Tree index pada kolom tersebut langsung digenerate secara otomatis oleh database engine.
* **SQLite (Default) & PostgreSQL**: **Tidak otomatis.** Engine database SQLite dan PostgreSQL tidak membuat index otomatis pada kolom foreign key anak (kecuali kolom diberi centang **`Uniq`**). Untuk tabel berukuran besar yang sering di-filter atau di-JOIN berdasarkan foreign key, pembuatan index manual disarankan untuk kecepatan query maksimal.

#### B. Cara Kerja & Pemilihan Aturan `ON DELETE`
PadiBase menentukan perilaku `ON DELETE` secara cerdas dan otomatis melalui checkbox **`Req` (Required)** di editor skema:
* **Jika dicentang `Req` (Required / NOT NULL)**:
  * Database Constraint: **`ON DELETE CASCADE`**
  * *Perilaku:* Ketika baris pada tabel induk dihapus, seluruh baris data di tabel anak yang merujuknya akan **otomatis ikut terhapus**.
  * *Contoh:* Relasi `orders` $\rightarrow$ `order_items` atau `posts` $\rightarrow$ `comments`.
* **Jika TIDAK dicentang `Req` (Opsional / Nullable)**:
  * Database Constraint: **`ON DELETE SET NULL`**
  * *Perilaku:* Ketika baris pada tabel induk dihapus, nilai foreign key di tabel anak akan **otomatis dikosongkan (`NULL`)**, sehingga data anak tetap tersimpan dengan aman tanpa terhapus.
  * *Contoh:* Relasi `tasks` $\rightarrow$ `assigned_to_user_id` atau `documents` $\rightarrow$ `reviewer_id`.

#### C. Aturan `ON UPDATE`
* Diterapkan dengan aturan default database: **`RESTRICT` / `NO ACTION`**.
* Seluruh primary key (`id`) di PadiBase bersifat unik dan permanen (*immutable*) sehingga nilainya tidak pernah diubah setelah record dibuat. Aturan `RESTRICT` adalah standar industri paling aman untuk menjaga integritas relasi antar-tabel.

---

### Realtime SSE Stream
- `GET /api/realtime` : Koneksi Server-Sent Events untuk live updates

```javascript
// Contoh Menggunakan PadiBase SDK:
// 1. Subscribe semua data di tabel:
const unsubAll = padi.table('posts').subscribe('*', (e) => console.log(e.action, e.record));

// 2. Subscribe ke record tertentu saja (berdasarkan Record ID):
const unsubSingle = padi.table('posts').subscribe('105', (e) => console.log('Single record:', e.record));

// 3. Unsubscribe:
unsubSingle();
```

### 📁 File Storage & Image Management (PocketBase / Supabase Style)

PadiBase menyediakan penanganan file dan lampiran media (*file storage system*) berperforma tinggi dengan proteksi ketat dan pembersihan otomatis tanpa meninggalkan file sampah (*zero orphaned files*):

#### 1. Struktur Storage & Database
* **Struktur Direktori Fisik**:
  Setiap file disimpan di direktori storage terisolasi dengan struktur rapi per-koleksi dan per-record unik, dilengkapi prefix hash acak 8-karakter untuk mencegah penimpaan nama file:
  ```text
  padi_data/storage/{collection_name}/{record_id}/{unique_prefix}_{original_filename}
  ```
* **Database Ramping**: Kolom tabel bertipe `file` hanya menyimpan nama filenya saja (string), bukan binary file, sehingga ukuran database tetap optimal dan pencarian data tetap cepat.

#### 2. Keamanan & Proteksi Ketat
* **Proteksi Directory Traversal**: Segmen path (koleksi, ID record, nama file) divalidasi dengan aturan karakter ketat (`is_safe_segment`) dan resolusi path kanonik (`canonicalize()`), menolak trik `..`, slash, karakter NUL, atau path absolut luar.
* **Sanitisasi & Prefix Unik**: Nama file dibersihkan dari karakter ilegal dan diberi prefix acak UUID v4 sehingga file dengan nama sama dari user berbeda tidak akan pernah bertabrakan.
* **Batas Ukuran Upload (`MAX_UPLOAD_MB`)**: Dibatasi maksimal **50 MB** secara default, dapat diubah sesuai kebutuhan di file `.env` (`MAX_UPLOAD_MB=100`).
* **Proteksi Active Content / XSS**: File berbahaya yang dapat dieksekusi browser (seperti `.html`, `.svg`, `.xml`, `.js`) otomatis dipaksa download (`Content-Disposition: attachment; filename="..."`) dan dilindungi header isolasi ketat:
  - `Content-Security-Policy: default-src 'none'; sandbox`
  - `X-Content-Type-Options: nosniff`
* **Whitelist Field Verifikasi**: Hanya kolom yang terdaftar bertipe `file` di skema yang dapat menerima file, mencegah serangan pengubahan kolom sensitif (`role`, `status`, dsb).
* **Autentikasi & Otorisasi**: Akses file menghormati `view_rule` koleksi, serta mendukung pengiriman token via query parameter (`?token=...`) untuk integrasi mudah pada elemen HTML `<img>` atau link unduh langsung.

#### 3. Pembersihan Otomatis & Siklus Hidup File (No Orphan Files)
* **Pembersihan saat File Diganti (*File Override*)**: Saat memperbarui record dengan file baru (lewat `PATCH /records/:id` maupun `POST /files/...`), file lama yang tersimpan sebelumnya **otomatis dihapus fisik dari disk**.
* **Pembersihan Total saat Record Dihapus**: Jika record dihapus (`DELETE /records/:id`), folder storage record beserta seluruh file fisik di dalamnya **otomatis dibersihkan secara total** (`remove_dir_all`).
* **Endpoint Hapus File Mandiri**:
  - `DELETE /api/files/:collection/:record_id/:filename`
  - Menghapus file fisik dari disk sekaligus mengosongkan nilai kolom terkait di record menjadi `NULL`.

#### 4. Menu Dashboard "Storage" (Supabase-Style Storage Explorer)
Di Admin Dashboard (`/dashboard/`), kini tersedia menu utama **Storage** (`railStorageBtn`) yang terinspirasi langsung dari antarmuka **Supabase Storage**:
* **Buckets / Collections Explorer**: Sub-sidebar navigasi yang menampilkan daftar semua bucket/koleksi beserta counter jumlah file dan total ukuran penggunaan ruang disk (`KB / MB / GB`).
* **Dual View Modes (Table vs Grid Cards)**: Menampilkan aset file dalam format tabel detail atau kartu visual grid dengan live thumbnail gambar.
* **Filter & Pencarian Cepat**: Cari file berdasarkan nama file, nama koleksi, atau ID record, serta filter instan berdasarkan tipe file (*All, Images, Documents/PDF, Video/Audio, Other*).
* **Aksi 1-Klik Tanpa Ribet**:
  - 👁️ **Preview**: Buka file gambar di Lightbox resolusi tinggi atau tab baru.
  - 🔗 **Copy URL**: Salin link URL lengkap file ke clipboard secara instan.
  - ⬇️ **Download**: Mengunduh file asli langsung ke perangkat.
  - 🗑️ **Delete**: Hapus file dengan dialog konfirmasi aman.
* **Upload Modal Interaktif**: Dialog upload lengkap dengan drag-and-drop zone, pemilihan bucket target, opsi lampirkan ke record yang ada atau buat record baru, serta seleksi kolom file.

---

#### 🚀 Panduan Cara Upload & Akses File dari Client

##### A. Cara Sekaligus (All-in-One: Create / Update Record)
Kirim `multipart/form-data` langsung ke endpoint record. PadiBase akan otomatis menyimpan file fisik dan mengisi kolom database terkait (misal `avatar`):

* **Endpoint**:
  * Buat Record Baru + File: `POST /api/collections/:collection/records`
  * Update Record + Ganti File: `PATCH /api/collections/:collection/records/:id`

* **Contoh JavaScript (Web / React / Vue)**:
  ```javascript
  const formData = new FormData();
  formData.append('name', 'Budi Santoso');
  formData.append('subject', 'Matematika');
  formData.append('avatar', fileInput.files[0]); // Kolom file

  const res = await fetch('http://127.0.0.1:8085/api/collections/teachers/records', {
    method: 'POST',
    headers: {
      'Authorization': 'Bearer ' + token // jika tabel wajib login
    },
    body: formData
  });
  const data = await res.json();
  console.log('Record & File tersimpan:', data);
  ```

##### B. Cara API Khusus Upload File (`/api/files/...`)
Jika record sudah ada dan ingin mengunggah atau mengganti file secara spesifik:

* **Endpoint**: `POST /api/files/:collection/:record_id`
* **Contoh cURL**:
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

##### C. Cara Menampilkan & Mengunduh File di Frontend:
Gunakan format URL:
```text
http://127.0.0.1:8085/api/files/{collection}/{record_id}/{filename}
```

1. **Menampilkan Gambar / Media (Inline):**
   ```html
   <!-- HTML / React / Vue -->
   <img src="http://127.0.0.1:8085/api/files/teachers/rec_001/f1a2b3c4_my_photo.png" alt="Avatar">
   ```
2. **Memaksa Unduh Langsung (*Force Download*):**
   Tambahkan parameter `?download=1` atau `?download=true`:
   ```html
   <a href="http://127.0.0.1:8085/api/files/teachers/rec_001/f1a2b3c4_my_photo.png?download=1">
     Unduh File
   </a>
   ```
3. **Autentikasi File Terproteksi via Query Token:**
   Jika tabel diproteksi aturan `view_rule`, sertakan token JWT:
   ```html
   <img src="http://127.0.0.1:8085/api/files/teachers/rec_001/foto.png?token=JWT_TOKEN_ANDA">
   ```

### System Backups
- `GET /api/backups` : Daftar semua snapshot backup database
- `POST /api/backups` : Buat snapshot backup SQLite baru
- `GET /api/backups/:filename` : Download file backup `.db`
- `POST /api/backups/:filename/restore` : Restore database dari backup
- `DELETE /api/backups/:filename` : Hapus file backup

---

## ⚡ Server-Side JS Functions & Route Overrides (`/api/fn/*`)

PadiBase menggunakan **Server-Side JS Functions** (`./padi_functions/*.js`) sebagai satu-satunya mesin custom API yang **hot-reload**, **AI-friendly**, dan mendekati kecepatan native Rust tanpa perlu kompilasi ulang binary.

### Fitur Utama JS Functions
- **File-Based & Hot-Reload**: Setiap file `.js` di `./padi_functions/` otomatis diekspos di `/api/fn/<nama>` dengan `mtime` cache & pre-compiled worker pool (`rquickjs` / QuickJS-NG).
- **Route Overrides (`config.route` & `req.params`)**: Tetapkan `route: "/api/orders/:id"` atau `route: "/api/collections/orders/records"` untuk menangani path kustom atau meng-override route bawaan; parameter path otomatis tersedia di `req.params`.
- **Active Record + Auto-Realtime SSE (`ctx.collection`)**: Mendukung `.list()`, `.getOne()`, `.first()`, `.create()`, `.update()`, `.save()`, `.delete()`, serta **otomatis memancarkan event Realtime SSE** saat `realtime` aktif di collection (atau setelah `ctx.db.transaction` commit).
- **Paginated SQL (`ctx.db.paginate`)**: Menjalankan query `SELECT`/`WITH` dengan hitung otomatis `totalItems` & `totalPages` (`{ page, perPage, totalItems, totalPages, items }`).
- **Transaksi Atomik (`ctx.db.transaction`)**: `BEGIN ... COMMIT` sinkron untuk `tx.collection()`, `tx.query()`, `tx.paginate()`, dan `tx.execute()` dengan auto-rollback jika terjadi `throw`.
- **Integrasi Eksternal & Cron**: Tersedia `ctx.http`, `ctx.crypto` (`hmacSha256`, `sha256`, `uuid`), `ctx.env`, serta dapat dijadwalkan langsung sebagai **Cron Job (`Job Type: JS Function`)**.
- **AI-Ready (`padibase.d.ts` & `AGENTS.md`)**: Auto-generate tipe TypeScript tabel aktif + tombol **Copy AI Prompt** dan konversi 1-klik **Create JS Function** dari Visual SQL Query Builder.
