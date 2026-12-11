use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use tracing::info;

use crate::api::router::create_router;
use crate::core::api_collection::{
    build_all_collections_with_custom_json, build_single_collection_json,
};
use crate::core::app::AppState;
use crate::core::db::{
    create_or_update_collection_table, get_collection_by_name_or_id, is_system_schema_field,
    list_collections, save_collection_metadata, Val,
};
use crate::core::env::{Env, InitDbDriver, InitEnvConfig};
use crate::core::functions::list_functions;
use crate::core::schema::{generate_id, is_safe_identifier, Collection};

#[derive(Parser)]
#[command(
    name = "padiBase",
    author = "padiBase Team",
    version = env!("CARGO_PKG_VERSION"),
    about = "Backend-as-a-Service written in Rust",
    long_about = "High performance BaaS in Rust supporting SQLite, MySQL, MariaDB, and PostgreSQL with Realtime SSE, Dynamic Collections, Auth, and Embedded Admin Dashboard."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Data directory where local SQLite and file storage are stored
    #[arg(short, long, default_value = "./padi_data", global = true)]
    pub dir: PathBuf,

    /// Optional database connection URL (sqlite://..., mysql://..., mariadb://..., postgres://...)
    #[arg(long, env = "DATABASE_URL", global = true)]
    pub db_url: Option<String>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Interactive setup wizard to configure .env, database connection, and admin account
    Init {
        /// Overwrite existing .env file without asking
        #[arg(short, long)]
        force: bool,
    },
    /// Start the padiBase web server
    Serve {
        /// The network interface and port to bind to (defaults to APP_HOST:APP_PORT from .env or 127.0.0.1:8085)
        #[arg(long)]
        http: Option<String>,
    },
    /// Manage admin accounts
    Admin {
        #[command(subcommand)]
        action: AdminCommands,
    },
    /// Manage RBAC user roles
    Role {
        #[command(subcommand)]
        action: RoleCommands,
    },
    /// Export REST Client API Collection (Postman v2.1.0 JSON format compatible with Postman, Insomnia, Thunder Client, Bruno, and VS Code REST Client)
    #[command(name = "api-collection", alias = "export-api-collection")]
    ApiCollection {
        /// Specific collection name to export (e.g. users). If omitted, exports all collections.
        #[arg(short, long)]
        collection: Option<String>,

        /// Destination directory to save generated JSON collection files
        #[arg(short, long, default_value = "./api_collection")]
        output: PathBuf,

        /// Base URL variable value in the collection
        #[arg(long, default_value = "http://127.0.0.1:8085")]
        base_url: String,

        /// Overwrite existing files without asking
        #[arg(short, long)]
        force: bool,
    },
    /// Run local schema migrations from ./padi_migrations/*.json (development mode only)
    Migrate {
        #[command(subcommand)]
        action: Option<MigrateCommands>,

        /// Directory containing migration JSON files
        #[arg(short, long, default_value = "./padi_migrations", global = true)]
        path: PathBuf,

        /// Re-apply already recorded migrations
        #[arg(long)]
        force: bool,
    },
    /// Print padiBase version
    Version,
}

#[derive(Subcommand)]
pub enum MigrateCommands {
    /// Generate a new numbered migration JSON file (e.g. `padiBase migrate make create_posts`)
    Make {
        /// Migration name (e.g. create_posts, add_orders)
        name: String,

        /// Target collection/table name (defaults to name without create_/update_/alter_ prefix)
        #[arg(short, long)]
        table: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum AdminCommands {
    /// Create a new super admin account
    Create {
        /// Admin email address
        email: String,
        /// Admin password
        password: String,
    },
}

#[derive(Subcommand)]
pub enum RoleCommands {
    /// List all active RBAC roles
    List,
    /// Add a new RBAC role (e.g. `padiBase role add manager`)
    Add {
        /// Role name (lowercase letters, digits, underscores, or hyphens)
        name: String,
    },
    /// Remove an RBAC role (e.g. `padiBase role remove manager`)
    Remove {
        /// Role name to remove
        name: String,
    },
}

async fn export_api_collection_cli(
    state: &AppState,
    collection_name: Option<&str>,
    output_dir: &Path,
    base_url: &str,
    force: bool,
) -> Result<()> {
    fs::create_dir_all(output_dir)?;

    println!("\x1b[32m🌾 PadiBase REST Client API Collection Exporter\x1b[0m");
    println!("{}", "=".repeat(60));

    if let Some(col_name) = collection_name {
        let col = get_collection_by_name_or_id(&state.db, col_name)
            .await?
            .ok_or_else(|| anyhow!("Collection '{}' not found in database.", col_name))?;

        let file_path = output_dir.join(format!("{}_collection.json", col.name));
        if file_path.exists() && !force {
            println!(
                "\x1b[33mℹ API Collection for '{}' already exists at {:?}. Skipping (use --force to overwrite).\x1b[0m",
                col.name, file_path
            );
            return Ok(());
        }

        let json_val = build_single_collection_json(&col, base_url);
        let formatted = serde_json::to_string_pretty(&json_val)?;
        fs::write(&file_path, formatted)?;

        println!("\x1b[32m✓ Single Collection exported:\x1b[0m {:?}", file_path);
    } else {
        let cols = list_collections(&state.db).await?;
        let js_functions = list_functions(&state.functions_dir).unwrap_or_default();

        // 1. Export master full collection
        let full_path = output_dir.join("padi_base_api_collection.json");
        if !full_path.exists() || force {
            let full_json = build_all_collections_with_custom_json(&cols, &js_functions, base_url);
            let formatted = serde_json::to_string_pretty(&full_json)?;
            fs::write(&full_path, formatted)?;
            println!("\x1b[32m✓ Full System API Collection saved:\x1b[0m {:?}", full_path);
        } else {
            println!(
                "\x1b[33mℹ Full API Collection already exists at {:?}. Skipping (use --force to overwrite).\x1b[0m",
                full_path
            );
        }

        // 2. Export individual collection files (just like Padi Rust)
        let mut count = 0;
        for col in &cols {
            let single_path = output_dir.join(format!("{}_collection.json", col.name));
            if !single_path.exists() || force {
                let single_json = build_single_collection_json(col, base_url);
                let formatted = serde_json::to_string_pretty(&single_json)?;
                fs::write(&single_path, formatted)?;
                println!("\x1b[32m✓ Collection '{}' saved:\x1b[0m {:?}", col.name, single_path);
                count += 1;
            } else {
                println!(
                    "\x1b[33mℹ Collection '{}' already exists at {:?}. Skipping.\x1b[0m",
                    col.name, single_path
                );
            }
        }

        println!("{}", "=".repeat(60));
        println!(
            "\x1b[32m🎉 Export completed! {} collection file(s) generated in {:?}\x1b[0m",
            count + 1,
            output_dir
        );
        println!(
            "\x1b[36m💡 You can import these files directly into Postman, Insomnia, Thunder Client, Bruno, or VS Code REST Client.\x1b[0m\n"
        );
    }

    Ok(())
}

pub async fn run_cli() -> Result<()> {
    let cli = Cli::parse();
    let data_dir = cli.dir;
    let db_url = cli.db_url;

    match cli.command.unwrap_or(Commands::Serve { http: None }) {
        Commands::Init { force } => {
            let created = run_init_wizard(&data_dir, force)?;
            if created {
                Env::load_with(".env", true);
                if io::stdin().is_terminal()
                    && prompt_yes_no("Test database connection and initialize system tables now?", true)?
                {
                    match AppState::new_with_db_url(&data_dir, db_url.as_deref()).await {
                        Ok(state) => {
                            println!(
                                "\x1b[32m✓ Connected to {} database and initialized system tables.\x1b[0m",
                                state.db.driver_name().to_uppercase()
                            );
                            if !state.has_admins().await.unwrap_or(true) {
                                prompt_create_first_admin(&state).await?;
                            }
                        }
                        Err(e) => {
                            println!("\x1b[31m✗ Could not connect to database: {}\x1b[0m", e);
                            println!(
                                "\x1b[33m💡 Verify your database server/credentials in .env or re-run 'padiBase init --force'.\x1b[0m"
                            );
                        }
                    }
                }
                println!("\n\x1b[32m🎉 Initialization complete! Run 'padiBase serve' to start the server.\x1b[0m");
            }
        }
        Commands::Serve { http } => {
            let env_path = Path::new(".env");
            let mut ran_first_time_init = false;
            if !env_path.exists() {
                if db_url.is_none() && io::stdin().is_terminal() {
                    ran_first_time_init = run_init_wizard(&data_dir, false)?;
                } else {
                    match Env::ensure_default_file(env_path) {
                        Ok(true) => {
                            info!("📝 Created default .env configuration file.");
                        }
                        Ok(false) => {}
                        Err(err) => {
                            tracing::warn!("⚠️  Could not auto-create .env file: {}", err);
                        }
                    }
                }
            }
            if ran_first_time_init {
                Env::load_with(".env", true);
            } else {
                Env::load(".env");
            }

            if Env::is_production() && crate::core::auth::jwt_secret_is_weak() {
                anyhow::bail!(
                    "Refusing to start in production mode with a default or weak JWT_SECRET (< 32 chars). Set a strong JWT_SECRET in your .env or environment."
                );
            }
            if crate::core::auth::jwt_secret_is_weak() {
                tracing::warn!(
                    "⚠️  Using default or short JWT_SECRET. Set a >=32 character JWT_SECRET in .env before deploying to production."
                );
            }
            if Env::is_production() && Env::get_or("CORS_ALLOWED_ORIGINS", "*").trim() == "*" {
                tracing::warn!(
                    "⚠️  CORS_ALLOWED_ORIGINS is '*' in production. Consider restricting it to your frontend origin(s)."
                );
            }

            if Env::is_debug() && !Env::get_or("APP_HOST", "127.0.0.1").starts_with("127.") && Env::get_or("APP_HOST", "127.0.0.1") != "localhost" {
                tracing::warn!(
                    "⚠️  APP_DEBUG is enabled while listening on a public interface: API responses include a SQL profiler block. Set APP_DEBUG=false (or APP_ENV=production)."
                );
            }

            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            if ran_first_time_init && io::stdin().is_terminal() && !state.has_admins().await.unwrap_or(true) {
                prompt_create_first_admin(&state).await?;
            }
            if let Err(e) = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await {
                tracing::warn!("⚠️  Could not sync AI context in padi_functions: {}", e);
            }
            let db_driver = state.db.driver_name();
            let app_env = Env::get_or("APP_ENV", "development");
            let app_debug = Env::is_debug();
            let resp_fmt = Env::get_or("RESPONSE_FORMAT", "full");
            // Start background cron scheduler daemon
            crate::core::cron::start_cron_scheduler(state.db.clone());
            let app = create_router(state);

            let bind_str = http.unwrap_or_else(|| {
                let host = Env::get_or("APP_HOST", "127.0.0.1");
                let port = Env::get_or("APP_PORT", "8085");
                format!("{}:{}", host, port)
            });

            let addr: SocketAddr = bind_str.parse()?;
            info!(
                "🌾 padiBase running at http://{} [env: {}, debug: {}, db: {}, format: {}]",
                addr, app_env, app_debug, db_driver, resp_fmt
            );
            info!("👉 Admin Dashboard available at http://{}/_padibase/", addr);
            info!("👉 REST API endpoints available at http://{}/api/", addr);

            use axum::serve::ListenerExt;
            let listener = tokio::net::TcpListener::bind(addr)
                .await?
                .tap_io(|tcp_stream| {
                    let _ = tcp_stream.set_nodelay(true);
                });
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .with_graceful_shutdown(async {
                match tokio::signal::ctrl_c().await {
                    Ok(()) => {
                        info!("🛑 Shutdown signal (Ctrl+C) received, draining active requests...");
                    }
                    Err(err) => {
                        tracing::warn!(
                            "Ctrl+C signal listener unavailable ({}); keeping server alive in background mode.",
                            err
                        );
                        std::future::pending::<()>().await;
                    }
                }
            })
            .await?;
        }
        Commands::Admin { action } => match action {
            AdminCommands::Create { email, password } => {
                Env::load(".env");
                let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
                if let Err(e) = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await {
                    tracing::warn!("⚠️  Could not sync AI context in .agents/: {}", e);
                }
                state.create_admin(&email, &password).await?;
                println!("Successfully created admin account: {}", email);
            }
        },
        Commands::Role { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            handle_role_cli(&state, action).await?;
        }
        Commands::ApiCollection {
            collection,
            output,
            base_url,
            force,
        } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            if let Err(e) = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await {
                tracing::warn!("⚠️  Could not sync AI context in padi_functions: {}", e);
            }
            export_api_collection_cli(&state, collection.as_deref(), &output, &base_url, force).await?;
        }
        Commands::Version => {
            println!("padiBase v{}", env!("CARGO_PKG_VERSION"));
        }
        Commands::Migrate {
            action,
            path,
            force,
        } => {
            Env::load(".env");
            if !Env::is_development() {
                let current_env = Env::get_or("APP_ENV", "production");
                anyhow::bail!(
                    "Refusing to run 'padiBase migrate': migrations are strictly disabled outside development mode (APP_ENV='{}'). Set APP_ENV=development to run migrations.",
                    current_env
                );
            }
            match action {
                Some(MigrateCommands::Make { name, table }) => {
                    make_migration_file_cli(&path, &name, table.as_deref())?;
                }
                None => {
                    let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
                    run_migrations_cli(&state, &path, force).await?;
                }
            }
        }
    }

    Ok(())
}

fn make_migration_file_cli(
    migrations_dir: &Path,
    raw_name: &str,
    table_override: Option<&str>,
) -> Result<()> {
    fs::create_dir_all(migrations_dir)?;

    let clean_name: String = raw_name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    let clean_name = clean_name.trim_matches('_').to_string();
    if clean_name.is_empty() {
        anyhow::bail!("Migration name cannot be empty.");
    }

    let derived_table = table_override
        .map(|t| t.trim().to_lowercase())
        .unwrap_or_else(|| {
            clean_name
                .strip_prefix("create_")
                .or_else(|| clean_name.strip_prefix("update_"))
                .or_else(|| clean_name.strip_prefix("alter_"))
                .or_else(|| clean_name.strip_prefix("add_"))
                .unwrap_or(&clean_name)
                .to_string()
        });
    if !is_safe_identifier(&derived_table) {
        anyhow::bail!("Invalid derived table name '{}'. Use --table <valid_name>.", derived_table);
    }

    let mut max_num: u32 = 0;
    for entry in fs::read_dir(migrations_dir)? {
        if let Ok(ent) = entry {
            if let Some(fname) = ent.file_name().to_str() {
                if let Some((prefix, _)) = fname.split_once('_') {
                    if let Ok(n) = prefix.parse::<u32>() {
                        max_num = max_num.max(n);
                    }
                }
            }
        }
    }

    let filename = format!("{:03}_{}.json", max_num + 1, clean_name);
    let file_path = migrations_dir.join(&filename);
    if file_path.exists() {
        anyhow::bail!("Migration file {:?} already exists.", file_path);
    }

    let template = serde_json::json!({
        "name": derived_table,
        "type": "base",
        "realtime": true,
        "blameable": true,
        "listRule": "public",
        "viewRule": "public",
        "createRule": "@request.auth.id != \"\"",
        "updateRule": "@request.auth.id != \"\"",
        "deleteRule": "@request.auth.id != \"\"",
        "schema": [
            { "name": "title", "type": "text", "required": true }
        ]
    });
    fs::write(&file_path, serde_json::to_string_pretty(&template)?)?;
    println!("✓ Created migration: {:?}", file_path);
    println!("👉 Edit the schema in {:?}, then run: padiBase migrate", file_path);
    Ok(())
}

async fn run_migrations_cli(state: &AppState, migrations_dir: &Path, force: bool) -> Result<()> {
    if !migrations_dir.exists() {
        fs::create_dir_all(migrations_dir)?;
        println!(
            "📁 Created migrations directory at {:?}. Add *.json schema files and re-run `padiBase migrate`.",
            migrations_dir
        );
        return Ok(());
    }

    state
        .db
        .execute(
            r#"
            CREATE TABLE IF NOT EXISTS `_migrations` (
                `name` VARCHAR(255) PRIMARY KEY,
                `applied_at` VARCHAR(64) NOT NULL
            );
            "#,
            &[],
        )
        .await?;

    let mut files: Vec<PathBuf> = fs::read_dir(migrations_dir)?
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case("json"))
                    .unwrap_or(false)
        })
        .collect();
    files.sort();

    if files.is_empty() {
        println!("ℹ No .json migration files found in {:?}.", migrations_dir);
        return Ok(());
    }

    let mut applied_count = 0usize;
    for file_path in files {
        let fname = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.json")
            .to_string();

        if !force {
            let existing_mig = state
                .db
                .fetch_optional(
                    "SELECT `name` FROM `_migrations` WHERE `name` = ?",
                    &[Val::from(fname.clone())],
                )
                .await?;
            if existing_mig.is_some() {
                continue;
            }
        }

        let raw = fs::read_to_string(&file_path)?;
        let json_val: serde_json::Value = serde_json::from_str(&raw)
            .map_err(|e| anyhow!("Invalid JSON in migration '{}': {}", fname, e))?;

        let collections: Vec<Collection> = if json_val.is_array() {
            serde_json::from_value(json_val)?
        } else if let Some(arr) = json_val.get("collections") {
            serde_json::from_value(arr.clone())?
        } else {
            vec![serde_json::from_value(json_val)?]
        };

        for mut col in collections {
            col.name = col.name.trim().to_lowercase();
            if col.name.is_empty() || col.name.len() > 64 || !is_safe_identifier(&col.name) {
                anyhow::bail!(
                    "Invalid collection name '{}' in migration '{}'.",
                    col.name,
                    fname
                );
            }
            for f in &col.schema {
                if f.name.len() > 64 || !is_safe_identifier(&f.name) {
                    anyhow::bail!(
                        "Invalid field name '{}' in collection '{}' (migration '{}').",
                        f.name,
                        col.name,
                        fname
                    );
                }
            }
            col.schema.retain(|f| !is_system_schema_field(&f.name));

            let now = chrono::Utc::now().to_rfc3339();
            if let Some(existing_col) = get_collection_by_name_or_id(&state.db, &col.name).await? {
                col.id = existing_col.id;
                col.created = existing_col.created;
                col.updated = now;
            } else {
                if col.id.is_empty() {
                    col.id = generate_id();
                }
                col.created = now.clone();
                col.updated = now;
                if col.list_rule.is_none() {
                    col.list_rule = Some("public".to_string());
                }
                if col.view_rule.is_none() {
                    col.view_rule = Some("public".to_string());
                }
                if col.create_rule.is_none() {
                    col.create_rule = Some("@request.auth.id != \"\"".to_string());
                }
                if col.update_rule.is_none() {
                    col.update_rule = Some("@request.auth.id != \"\"".to_string());
                }
                if col.delete_rule.is_none() {
                    col.delete_rule = Some("@request.auth.id != \"\"".to_string());
                }
            }

            create_or_update_collection_table(&state.db, &col).await?;
            save_collection_metadata(&state.db, &col).await?;
            println!("  ✓ Synced table '{}'", col.name);
        }

        let now = chrono::Utc::now().to_rfc3339();
        state
            .db
            .execute(
                "DELETE FROM `_migrations` WHERE `name` = ?",
                &[Val::from(fname.clone())],
            )
            .await?;
        state
            .db
            .execute(
                "INSERT INTO `_migrations` (`name`, `applied_at`) VALUES (?, ?)",
                &[Val::from(fname.clone()), Val::from(now)],
            )
            .await?;
        println!("✓ Applied migration: {}", fname);
        applied_count += 1;
    }

    if applied_count > 0 {
        if let Err(e) = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await {
            tracing::warn!("⚠️  Could not sync AI context in .agents/: {}", e);
        } else {
            println!("🤖 Synced AI context (.agents/ & padi_functions/padibase.d.ts)");
        }
    } else {
        println!("✓ All migrations are already up to date.");
    }

    Ok(())
}

async fn handle_role_cli(state: &AppState, action: RoleCommands) -> Result<()> {
    match action {
        RoleCommands::List => {
            let roles = crate::core::db::get_available_roles(&state.db).await;
            println!("Active RBAC roles: {}", roles.join(", "));
        }
        RoleCommands::Add { name } => {
            let clean = name.trim().to_lowercase();
            if clean.is_empty() || clean.len() > 64 || !is_safe_identifier(&clean) {
                anyhow::bail!(
                    "Invalid role name '{}'. Use lowercase letters, digits, '_' or '-' (max 64 chars).",
                    name
                );
            }

            let mut roles = crate::core::db::get_available_roles(&state.db).await;
            if roles.iter().any(|r| r.eq_ignore_ascii_case(&clean)) {
                println!("ℹ Role '{}' already exists. Active roles: {}", clean, roles.join(", "));
                return Ok(());
            }

            roles.push(clean.clone());
            crate::core::db::save_system_settings(
                &state.db,
                serde_json::json!({ "roles": roles }),
            )
            .await?;

            if let Err(e) = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await {
                tracing::warn!("⚠️  Could not sync AI context in .agents/: {}", e);
            }
            println!("\x1b[32m✓ Added role '{}'.\x1b[0m Active roles: {}", clean, roles.join(", "));
        }
        RoleCommands::Remove { name } => {
            let clean = name.trim().to_lowercase();
            if clean == "admin" {
                anyhow::bail!("Cannot remove built-in 'admin' role.");
            }

            let mut roles = crate::core::db::get_available_roles(&state.db).await;
            let before = roles.len();
            roles.retain(|r| !r.eq_ignore_ascii_case(&clean));
            if roles.len() == before {
                println!("ℹ Role '{}' was not found. Active roles: {}", clean, roles.join(", "));
                return Ok(());
            }

            crate::core::db::save_system_settings(
                &state.db,
                serde_json::json!({ "roles": roles }),
            )
            .await?;

            if let Err(e) = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await {
                tracing::warn!("⚠️  Could not sync AI context in .agents/: {}", e);
            }
            println!("\x1b[32m✓ Removed role '{}'.\x1b[0m Active roles: {}", clean, roles.join(", "));
        }
    }
    Ok(())
}

fn prompt_line(label: &str, default: Option<&str>) -> Result<String> {
    match default {
        Some(d) if !d.is_empty() => print!("{} [{}]: ", label, d),
        Some(_) => print!("{} [empty]: ", label),
        None => print!("{}: ", label),
    }
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let trimmed = input.trim();
    if trimmed.is_empty() {
        Ok(default.unwrap_or("").to_string())
    } else {
        Ok(trimmed.to_string())
    }
}

fn prompt_yes_no(label: &str, default_yes: bool) -> Result<bool> {
    let hint = if default_yes { "Y/n" } else { "y/N" };
    loop {
        print!("{} ({}): ", label, hint);
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let trimmed = input.trim().to_ascii_lowercase();
        if trimmed.is_empty() {
            return Ok(default_yes);
        }
        match trimmed.as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => println!("  Please enter 'y' or 'n'."),
        }
    }
}

fn prompt_db_driver() -> Result<InitDbDriver> {
    println!("\nSelect Database Driver:");
    println!("  [1] SQLite (Default - local file, zero setup)");
    println!("  [2] MySQL");
    println!("  [3] MariaDB");
    println!("  [4] PostgreSQL");

    loop {
        let choice = prompt_line("Choose database [1-4]", Some("1"))?;
        match choice.to_ascii_lowercase().as_str() {
            "1" | "sqlite" => return Ok(InitDbDriver::Sqlite),
            "2" | "mysql" => return Ok(InitDbDriver::MySql),
            "3" | "mariadb" => return Ok(InitDbDriver::MariaDb),
            "4" | "postgres" | "postgresql" | "pgsql" => return Ok(InitDbDriver::Postgres),
            _ => println!("  Invalid choice '{}'. Enter 1, 2, 3, or 4.", choice),
        }
    }
}

fn run_init_wizard(data_dir: &Path, force: bool) -> Result<bool> {
    let env_path = Path::new(".env");

    println!("\n\x1b[32m🌾 PadiBase Initialization Wizard (padi init)\x1b[0m");
    println!("{}", "=".repeat(60));

    if env_path.exists() && !force {
        if !io::stdin().is_terminal() {
            println!("ℹ .env already exists. Use --force to overwrite.");
            return Ok(false);
        }
        if !prompt_yes_no(".env already exists. Overwrite it?", false)? {
            println!("Initialization cancelled. Existing .env was kept.");
            return Ok(false);
        }
    } else if !env_path.exists() {
        println!("No .env configuration found. Let's configure your environment!\n");
    }

    let app_name = prompt_line("App Name", Some("PadiBase Studio"))?;
    let app_env = loop {
        let val = prompt_line("App Environment (development/production)", Some("development"))?;
        let lower = val.to_ascii_lowercase();
        if matches!(lower.as_str(), "development" | "dev" | "local" | "production" | "prod") {
            break lower;
        }
        println!("  Please enter 'development' or 'production'.");
    };
    let app_debug = !matches!(app_env.as_str(), "production" | "prod");
    let app_host = prompt_line("Server Host", Some("127.0.0.1"))?;
    let app_port = prompt_line("Server Port", Some("8085"))?;

    let db_driver = prompt_db_driver()?;

    let mut cfg = InitEnvConfig {
        app_name,
        app_env,
        app_debug,
        app_host,
        app_port,
        db_driver,
        ..InitEnvConfig::default()
    };

    match db_driver {
        InitDbDriver::Sqlite => {
            let default_db = data_dir.join("data.db").to_string_lossy().replace('\\', "/");
            cfg.db_database = prompt_line("SQLite Database Path", Some(&default_db))?;
        }
        InitDbDriver::MySql | InitDbDriver::MariaDb => {
            cfg.db_host = prompt_line("Database Host", Some("127.0.0.1"))?;
            cfg.db_port = prompt_line("Database Port", Some("3306"))?;
            cfg.db_database = prompt_line("Database Name", Some("db_padi"))?;
            cfg.db_username = prompt_line("Database Username", Some("root"))?;
            cfg.db_password = prompt_line("Database Password", Some(""))?;
        }
        InitDbDriver::Postgres => {
            cfg.db_host = prompt_line("Database Host", Some("127.0.0.1"))?;
            cfg.db_port = prompt_line("Database Port", Some("5432"))?;
            cfg.db_database = prompt_line("Database Name", Some("db_padi"))?;
            cfg.db_username = prompt_line("Database Username", Some("postgres"))?;
            cfg.db_password = prompt_line("Database Password", Some("postgres"))?;
        }
    }

    Env::write_configured_file(env_path, &cfg, true)?;
    println!("\n\x1b[32m✓ Created .env configuration file.\x1b[0m");
    Ok(true)
}

async fn prompt_create_first_admin(state: &AppState) -> Result<()> {
    if !prompt_yes_no("\nNo admin account found. Create a Super Admin account now?", true)? {
        return Ok(());
    }

    let email = loop {
        let val = prompt_line("Admin Email", Some("admin@padibase.local"))?;
        if val.contains('@') && !val.trim().is_empty() {
            break val;
        }
        println!("  Please enter a valid email address.");
    };

    let password = loop {
        let val = prompt_line("Admin Password (min 8 chars)", None)?;
        if val.len() >= 8 {
            break val;
        }
        println!("  Password must be at least 8 characters.");
    };

    state.create_admin(&email, &password).await?;
    println!("\x1b[32m✓ Super Admin account '{}' created successfully.\x1b[0m", email);
    Ok(())
}
