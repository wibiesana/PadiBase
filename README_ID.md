# 🌾 PadiBase (Backend-as-a-Service dengan Rust)

> **Bahasa:** [English](README.md) | **Bahasa Indonesia** | **Changelog:** [CHANGE_LOG.md](CHANGE_LOG.md)

**PadiBase** adalah Backend-as-a-Service (BaaS) modern yang dibangun dari nol menggunakan **Rust**. Dirancang untuk performa tinggi, hemat memori, dan dikemas sebagai **satu file executable (single binary)** lengkap dengan dashboard Admin Studio (`/_padibase/`) tanpa dependensi runtime eksternal.

---

## 📚 Daftar Isi

1. [Fitur Utama](#-1-fitur-utama)
2. [Download & Mulai Cepat](#-2-download--mulai-cepat)
   - [Download Binary Siap Pakai](#21-download-binary-siap-pakai)
   - [Ekstrak & Jalankan](#22-ekstrak--jalankan)
   - [Setup Awal (Admin & `.env`)](#23-setup-awal-admin--env)
   - [Konfigurasi Database (SQLite, MySQL, MariaDB, PostgreSQL)](#24-konfigurasi-database)
   - [Verifikasi Checksum (Opsional)](#25-verifikasi-checksum-opsional)
   - [Update Otomatis ke Rilis Terbaru](#26-update-otomatis-ke-rilis-terbaru)
3. [Referensi Lengkap Perintah CLI](#-3-referensi-lengkap-perintah-cli)
   - [Server, Setup & Admin](#31-server-setup--admin)
   - [Role & Resource Tabel](#32-role--resource-tabel)
   - [Metode Auth & MFA (`padibase auth`)](#33-metode-auth--mfa-padibase-auth)
   - [Template Email (`padibase email`)](#34-template-email-padibase-email)
   - [Cron, Storage, Migrasi & Seed](#35-cron-storage-migrasi--seed)
   - [Export API Collection & Self-Update](#36-export-api-collection--self-update)
   - [Matriks Keamanan Environment](#37-matriks-keamanan-environment)
4. [Autentikasi & Multi-Factor Auth (MFA)](#-4-autentikasi--mfa)
   - [Endpoint Auth Inti](#41-endpoint-auth-inti)
   - [Multi-Method Auth (Password, Email OTP, OAuth2, TOTP)](#42-multi-method-auth)
   - [MFA 2 Langkah & `skipForOAuth2`](#43-mfa-2-langkah--skipforoauth2)
   - [Kebijakan Sesi (`multi`, `single`, `single_per_device`)](#44-kebijakan-sesi-multi-single-single_per_device)
5. [Email & Template SMTP](#-5-email--template-smtp)
6. [Tabel, Record, Relasi & Eager Loading](#-6-tabel-record-relasi--eager-loading)
7. [Keamanan, RBAC & Field Projections](#-7-keamanan-rbac--field-projections)
8. [Realtime SSE (via JS/TS SDK)](#-8-realtime-sse-via-jsts-sdk)
9. [Sistem Penyimpanan File (Storage)](#-9-sistem-penyimpanan-file-storage)
10. [Visual SQL Builder, Transaksi & Cron REST API](#-10-visual-sql-builder-transaksi--cron-rest-api)
11. [Server-Side JS Functions (`/api/fn/*`)](#-11-server-side-js-functions-apifn)
12. [Backup & Restore Sistem](#-12-backup--restore-sistem)
13. [Deploy ke Production (Semua OS) & Best Practices](#-13-deploy-ke-production-semua-os--best-practices)
14. [Build Dari Source (Opsional untuk Kontributor)](#-14-build-dari-source-opsional-untuk-kontributor)

---

## ⚡ 1. Fitur Utama

- **Multi-Database Engine**: Mendukung **SQLite** bawaan (WAL mode, tanpa setup) serta **MySQL**, **MariaDB**, dan **PostgreSQL** melalui `DATABASE_URL`, `.env`, atau `--db-url`.
- **Autentikasi Multi-Metode & MFA**: Identity/Password, toggle registrasi publik (`allowRegister`), **Email OTP**, **OAuth2** (15 preset bawaan + OIDC kustom dengan PKCE), **Google Authenticator / TOTP (RFC 6238)**, **MFA 2 langkah** dengan opsi **`skipForOAuth2`**, dan **Kebijakan Sesi** yang dapat dikonfigurasi (`multi`, `single`, `single_per_device`).
- **Editor Template Email Live**: Ubah subject & HTML body untuk **Welcome**, **Verification**, **OTP Code**, **Forgot Password**, **Password Changed**, dan **Admin Created** dari **Studio UI** atau CLI **`padibase email`** tanpa restart server.
- **Tabel Dinamis, Relasi & Eager Loading**: Buat tabel Base & Auth saat runtime, deteksi `FOREIGN KEY` fisik otomatis, batch eager loading (tanpa N+1), proyeksi field (Resource Projections), dan opsi menyembunyikan kolom FK mentah (`hideForeignKeys` / `--hide-fk`).
- **RBAC & Keamanan Granular**: Hashing **Argon2id**, autentikasi **JWT**, aturan akses terpisah untuk `list` vs `all`, dan rate limiting untuk endpoint auth.
- **Realtime SSE**: Menyiarkan event `create`, `update`, dan `delete` ke client yang berlangganan melalui `/api/realtime`.
- **Storage Berbasis Bucket**: Storage explorer (lokal atau S3) dengan upload drag-and-drop, preview gambar, dan header anti-XSS untuk file aktif.
- **Server-Side JS Functions**: Fungsi QuickJS-NG dengan hot-reload di `./padi_functions/*.js`, override route, Active Record (`ctx.table`), pagination, transaksi atomik, `ctx.http`, `ctx.crypto`, `ctx.cache`, dan penjadwalan Cron.
- **Admin Studio Terintegrasi**: Dashboard web embedded di `/_padibase/`.
- **Siap untuk AI**: Otomatis menghasilkan definisi TypeScript (`padibase.d.ts`) dan Agent Skills (`.agents/skills/padibase/`).
- **Export Postman Collection**: Ekspor semua tabel atau satu tabel ke format Postman v2.1.0.

---

## 🚀 2. Download & Mulai Cepat

Tidak perlu install Rust, Node.js, atau compile sendiri — cukup download single binary siap pakai sesuai sistem operasi lalu jalankan.

### 2.1 Download Binary Siap Pakai

Download arsip rilis terbaru dari **[GitHub Releases](https://github.com/wibiesana/padi_baas/releases)**:

| Sistem Operasi | Arsitektur | File yang Di-download |
|---|---|---|
| **Windows** | x64 (Intel/AMD) | `padibase-vX.Y.Z-windows-x86_64.zip` |
| **Windows** | ARM64 | `padibase-vX.Y.Z-windows-arm64.zip` |
| **Linux** | x64 (Intel/AMD) | `padibase-vX.Y.Z-linux-x86_64.tar.gz` |
| **Linux** | ARM64 | `padibase-vX.Y.Z-linux-arm64.tar.gz` |
| **macOS** | Apple Silicon (M1–M4) | `padibase-vX.Y.Z-macos-arm64.tar.gz` |
| **macOS** | Intel | `padibase-vX.Y.Z-macos-x86_64.tar.gz` |

### 2.2 Ekstrak & Jalankan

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

_(Di macOS, jika Gatekeeper memblokir binary hasil download, jalankan `xattr -d com.apple.quarantine ./padibase` sekali saja.)_

Buka di browser:

- **Admin Studio:** `http://127.0.0.1:8085/_padibase/`
- **REST API:** `http://127.0.0.1:8085/api/`
- **Health Check:** `GET http://127.0.0.1:8085/api/health`
- **Public App / Situs Statis (`padi_public`):** `http://127.0.0.1:8085/` _(jika `PADI_PUBLIC_ENABLED=true` di `.env`)_

#### Hosting Frontend (Di Server yang Sama atau Domain Terpisah)

Anda memiliki dua pilihan fleksibel untuk men-deploy frontend (Vue, React, Vite, HTML, dll.):

- **Opsi A — Di server yang sama (`padi_public`):** Hosting hasil build frontend langsung dari `/` pada port yang sama dengan PadiBase:
  ```env
  PADI_PUBLIC_ENABLED=true
  PADI_PUBLIC_DIR=./padi_public
  ```
  - Saat diaktifkan, PadiBase otomatis membuat `./padi_public/index.html` jika belum ada dan melayani file statis dengan SPA fallback ke `index.html`.
  - Salin file hasil build frontend (`dist/*`) ke `./padi_public/` lalu buka `http://127.0.0.1:8085/`.
  - Hindari titik (`.`) di parameter route frontend (contoh: `/profile/john.doe`), karena path dengan segmen terakhir mengandung titik selain `.html`/`.htm` dianggap sebagai request file statis.

- **Opsi B — Di host / domain terpisah:** Simpan frontend di tempat lain (seperti Vercel, Netlify, Cloudflare Pages, shared hosting, atau server lain), arahkan URL API aplikasi ke server PadiBase (contoh: `https://api.yourdomain.com`), lalu izinkan origin frontend di `.env`:
  ```env
  CORS_ALLOWED_ORIGINS=https://app.yourdomain.com
  ```

### 2.3 Setup Awal (Admin & `.env`)

Anda bisa menjalankan wizard setup interaktif sebelum menyalakan server (atau `serve` akan menjalankannya otomatis jika `.env` belum ada):

```bash
padibase init
```

Atau buat akun superuser pertama secara langsung:

- Buka `http://127.0.0.1:8085/_padibase/` dan lengkapi **Create First Superuser**, **atau**
- Jalankan dari terminal:
  ```bash
  padibase admin create admin@example.com "StrongPassword123!"
  ```

### 2.4 Konfigurasi Database

Secara default, PadiBase memakai **SQLite** embedded di `./padi_data/data.db` tanpa setup tambahan.

Untuk menggunakan database eksternal, kirim `--db-url` atau atur di `.env`:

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

### 2.5 Verifikasi Checksum (Opsional)

Setiap rilis GitHub menyertakan `SHA256SUMS.txt`:

```bash
# Linux / macOS
sha256sum -c SHA256SUMS.txt --ignore-missing
```

```powershell
# Windows (PowerShell)
Get-FileHash .\padibase-v0.1.6-windows-x86_64.zip -Algorithm SHA256
```

### 2.6 Update Otomatis ke Rilis Terbaru

```bash
# Cek apakah ada versi baru
padibase update --check

# Backup binary lama & install rilis terbaru secara otomatis
padibase update
```

---

## 🖥️ 3. Referensi Lengkap Perintah CLI

Jalankan semua perintah menggunakan binary yang sudah di-download (`padibase` di Linux/macOS, atau `.\padibase.exe` di Windows).

### 3.1 Server, Setup & Admin

```bash
# Wizard setup interaktif (.env, driver database, superuser pertama)
padibase init

# Jalankan server
padibase serve --http 127.0.0.1:8085 --dir ./padi_data

# Refresh cache server yang sedang berjalan (tabel, settings, cron, JS functions, AI context) tanpa restart
padibase refresh

# Kelola Realtime SSE per tabel atau semua tabel (jalankan `padibase refresh` sesudahnya)
padibase realtime status
padibase realtime off posts
padibase realtime off --all
padibase realtime on --all

# Kelola Blameable Behaviour (created_by / updated_by) per tabel atau semua tabel (jalankan `padibase refresh` sesudahnya)
padibase blameable status
padibase blameable off posts
padibase blameable off --all
padibase blameable on --all

# Buat atau perbarui akun superuser
padibase admin create admin@example.com "StrongPassword123!"

# Tampilkan versi terpasang
padibase version
```

### 3.2 Role & Resource Tabel

```bash
# Kelola role RBAC
padibase role list
padibase role add manager
padibase role remove manager

# Konfigurasi field resource projection & mode relasi tabel
padibase resource get posts
padibase resource set posts --mode custom
padibase resource set posts --mode custom --fields "id,title" --hide-fk true
```

### 3.3 Metode Auth & MFA (`padibase auth`)

> **Khusus mode development (`APP_ENV=development`).** Semua perubahan disimpan langsung ke `_tables.options.authOptions` dan menyembunyikan `clientSecret` secara default.

```bash
# Lihat pengaturan authOptions saat ini (tambahkan --reveal-secrets untuk menampilkan secret OAuth2)
padibase auth show --table users

# Aktifkan / nonaktifkan registrasi publik (POST .../register) & wajib verifikasi email
padibase auth register --table users --enable
padibase auth register --table users --require-verification true
padibase auth register --table users --disable

# Login Identity / Password & kolom identitas yang diizinkan
padibase auth password --table users --enable --identity-fields email,username
padibase auth password --table users --disable

# Opsi Email OTP (duration: 30..=3600s, length: 4..=8 digit)
padibase auth otp --table users --enable --duration 180 --length 6

# Opsi Google Authenticator / TOTP
padibase auth totp --table users --enable --issuer "MyApp"

# Toggle OAuth2 & kelola provider (URL preset bawaan terisi otomatis)
padibase auth oauth2 --table users --enable
padibase auth oauth2-set google --table users --client-id "..." --client-secret "..."
padibase auth oauth2-set github --table users --client-id "..." --client-secret "..." --pkce true
padibase auth oauth2-remove github --table users

# Opsi MFA (2FA) (memerlukan minimal 2 metode auth berbeda yang aktif)
padibase auth mfa --table users --enable --duration 1800

# MFA dengan bypass OAuth2 standalone (password wajib OTP/TOTP, Google/GitHub langsung masuk)
padibase auth mfa --table users --enable --duration 1800 --skip-for-oauth2 true

# Nonaktifkan bypass OAuth2 (kembali wajib 2 faktor untuk SEMUA metode)
padibase auth mfa --table users --skip-for-oauth2 false

# Kebijakan sesi (kontrol login bersamaan: multi | single | single_per_device)
padibase auth session --table users --mode single_per_device
padibase auth session --table users --mode single
padibase auth session --table users --mode multi
```

### 3.4 Template Email (`padibase email`)

> **Khusus mode development (`APP_ENV=development`).** Disimpan di system settings (`email_templates`) dan langsung aktif tanpa restart.

Key template yang valid: `welcome`, `verification`, `otp`, `forgot_password`, `password_changed`, `admin_created`.

```bash
# Tampilkan semua template & statusnya (DEFAULT / CUSTOM)
padibase email show

# Lihat subject & HTML body lengkap untuk 1 template
padibase email show otp

# Ubah subject saja (body lama dipertahankan)
padibase email set welcome --subject "Selamat datang di {appName}!"

# Ubah subject & HTML body langsung
padibase email set otp --subject "Kode Login {APP_NAME}" --body "<h2>{OTP_CODE}</h2><p>Berlaku {EXPIRES_LABEL}</p>"

# Ubah HTML body dari file
padibase email set verification --body-file ./templates/verify.html

# Reset 1 template atau semua template ke default bawaan
padibase email reset otp
padibase email reset all
```

### 3.5 Cron, Storage, Migrasi & Seed

```bash
# Cron jobs
padibase cron list
padibase cron add daily-cleanup -s "0 0 * * *" -t sql
padibase cron enable daily-cleanup
padibase cron disable daily-cleanup
padibase cron run daily-cleanup
padibase cron remove daily-cleanup

# Inspeksi storage (lokal & S3)
padibase storage info
padibase storage list
padibase storage list avatars
padibase storage read avatars/example.png

# Migrasi skema (khusus development)
padibase migrate make add_products_table
padibase migrate

# Seeding data dummy kontekstual (khusus development)
padibase seed products --count 10
padibase seed users --count 5 --fresh
```

### 3.6 Export API Collection & Self-Update

```bash
# Ekspor Postman v2.1.0 API collection (khusus development; folder Admin & Schema dikecualikan secara default)
padibase api-collection --force
padibase api-collection --collection users --force
padibase api-collection --include-admin --force
padibase api-collection --output ./my_collections --base-url "http://127.0.0.1:8085"

# Cek / install rilis GitHub terbaru
padibase update --check
padibase update
```

### 3.7 Matriks Keamanan Environment

| Perintah | Environment | Catatan |
|---|---|---|
| `serve`, `version`, `admin create` | **Dev & Prod** | Production menolak berjalan jika `JWT_SECRET` < 32 karakter. |
| `role`, `resource`, `cron`, `storage` | **Dev & Prod** | Perintah operasional yang aman. |
| `init` | **Setup Awal** | Menimpa `.env` yang sudah ada diblokir di production. |
| `auth` | **Dev Only** | Mengubah `_tables.options.authOptions`; diblokir di prod. |
| `email` | **Dev Only** | Mengubah `email_templates` di system settings; diblokir di prod. |
| `migrate`, `seed`, `api-collection` | **Dev Only** | Diblokir saat `APP_ENV=production`. |

---

## 🔐 4. Autentikasi & MFA

### 4.1 Endpoint Auth Inti

Route shortcut `/api/auth/*` menargetkan tabel auth default `users`; ganti dengan `/api/:authTable/*` atau `/api/collections/:authTable/*` untuk tabel auth lainnya.

| Method | Endpoint | Deskripsi |
|---|---|---|
| `GET` | `/api/auth/methods` | Cek metode auth yang aktif & daftar provider OAuth2 publik (tanpa `clientSecret`) |
| `POST` | `/api/auth/register` | Registrasi user baru (diatur `authOptions.allowRegister`, terpisah dari `createRule`) |
| `POST` | `/api/auth/login` | Login dengan `identity` / `email` / `username` + `password` |
| `POST` | `/api/auth/forgot-password` | Request token reset password |
| `POST` | `/api/auth/reset-password` | Reset password dengan token sekali pakai |
| `POST` | `/api/auth/change-password` | Ganti password user yang sedang login |
| `GET` | `/api/auth/me` | Ambil profil user saat ini |
| `POST` | `/api/auth/refresh` | Perbarui token JWT |
| `POST` | `/api/auth/logout` | Logout / hapus sesi auth saat ini |
| `POST` | `/api/auth/request-verification` | Kirim link/token verifikasi email ke user |
| `GET` / `POST` | `/api/auth/confirm-verification` | Konfirmasi email user menggunakan token verifikasi |
| `POST` | `/api/admins/users/:id/verify` | *(Admin)* Tandai user sebagai terverifikasi secara manual |
| `POST` | `/api/admins/users/:id/send-verification` | *(Admin)* Kirim ulang email verifikasi ke user |

### 4.2 Multi-Method Auth

| Metode | Endpoint | Payload Utama / Catatan |
|---|---|---|
| **Email OTP** | `POST /api/auth/request-otp`<br>`POST /api/auth/auth-with-otp` | `{ "email": "..." }` → `{ "otpId", "expiresIn" }`<br>`{ "otpId": "...", "password": "123456", "mfaId"?: "..." }` |
| **OAuth2** | `POST /api/auth/auth-with-oauth2` | `{ "provider": "google", "code": "...", "redirectUrl": "...", "codeVerifier"?: "...", "mfaId"?: "..." }`<br>15 preset bawaan: `apple`, `google`, `microsoft`, `yandex`, `facebook`, `github`, `gitlab`, `bitbucket`, `discord`, `twitter`, `spotify`, `slack`, `twitch`, `linkedin`, `kakao` + OIDC kustom. |
| **TOTP (Google Authenticator)** | `GET /api/auth/totp/status`<br>`POST /api/auth/totp/setup`<br>`POST /api/auth/totp/confirm`<br>`POST /api/auth/totp/disable`<br>`POST /api/auth/auth-with-totp` | RFC 6238 pure-Rust (6 digit, jendela 30 detik, skew ±30 detik, proteksi replay). Render `otpauthUrl` sebagai QR code saat aktivasi. |

### 4.3 MFA 2 Langkah & `skipForOAuth2`

- Saat **`mfa.enabled = true`**, menyelesaikan faktor 1 akan mengembalikan **`401 Unauthorized`**:
  ```json
  {
    "code": 401,
    "message": "Multi-factor authentication is required. Complete a second distinct auth method with this mfaId.",
    "mfaId": "abc123...",
    "expiresIn": 1800,
    "firstMethod": "password"
  }
  ```
- Kirim metode kedua yang **berbeda** (`otp`, `totp`, `oauth2`, atau `password`) dengan menyertakan `"mfaId": "abc123..."` untuk memakai sesi `_mfas` sekali pakai dan mendapatkan token JWT.
- **`mfa.skipForOAuth2`** (default `true`):
  - Jika **`true`**, login OAuth2 standalone (misalnya Google/GitHub **tanpa** `mfaId`) langsung masuk tanpa faktor kedua, sedangkan login email/password tetap wajib MFA (OTP atau TOTP).
  - Mengirim `mfaId` secara eksplisit ke `auth-with-oauth2` tetap memvalidasi MFA tahap 2 seperti biasa.

```javascript
// Contoh JavaScript: Password -> Email OTP (OAuth2 tetap bisa login langsung jika skipForOAuth2=true)
const loginRes = await fetch('http://127.0.0.1:8085/api/auth/login', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({ identity: 'user@example.com', password: 'secret' }),
});
const loginData = await loginRes.json();

if (loginRes.status === 401 && loginData.mfaId) {
  // Tahap 2A: Request Email OTP
  const otpRes = await fetch('http://127.0.0.1:8085/api/auth/request-otp', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ email: 'user@example.com' }),
  });
  const { otpId } = await otpRes.json();

  // Tahap 2B: Verifikasi OTP dengan mfaId
  const verifyRes = await fetch('http://127.0.0.1:8085/api/auth/auth-with-otp', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ otpId, password: '123456', mfaId: loginData.mfaId }),
  });
  const session = await verifyRes.json(); // { token, record }
}
```

### 4.4 Kebijakan Sesi (`multi`, `single`, `single_per_device`)

Atur login bersamaan per tabel auth melalui **Studio → Tables → API & Rules → Settings → Session Policy** atau CLI (`padibase auth session --table users --mode <mode>`):

- **`multi`** *(default)*: Sesi aktif bersamaan tanpa batas di berbagai browser dan perangkat.
- **`single`**: Hanya **1 sesi aktif** yang diizinkan secara global di semua perangkat. Login baru di perangkat lain otomatis mengeluarkan (revoke) sesi sebelumnya.
- **`single_per_device`**: Hanya **1 sesi aktif per channel perangkat** (mis. `web`, `mobile`, `desktop`, `tablet`, atau channel kustom melalui field `deviceType` pada body login atau header HTTP `X-Device-Type`). Login di browser kedua hanya mengeluarkan sesi `web` sebelumnya tanpa mengganggu sesi `mobile` yang sedang aktif.
- **Logout & Ganti Password**: `POST /api/auth/logout` hanya mencabut sesi pada channel saat ini untuk mode `single_per_device`, sedangkan `change-password` dan `reset-password` selalu mencabut **seluruh** channel yang aktif.

---

## 📧 5. Email & Template SMTP

- **Koneksi SMTP** (`SMTP_ENABLED`, `SMTP_HOST`, `SMTP_PORT`, `SMTP_USERNAME`, `SMTP_PASSWORD`, `SMTP_ENCRYPTION`, `SMTP_FROM_NAME`, `SMTP_FROM_ADDRESS`) diatur khusus di `.env` dan memerlukan restart server.
- **Template email** (`email_templates` di system settings) dapat diedit langsung melalui **Studio → Settings → Mail & SMTP → Email Templates** atau CLI **`padibase email`** tanpa restart.

| Key Template | Kegunaan | Variabel Tersedia |
|---|---|---|
| `welcome` | Registrasi user baru | `{appName}`, `{appUrl}`, `{name}`, `{email}`, `{collection}` |
| `verification` | Verifikasi email | `{appName}`, `{appUrl}`, `{email}`, `{token}`, `{verifyUrl}` |
| `otp` | Kode login sekali pakai | `{APP_NAME}`, `{EMAIL}`, `{OTP_CODE}`, `{EXPIRES_LABEL}` |
| `forgot_password` | Request token reset password | `{appName}`, `{appUrl}`, `{email}`, `{token}` |
| `password_changed` | Peringatan ganti password | `{appName}`, `{appUrl}`, `{email}`, `{date}` |
| `admin_created` | Pemberitahuan admin baru | `{appName}`, `{appUrl}`, `{email}` |

**Kontrol editor Studio:**
- **Insert variable**: klik chip variabel untuk menyisipkan placeholder ke HTML body.
- **Load Example**: memuat contoh template default ke editor tanpa menimpa database sebelum klik Save.
- **Reset to Default**: menghapus override kustom dan kembali ke template bawaan.
- **Send Test Email** (`POST /api/settings/test-email`): uji coba `test`, `welcome`, `verification`, `otp`, `forgot_password`, `password_changed`, atau `admin_created`.

---

## 📦 6. Tabel, Record, Relasi & Eager Loading

### Manajemen Tabel (Admin)
- `GET /api/tables` — Daftar semua tabel
- `POST /api/tables` — Buat tabel baru (tabel SQL dibuat otomatis)
- `GET /api/tables/:name_or_id` — Lihat skema tabel
- `PATCH /api/tables/:name_or_id` — Perbarui skema tabel
- `DELETE /api/tables/:name_or_id` — Hapus tabel

### CRUD Record Dinamis
- `GET /api/tables/:table/records?page=1&perPage=30&sort=-created` — Daftar berhalaman
- `GET /api/tables/:table/records/all` (atau `GET /api/:table/all`) — Semua data tanpa pagination
- `POST /api/tables/:table/records` — Tambah record
- `GET /api/tables/:table/records/:id` — Detail 1 record
- `PATCH /api/tables/:table/records/:id` — Perbarui record
- `DELETE /api/tables/:table/records/:id` — Hapus record

### Relasi & Eager Loading (Tanpa N+1)
- Dideteksi otomatis dari constraint `FOREIGN KEY` fisik atau konvensi nama `*_id`.
- Dimuat secara batch dengan satu query `WHERE id IN (...)` per relasi.
- Atur per request:
  - `?with=user,category` — Muat relasi tertentu saja
  - `?with=*` atau `?auto_load=true` — Muat semua relasi
  - `?with=none` atau `?auto_load=false` — Nonaktifkan pemuatan relasi
- Aturan `ON DELETE` saat membuat kolom `relation`:
  - **Wajib (`NOT NULL`)**: `ON DELETE CASCADE`
  - **Opsional (Nullable)**: `ON DELETE SET NULL`

---

## 🔒 7. Keamanan, RBAC & Field Projections

- **Mutasi default (`create`, `update`, `delete`)** wajib login (`@request.auth.id != ""`). Request anonim mendapat `401 Unauthorized`.
- **Aturan `list_rule` vs `all_rule` terpisah**: list berhalaman bisa dibuat publik sementara endpoint `/all` dibatasi hanya user login/admin.
- **Ekspresi role**: `@request.auth.role = 'admin'`, `@request.auth.role in ['admin', 'manager']`, atau singkat `admin, user`.
- **Aturan pemilik (owner)**: `id = @request.auth.id` atau `user_id = @request.auth.id`.
- **Field Projections di sisi server**: Atur kolom yang boleh tampil per endpoint (`list`, `all`, `view`) di **API Endpoints & Rules**; kolom yang tidak diizinkan tidak pernah dikirim meski diminta via `?fields=...`.
- **Auth Rate Limiting**: Aktif otomatis pada login, register, OTP, OAuth2, dan TOTP.

---

## ⚡ 8. Realtime SSE (via JS/TS SDK)

Install SDK resmi JavaScript/TypeScript PadiBase:

```bash
npm install padibase
```

```javascript
import PadiBase from 'padibase';

const padi = new PadiBase('http://127.0.0.1:8085');

// Subscribe ke semua event di satu tabel (SSE: GET /api/realtime)
const unsubAll = padi.table('posts').subscribe('*', (e) => {
  console.log(e.action, e.record);
});

// Subscribe ke 1 record tertentu
const unsubOne = padi.table('posts').subscribe('105', (e) => {
  console.log('Updated:', e.record);
});

// Berhenti subscribe
unsubOne();
```

---

## 📁 9. Sistem Penyimpanan File (Storage)

- Mendukung driver **Lokal** (`padi_data/storage/`) dan **S3-compatible** (`STORAGE_DRIVER=local|s3`).
- Batas ukuran upload diatur oleh `MAX_UPLOAD_MB` (default `50` MB).
- Dilindungi dari directory traversal, prefix UUID, header anti-XSS (`Content-Security-Policy: default-src 'none'; sandbox`, `X-Content-Type-Options: nosniff`), dan pembersihan file otomatis saat record diperbarui/dihapus.
- **Upload lewat `multipart/form-data`:**
  ```javascript
  const formData = new FormData();
  formData.append('name', 'Budi Santoso');
  formData.append('avatar', fileInput.files[0]);

  await fetch('http://127.0.0.1:8085/api/tables/teachers/records', {
    method: 'POST',
    headers: { Authorization: `Bearer ${token}` },
    body: formData,
  });
  ```
- **Endpoint bucket & listing storage:**
  - `GET /api/storage` — Ringkasan bucket & file tersimpan
  - `GET /api/storage/buckets` / `POST /api/storage/buckets` — Daftar atau buat bucket baru
  - `GET /api/storage/files` — Daftar semua file di storage
- **Endpoint file khusus:**
  - `POST /api/files/:table/:record_id`
  - `GET /api/files/:table/:record_id/:filename` (`?download=1` untuk paksa download, `?token=...` untuk file terproteksi)
  - `DELETE /api/files/:table/:record_id/:filename`

---

## 🛠️ 10. Visual SQL Builder, Transaksi & Cron REST API

- **Transaksi Atomik Multi-Langkah:** `POST /api/transactions` (alias: `POST /api/batch`) mengeksekusi `create`, `update`, `delete`, atau `sql` dalam satu transaksi `BEGIN ... COMMIT` / `ROLLBACK`:
  ```json
  {
    "operations": [
      { "type": "create", "table": "orders", "data": { "customer_id": 1, "total": 150000 } },
      { "type": "sql", "query": "UPDATE products SET stock = stock - 1 WHERE id = ?", "params": [10] }
    ]
  }
  ```
- **SQL Berparameter (Khusus Admin):** `POST /api/sql` (alias: `POST /api/sql/query`, `POST /api/sql/execute`).
- **Cron Jobs REST API (Khusus Admin):**
  - `GET /api/cron/jobs` / `POST /api/cron/jobs` — Daftar atau buat job terjadwal
  - `PATCH /api/cron/jobs/:id` / `DELETE /api/cron/jobs/:id` — Ubah atau hapus job
  - `POST /api/cron/jobs/:id/run` — Jalankan job sekarang
- **Visual SQL Builder** di `/_padibase/`: Mendukung `SELECT DISTINCT`, `JOIN` (auto-detect relasi + output nested `JSON_OBJECT(...)`), `COUNT`/`SUM`/`AVG`/`MIN`/`MAX`/`COALESCE`/`ROUND`/`GROUP_CONCAT`, `GROUP BY`, `HAVING`, dan konversi 1-klik ke **Server-Side JS Function**.

---

## ⚡ 11. Server-Side JS Functions (`/api/fn/*`)

Buat file `.js` di `./padi_functions/`. PadiBase melakukan hot-reload otomatis melalui QuickJS-NG tanpa perlu compile ulang.

### Field `config` (`PadiFunctionConfig`)

| Field | Tipe | Deskripsi |
|---|---|---|
| `methods` | `string[]` | Metode HTTP yang diizinkan, contoh: `["GET"]`, `["POST", "PATCH"]` |
| `rule` | `string` | Aturan akses: `"public"`, `'@request.auth.id != ""'`, `"admin"`, atau ekspresi RBAC |
| `route` | `string` | Custom route atau override opsional (contoh: `"/api/orders/summary/:status"`) |
| `description` | `string` | Deskripsi singkat yang tampil di Studio & export Postman |
| `timeoutMs` | `number` | Timeout eksekusi opsional dalam milidetik |

### Referensi API `ctx`

| Objek / Method | Method yang Tersedia |
|---|---|
| `ctx.table(name)` | Fluent query & Active Record: `.where()`, `.sort()` / `.orderBy()`, `.expand()` / `.with()`, `.fields()` / `.select()`, `.raw()`, `.realtime()`, `.page()`, `.perPage()`, `.limit()`, `.skipTotal()`, `.list()`, `.get()`, `.getOne()` / `.findById()`, `.first()`, `.count()`, `.create()`, `.update()`, `.save()`, `.delete()` / `.remove()` |
| `ctx.db` | `.query()`, `.queryOne()`, `.execute()`, `.paginate(sql, params, page, perPage)`, `.transaction((tx) => ...)` |
| `ctx.http` | `.request(method, url, opts)`, `.get()`, `.post()`, `.put()`, `.patch()`, `.delete()` |
| `ctx.crypto` | `.hmacSha256(secret, data)`, `.sha256(data)`, `.uuid()` |
| `ctx.cache` | `.get(key)`, `.set(key, val, ttlSeconds?)`, `.del(key)`, `.delPrefix(prefix)`, `.remember(key, ttlSeconds, fn)`, `.isRedis()` |
| `ctx.auth` | Objek user/admin yang sedang login atau `null` |
| `ctx.env(key, fallback?)` | Baca variabel dari `.env` |
| `ctx.log(...args)` | Tulis log terstruktur |
| `ctx.json(data, status?, headers?)` | Kembalikan response JSON |
| `ctx.error(message, status?)` | Kembalikan response error JSON |

### Contoh 1: `GET` dengan `ctx.db.paginate`

```javascript
// padi_functions/orders_summary.js
export const config = {
  methods: ["GET"],
  rule: '@request.auth.id != ""',
  route: "/api/orders/summary/:status",
  description: "Ringkasan order berhalaman berdasarkan status",
};

export default function (req, ctx) {
  const status = req.params.status || "paid";
  const page = Number(req.query.page || 1);

  const data = ctx.db.paginate(
    "SELECT id, total, status, created FROM orders WHERE status = ? ORDER BY created DESC",
    [status],
    page,
    20
  );

  return ctx.json({ status, ...data });
}
```

### Contoh 2: `POST` dengan `ctx.db.transaction` & `ctx.table`

```javascript
// padi_functions/create_order.js
export const config = {
  methods: ["POST"],
  rule: '@request.auth.id != ""',
  description: "Buat order dan kurangi stok produk secara atomik",
};

export default function (req, ctx) {
  const { product_id, qty } = req.body || {};
  if (!product_id || !qty || qty <= 0) {
    return ctx.error("product_id atau qty tidak valid", 400);
  }

  const order = ctx.db.transaction((tx) => {
    const product = tx.table("products").getOne(product_id);
    if (!product || product.stock < qty) {
      throw new Error("Stok tidak mencukupi");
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

### Contoh 3: Verifikasi Webhook (`ctx.crypto`) + Request Keluar (`ctx.http`)

```javascript
// padi_functions/payment_webhook.js
export const config = {
  methods: ["POST"],
  rule: "public",
  description: "Verifikasi signature HMAC-SHA256 dan kirim notifikasi Slack",
};

export default function (req, ctx) {
  const secret = ctx.env("WEBHOOK_SECRET");
  const signature = req.headers["x-signature"] || "";
  const expected = ctx.crypto.hmacSha256(secret, JSON.stringify(req.body || {}));

  if (signature !== expected) {
    return ctx.error("Signature tidak valid", 401);
  }

  const webhookUrl = ctx.env("SLACK_WEBHOOK_URL");
  if (webhookUrl) {
    ctx.http.post(webhookUrl, {
      body: { text: `Pembayaran diterima: ${req.body.order_id}` },
    });
  }

  return ctx.json({ received: true, id: ctx.crypto.uuid() });
}
```

### Contoh 4: Caching dengan `ctx.cache.remember`

```javascript
// padi_functions/stats.js
export const config = {
  methods: ["GET"],
  rule: "public",
  description: "Statistik dashboard dengan cache (TTL 60 detik)",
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

## 💾 12. Backup & Restore Sistem

- `GET /api/backups` — Daftar snapshot backup
- `POST /api/backups` — Buat snapshot SQLite atomik
- `GET /api/backups/:filename` — Download backup
- `POST /api/backups/:filename/restore` — Restore dari snapshot
- `DELETE /api/backups/:filename` — Hapus backup

---

## 🚀 13. Deploy ke Production (Semua OS) & Best Practices

### 13.1 Rekomendasi `.env` Production

Buat file `.env` di samping binary `padibase` (jangan pernah mengekspos `.env` ke publik):

```env
APP_ENV=production
APP_DEBUG=false
APP_HOST=127.0.0.1
APP_PORT=8085

# WAJIB di production (minimal 32 karakter acak; server menolak boot jika kurang)
JWT_SECRET=ganti_dengan_string_acak_panjang_minimal_32_karakter

# Batasi CORS ke domain frontend asli Anda
CORS_ALLOWED_ORIGINS=https://app.yourdomain.com

# Database (default sqlite, atau mysql / mariadb / postgres)
DB_DRIVER=sqlite
# DB_HOST=127.0.0.1
# DB_PORT=3306
# DB_DATABASE=padibase
# DB_USERNAME=padibase
# DB_PASSWORD=strong_db_password

# Opsional: hosting hasil build frontend SPA di /
PADI_PUBLIC_ENABLED=true
PADI_PUBLIC_DIR=./padi_public

# Opsional: object storage S3 & Redis cache
# STORAGE_DRIVER=s3
# S3_ENDPOINT=https://...
# S3_BUCKET=my-bucket
# REDIS_URL=redis://127.0.0.1:6379
# REDIS_URL=redis://:your_password@127.0.0.1:6379
# REDIS_URL=redis://your_username:your_password@127.0.0.1:6379/0
# REDIS_URL=rediss://your_username:your_password@your-redis-host:6379   # TLS (contoh: Upstash / Redis Cloud)
# Catatan: URL-encode karakter khusus pada password Redis (@ -> %40, : -> %3A, / -> %2F, # -> %23).

# Email / SMTP (untuk OTP, reset password, verifikasi)
SMTP_ENABLED=true
SMTP_HOST=smtp.yourdomain.com
SMTP_PORT=587
SMTP_USERNAME=noreply@yourdomain.com
SMTP_PASSWORD=your_smtp_password
SMTP_ENCRYPTION=starttls
SMTP_FROM_NAME=MyApp
SMTP_FROM_ADDRESS=noreply@yourdomain.com
```

### 13.2 Linux (Service `systemd`)

```bash
# 1. Buat direktori khusus & user non-root
sudo useradd -r -s /sbin/nologin padibase
sudo mkdir -p /opt/padibase
sudo cp ./padibase /opt/padibase/padibase
sudo cp ./.env /opt/padibase/.env
sudo chown -R padibase:padibase /opt/padibase
sudo chmod 600 /opt/padibase/.env
sudo chmod +x /opt/padibase/padibase
```

Buat `/etc/systemd/system/padibase.service`:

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

Letakkan `padibase.exe` dan `.env` di `C:\padibase\`, lalu pasang sebagai Windows Service menggunakan [NSSM](https://nssm.cc/):

```powershell
nssm install PadiBase "C:\padibase\padibase.exe" "serve"
nssm set PadiBase AppDirectory "C:\padibase"
nssm set PadiBase AppStdout "C:\padibase\logs\stdout.log"
nssm set PadiBase AppStderr "C:\padibase\logs\stderr.log"
nssm set PadiBase Start SERVICE_AUTO_START
nssm start PadiBase
```

_(Alternatif: jalankan `C:\padibase\padibase.exe serve` lewat **Task Scheduler** dengan opsi "Run whether user is logged on or not" saat startup.)_

### 13.4 macOS (Service `launchd`)

Letakkan `padibase` dan `.env` di `/opt/padibase/` (jalankan `xattr -d com.apple.quarantine /opt/padibase/padibase` sekali jika diperlukan), lalu buat `~/Library/LaunchAgents/com.padibase.server.plist`:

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

### 13.5 Reverse Proxy & HTTPS (Wajib untuk Production)

Selalu bind PadiBase ke `127.0.0.1:8085` dan akhiri HTTPS menggunakan **Caddy**, **Nginx**, atau **Apache**.

**Caddy (`Caddyfile` — HTTPS Let's Encrypt otomatis):**

```caddyfile
api.yourdomain.com {
    reverse_proxy 127.0.0.1:8085 {
        flush_interval -1
    }
}
```

**Nginx (aman untuk SSE `/api/realtime`):**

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

**Apache (aktifkan `proxy`, `proxy_http`, dan `headers`; aman untuk SSE `/api/realtime`):**

```apache
<VirtualHost *:80>
    ServerName api.yourdomain.com

    ProxyPreserveHost On
    RequestHeader set X-Forwarded-Proto "https" env=HTTPS

    # Matikan buffering & izinkan koneksi panjang untuk Realtime SSE
    <Location "/api/realtime">
        ProxyPass http://127.0.0.1:8085/api/realtime flushpackets=on timeout=86400
        ProxyPassReverse http://127.0.0.1:8085/api/realtime
    </Location>

    ProxyPass / http://127.0.0.1:8085/
    ProxyPassReverse / http://127.0.0.1:8085/
</VirtualHost>
```

_(Di Debian/Ubuntu, jalankan `sudo a2enmod proxy proxy_http headers && sudo systemctl reload apache2`, lalu aktifkan HTTPS dengan Certbot: `sudo certbot --apache -d api.yourdomain.com`.)_

### 13.6 Checklist Best Practices Production

- **Keamanan:**
  - Set `APP_ENV=production` dan `APP_DEBUG=false` (menonaktifkan CLI dev-only `auth`, `email`, `migrate`, `seed`, `api-collection` dan menyembunyikan log SQL debug).
  - Gunakan `JWT_SECRET` acak yang kuat (≥ 32 karakter) dan batasi permission `.env` (`chmod 600 .env`).
  - Hanya buka port `80`/`443` di firewall — biarkan port `8085` tetap di `127.0.0.1`.
  - Batasi `CORS_ALLOWED_ORIGINS` ke domain frontend Anda.
  - Aktifkan **MFA** dan/atau **TOTP** untuk tabel auth yang sensitif; gunakan `mfa.skipForOAuth2: true` jika ingin login Google/GitHub langsung masuk sementara login password tetap wajib MFA.
  - Atur **Kebijakan Sesi** (`single` atau `single_per_device`) untuk tabel auth yang membutuhkan pembatasan login bersamaan.
- **File & Folder:**
  - Cukup deploy folder runtime di samping binary: `padi_data/`, `padi_functions/`, dan (jika digunakan) `padi_public/`. Jangan ikutkan folder dev-only (`.agents/`, `migrations/`, `api_collection/`).
  - Lindungi `padi_data/` — berisi database SQLite (`data.db`) dan file upload lokal (`storage/`).
- **Backup & Monitoring:**
  - Jadwalkan backup rutin lewat **Studio → Settings → Backups** (atau Cron Job) dan simpan salinan di luar server (mis. S3 / object storage).
  - Pantau uptime melalui `GET /api/health`.
- **Upgrade Aman:**
  - Backup `padi_data/` terlebih dahulu, jalankan `padibase update` (otomatis menyimpan backup binary sebelumnya), lalu restart service (`sudo systemctl restart padibase` / `nssm restart PadiBase`).
- **Tuning Database Optimal (Semua Engine):**
  - Baseline produksi: `APP_ENV=production`, `APP_DEBUG=false`, `SCHEMA_PREWARM=true`, `SCHEMA_CACHE_TTL_SECS=0` (`30` untuk multi-node), `CACHE_SEARCH_TTL_SECS=5`–`60` untuk tabel referensi ramai, `RATE_LIMIT_PER_MINUTE=300`, `AUTH_RATE_LIMIT_PER_MINUTE=15`, dan `ADMIN_2FA_SKIP_LOCAL=true`.
  - **SQLite:** simpan `padi_data/` di SSD/NVMe lokal (1 proses penulis) dan naikkan `SQLITE_CACHE_SIZE_KB=16000`–`64000` pada VPS 2–4 GB+.
  - **MariaDB / MySQL (VPS 4 GB):** atur `innodb_buffer_pool_size=1G`, `innodb_log_file_size=256M`, `max_connections=200`; tutup port `3306` dari publik dan backup dengan `mariadb-dump` / `mysqldump --single-transaction`.
  - **PostgreSQL (VPS 4 GB):** atur `shared_buffers=1GB`, `effective_cache_size=2560MB`, `work_mem=16MB`, `random_page_cost=1.1` (SSD); gunakan PgBouncer untuk multi-node dan backup dengan `pg_dump -Fc`.
  - Gunakan kolom bertipe `relation` eksplisit dan tambahkan composite `"indexes"` pada migrasi untuk query multi-tenant.

---

## 🔧 14. Build Dari Source (Opsional untuk Kontributor)

Jika Anda ingin meng-compile PadiBase sendiri dari source code alih-alih memakai binary GitHub Releases:

```bash
cd ui
npm ci
npm run build
cd ..
cargo build --release
```

Arsip rilis multi-OS dibangun otomatis oleh [`.github/workflows/release.yml`](.github/workflows/release.yml) setiap kali tag versi (`v*`) di-push.
