use anyhow::Result;
use std::path::{Path, PathBuf};
use tracing::info;

use super::auth::{generate_token_key, hash_password};
use super::db::{init_db_with_url, json_get_i64, json_get_str, DbPool, Val};
use super::realtime::RealtimeHub;
use super::schema::{generate_id, Admin};

const DEFAULT_PUBLIC_INDEX_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Under Development</title>
  <style>
    :root {
      --bg: #0b1120;
      --surface: rgba(15, 23, 42, 0.78);
      --border: rgba(148, 163, 184, 0.16);
      --text: #f8fafc;
      --muted: #94a3b8;
      --accent: #22c55e;
      --accent-soft: rgba(34, 197, 94, 0.14);
    }

    * {
      box-sizing: border-box;
      margin: 0;
      padding: 0;
    }

    body {
      min-height: 100vh;
      display: grid;
      place-items: center;
      padding: 24px;
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      color: var(--text);
      background:
        radial-gradient(circle at 20% 20%, rgba(34, 197, 94, 0.12), transparent 40%),
        radial-gradient(circle at 80% 80%, rgba(56, 189, 248, 0.1), transparent 45%),
        var(--bg);
    }

    .card {
      width: 100%;
      max-width: 520px;
      padding: 40px 32px;
      border-radius: 20px;
      background: var(--surface);
      border: 1px solid var(--border);
      backdrop-filter: blur(12px);
      text-align: center;
      box-shadow: 0 24px 60px rgba(0, 0, 0, 0.35);
    }

    .badge {
      display: inline-flex;
      align-items: center;
      gap: 8px;
      padding: 6px 14px;
      border-radius: 999px;
      font-size: 12px;
      font-weight: 600;
      letter-spacing: 0.04em;
      text-transform: uppercase;
      color: var(--accent);
      background: var(--accent-soft);
      border: 1px solid rgba(34, 197, 94, 0.28);
      margin-bottom: 22px;
    }

    .dot {
      width: 8px;
      height: 8px;
      border-radius: 50%;
      background: var(--accent);
      animation: pulse 1.8s ease-in-out infinite;
    }

    h1 {
      font-size: clamp(1.6rem, 3vw, 2rem);
      font-weight: 700;
      letter-spacing: -0.02em;
      margin-bottom: 12px;
    }

    p {
      font-size: 15px;
      line-height: 1.65;
      color: var(--muted);
    }

    .hint {
      margin-top: 24px;
      padding-top: 20px;
      border-top: 1px solid var(--border);
      font-size: 13px;
      color: #64748b;
    }

    code {
      font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
      font-size: 12px;
      color: #cbd5e1;
      background: rgba(148, 163, 184, 0.12);
      padding: 2px 6px;
      border-radius: 6px;
    }

    @keyframes pulse {
      0%, 100% {
        opacity: 1;
        transform: scale(1);
      }
      50% {
        opacity: 0.45;
        transform: scale(0.8);
      }
    }
  </style>
</head>
<body>
  <main class="card">
    <div class="badge">
      <span class="dot" aria-hidden="true"></span>
      Under Development
    </div>
    <h1>We're Building Something New</h1>
    <p>
      This site is currently under active development and will be available soon.
      Thank you for your patience.
    </p>
    <div class="hint">
      Deploy your built SPA assets into <code>padi_public/</code> to replace this page.
    </div>
  </main>
</body>
</html>
"#;

/// Ensure `public_dir` exists and contains a lightweight default `index.html` if missing.
pub fn ensure_public_dir(public_dir: &Path) -> Result<()> {
    if !public_dir.exists() {
        std::fs::create_dir_all(public_dir)?;
    }
    let index_path = public_dir.join("index.html");
    if !index_path.exists() {
        std::fs::write(&index_path, DEFAULT_PUBLIC_INDEX_HTML)?;
    }
    Ok(())
}

#[derive(Clone)]
pub struct AppState {
    pub db: DbPool,
    pub realtime: RealtimeHub,
    pub data_dir: PathBuf,
    pub storage_dir: PathBuf,
    pub functions_dir: PathBuf,
    pub public_dir: PathBuf,
}

impl AppState {
    pub async fn new<P: AsRef<Path>>(data_dir: P) -> Result<Self> {
        Self::new_with_db_url(data_dir, None).await
    }

    pub async fn new_with_db_url<P: AsRef<Path>>(
        data_dir: P,
        db_url: Option<&str>,
    ) -> Result<Self> {
        let data_dir = data_dir.as_ref().to_path_buf();
        let storage_dir = super::env::Env::get("STORAGE_DIR")
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| data_dir.join("storage"));
        if !storage_dir.exists() {
            std::fs::create_dir_all(&storage_dir)?;
        }

        let functions_dir = super::env::Env::get("PADI_FUNCTIONS_DIR")
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("padi_functions"));
        if !functions_dir.exists() {
            std::fs::create_dir_all(&functions_dir)?;
        }

        let public_dir = super::env::Env::get("PADI_PUBLIC_DIR")
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("padi_public"));
        if super::env::Env::padi_public_enabled() {
            ensure_public_dir(&public_dir)?;
        }

        let db = init_db_with_url(&data_dir, db_url).await?;
        let realtime = RealtimeHub::new();
        super::functions::refresh_override_routes(&functions_dir);

        Ok(Self {
            db,
            realtime,
            data_dir,
            storage_dir,
            functions_dir,
            public_dir,
        })
    }

    pub async fn create_admin(&self, email: &str, password: &str) -> Result<Admin> {
        let hash = hash_password(password)?;
        let id = generate_id();
        let token_key = generate_token_key();
        let now = chrono::Utc::now().to_rfc3339();

        let admin = Admin {
            id: id.clone(),
            email: email.to_string(),
            password_hash: hash.clone(),
            token_key: token_key.clone(),
            created: now.clone(),
            updated: now.clone(),
        };

        let sql = if self.db.is_mysql() {
            r#"
            INSERT INTO `_admins` (`id`, `email`, `passwordHash`, `tokenKey`, `created`, `updated`)
            VALUES (?, ?, ?, ?, ?, ?)
            ON DUPLICATE KEY UPDATE
                `passwordHash` = VALUES(`passwordHash`),
                `tokenKey` = VALUES(`tokenKey`),
                `updated` = VALUES(`updated`)
            "#
        } else {
            r#"
            INSERT INTO `_admins` (`id`, `email`, `passwordHash`, `tokenKey`, `created`, `updated`)
            VALUES (?, ?, ?, ?, ?, ?)
            ON CONFLICT(`email`) DO UPDATE SET
                `passwordHash` = excluded.`passwordHash`,
                `tokenKey` = excluded.`tokenKey`,
                `updated` = excluded.`updated`
            "#
        };

        self.db
            .execute(
                sql,
                &[
                    Val::from(&id),
                    Val::from(email),
                    Val::from(&hash),
                    Val::from(&token_key),
                    Val::from(&now),
                    Val::from(&now),
                ],
            )
            .await?;

        info!("Admin created/updated: {}", email);
        Ok(admin)
    }

    pub async fn get_admin_by_email(&self, email: &str) -> Result<Option<Admin>> {
        let row = self
            .db
            .fetch_optional(
                "SELECT `id`, `email`, `passwordHash`, `tokenKey`, `created`, `updated` FROM `_admins` WHERE `email` = ?",
                &[Val::from(email)],
            )
            .await?;

        Ok(row.map(|r| Admin {
            id: json_get_str(&r, "id"),
            email: json_get_str(&r, "email"),
            password_hash: json_get_str(&r, "passwordHash"),
            token_key: json_get_str(&r, "tokenKey"),
            created: json_get_str(&r, "created"),
            updated: json_get_str(&r, "updated"),
        }))
    }

    pub async fn has_admins(&self) -> Result<bool> {
        let row = self
            .db
            .fetch_one("SELECT COUNT(*) as `total` FROM `_admins`", &[])
            .await?;
        let count = json_get_i64(&row, "total");
        Ok(count > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::ensure_public_dir;
    use std::fs;

    #[test]
    fn ensure_public_dir_creates_default_index_without_overwriting() {
        let dir = std::env::temp_dir().join(format!(
            "padibase_test_public_{}",
            uuid::Uuid::new_v4().simple()
        ));
        let _ = fs::remove_dir_all(&dir);

        ensure_public_dir(&dir).expect("should create public_dir and default index.html");
        let index_path = dir.join("index.html");
        let initial = fs::read_to_string(&index_path).expect("index.html should exist");
        assert!(initial.contains("Under Development"));

        fs::write(&index_path, "<h1>Custom App</h1>").expect("should overwrite in test");
        ensure_public_dir(&dir).expect("second call should succeed");
        let preserved = fs::read_to_string(&index_path).expect("index.html should remain readable");
        assert_eq!(preserved, "<h1>Custom App</h1>");

        let _ = fs::remove_dir_all(&dir);
    }
}
