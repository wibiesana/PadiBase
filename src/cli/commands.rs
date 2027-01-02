use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use tracing::info;

use crate::api::router::create_router;
use crate::core::api_collection::{
    build_all_collections_with_options, build_insomnia_v4_with_options,
    build_postman_environment_json, build_single_collection_json,
};
use crate::core::app::AppState;
use crate::core::db::{
    apply_custom_indexes, create_or_update_collection_table, get_collection_by_name_or_id,
    is_system_schema_field, list_collections, save_collection_metadata, Val,
};
use crate::core::env::{Env, InitDbDriver, InitEnvConfig};
use crate::core::functions::list_functions;
use crate::core::schema::{generate_id, is_safe_identifier, Collection};

#[derive(Parser)]
#[command(
    name = "padibase",
    author = "padiBase Team",
    version = env!("PADIBASE_VERSION"),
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
    /// Start the padibase web server
    Serve {
        /// The network interface and port to bind to (defaults to APP_HOST:APP_PORT from .env or 127.0.0.1:8085)
        #[arg(long)]
        http: Option<String>,
    },
    /// Refresh the running server's in-memory schema, settings, cron, and JS function caches without restarting
    Refresh {
        /// Base URL of the running padibase server (defaults to http://APP_HOST:APP_PORT from .env)
        #[arg(long)]
        url: Option<String>,

        /// Optional admin JWT token (if omitted, signs a short-lived token using local DB + JWT_SECRET)
        #[arg(long, env = "PADIBASE_ADMIN_TOKEN")]
        token: Option<String>,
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
    /// Configure API Resource & Embedded Relations mode for a table (disabled, all, or custom)
    Resource {
        #[command(subcommand)]
        action: ResourceCommands,
    },
    /// Manage scheduled background cron jobs
    Cron {
        #[command(subcommand)]
        action: CronCommands,
    },
    /// Inspect storage buckets and read stored files
    Storage {
        #[command(subcommand)]
        action: StorageCommands,
    },
    /// Generate mock/seed data for tables (development mode only)
    #[command(name = "seed", alias = "mock")]
    Seed {
        /// Target table/collection name (if omitted, seeds all non-system collections)
        table: Option<String>,

        /// Number of mock records to generate per table
        #[arg(short, long, default_value = "10")]
        count: usize,

        /// Delete existing records in target table(s) before seeding
        #[arg(long)]
        fresh: bool,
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

        /// Include Admin Gateway & Tables Schema Management folders (excluded by default)
        #[arg(long, default_value_t = false)]
        include_admin: bool,
    },
    /// Run local schema migrations from ./migrations/*.json (development mode only)
    Migrate {
        #[command(subcommand)]
        action: Option<MigrateCommands>,

        /// Directory containing migration JSON files
        #[arg(short, long, default_value = "./migrations", global = true)]
        path: PathBuf,

        /// Re-apply already recorded migrations
        #[arg(long)]
        force: bool,
    },
    /// Check for updates on GitHub (wibiesana/PadiBase), back up current binary, and install the latest release
    Update {
        /// Only check if a newer version is available without downloading or replacing
        #[arg(long)]
        check: bool,

        /// Force re-download and replace even if already on the latest version
        #[arg(short, long)]
        force: bool,
    },
    /// Manage Realtime SSE streaming (`on` / `off` per table or `--all`, and `status`)
    Realtime {
        #[command(subcommand)]
        action: RealtimeCommands,
    },
    /// Manage tables, schema sync, indexes, access rules, rename, and delete
    Table {
        #[command(subcommand)]
        action: TableCommands,
    },
    /// CRUD operations on records inside any table
    Record {
        #[command(subcommand)]
        action: RecordCommands,
    },
    /// Manage database & storage backups (calls running server or uses local admin JWT)
    Backup {
        #[command(subcommand)]
        action: BackupCommands,
    },
    /// Execute a raw SQL query or statement against the configured database
    Sql {
        /// SQL statement to run (e.g. `SELECT * FROM users LIMIT 10`)
        query: String,
        /// Execute as write/DDL statement instead of SELECT query
        #[arg(long, default_value_t = false)]
        execute: bool,
    },
    /// Manage and test server-side JS functions (`./padi_functions/*.js`)
    #[command(alias = "function")]
    Fn {
        #[command(subcommand)]
        action: FnCommands,
    },
    /// Inspect or update system settings (`appName`, `appUrl`, etc.)
    Settings {
        #[command(subcommand)]
        action: SettingsCommands,
    },
    /// Manage Blameable Behaviour (`created_by` / `updated_by`) per table or `--all`
    Blameable {
        #[command(subcommand)]
        action: BlameableCommands,
    },
    /// Inspect and modify Auth Methods settings for auth tables (development mode only)
    Auth {
        #[command(subcommand)]
        action: AuthCommands,
    },
    /// Inspect, customize, and reset email templates (development mode only)
    Email {
        #[command(subcommand)]
        action: EmailCommands,
    },
    /// Print padibase version
    Version,
}

#[derive(Subcommand)]
pub enum EmailCommands {
    /// Show all email templates status or full content for a specific template
    Show {
        /// Template key: welcome | verification | otp | forgot_password | password_changed | admin_created
        template: Option<String>,
    },
    /// Set custom subject and/or HTML body for an email template
    Set {
        /// Template key: welcome | verification | otp | forgot_password | password_changed | admin_created
        template: String,

        /// Custom email subject line
        #[arg(long)]
        subject: Option<String>,

        /// Custom HTML body string
        #[arg(long, conflicts_with = "body_file")]
        body: Option<String>,

        /// Path to a file containing the custom HTML body
        #[arg(long = "body-file", conflicts_with = "body")]
        body_file: Option<String>,
    },
    /// Reset an email template (or 'all') back to its built-in default
    Reset {
        /// Template key (welcome | verification | otp | forgot_password | password_changed | admin_created | all)
        template: String,
    },
}

#[derive(Subcommand)]
pub enum AuthCommands {
    /// Show current authOptions configuration for an auth table
    Show {
        /// Target auth table name (default: users)
        #[arg(short, long, default_value = "users")]
        table: String,

        /// Show unmasked OAuth2 clientSecret values
        #[arg(long)]
        reveal_secrets: bool,
    },
    /// Enable or disable public user registration (`POST .../register`)
    Register {
        /// Target auth table name (default: users)
        #[arg(short, long, default_value = "users")]
        table: String,

        /// Allow public registration
        #[arg(long, conflicts_with = "disable")]
        enable: bool,

        /// Close public registration (admin only)
        #[arg(long, conflicts_with = "enable")]
        disable: bool,

        /// Require email verification before sign-in after registration (true/false)
        #[arg(long = "require-verification")]
        require_verification: Option<bool>,
    },
    /// Configure Identity/Password login options
    Password {
        /// Target auth table name (default: users)
        #[arg(short, long, default_value = "users")]
        table: String,

        /// Enable Identity/Password login
        #[arg(long, conflicts_with = "disable")]
        enable: bool,

        /// Disable Identity/Password login
        #[arg(long, conflicts_with = "enable")]
        disable: bool,

        /// Comma-separated allowed identity fields (e.g. email,username)
        #[arg(long, value_delimiter = ',')]
        identity_fields: Option<Vec<String>>,
    },
    /// Configure Email One-Time Password (OTP) login options
    Otp {
        /// Target auth table name (default: users)
        #[arg(short, long, default_value = "users")]
        table: String,

        /// Enable Email OTP login
        #[arg(long, conflicts_with = "disable")]
        enable: bool,

        /// Disable Email OTP login
        #[arg(long, conflicts_with = "enable")]
        disable: bool,

        /// OTP expiration duration in seconds (30..=3600)
        #[arg(long)]
        duration: Option<u64>,

        /// Generated OTP code length (4..=8 digits)
        #[arg(long)]
        length: Option<usize>,
    },
    /// Configure Google Authenticator / TOTP options
    Totp {
        /// Target auth table name (default: users)
        #[arg(short, long, default_value = "users")]
        table: String,

        /// Enable Authenticator App (TOTP)
        #[arg(long, conflicts_with = "disable")]
        enable: bool,

        /// Disable Authenticator App (TOTP)
        #[arg(long, conflicts_with = "enable")]
        disable: bool,

        /// Issuer label displayed inside authenticator apps (e.g. PadiBase)
        #[arg(long)]
        issuer: Option<String>,
    },
    /// Configure Multi-Factor Authentication (MFA / 2FA) options
    Mfa {
        /// Target auth table name (default: users)
        #[arg(short, long, default_value = "users")]
        table: String,

        /// Enable MFA (requires at least 2 distinct enabled auth methods)
        #[arg(long, conflicts_with = "disable")]
        enable: bool,

        /// Disable MFA
        #[arg(long, conflicts_with = "enable")]
        disable: bool,

        /// MFA session duration in seconds (60..=7200)
        #[arg(long)]
        duration: Option<u64>,

        /// Skip MFA challenge for standalone OAuth2 logins (true/false)
        #[arg(long = "skip-for-oauth2")]
        skip_for_oauth2: Option<bool>,
    },
    /// Configure session policy for an auth table (`multi`, `single`, or `single_per_device`)
    Session {
        /// Target auth table name (default: users)
        #[arg(short, long, default_value = "users")]
        table: String,

        /// Session mode: multi | single | single_per_device
        #[arg(long)]
        mode: String,
    },
    /// Enable or disable OAuth2 login for an auth table
    Oauth2 {
        /// Target auth table name (default: users)
        #[arg(short, long, default_value = "users")]
        table: String,

        /// Enable OAuth2 login
        #[arg(long, conflicts_with = "disable")]
        enable: bool,

        /// Disable OAuth2 login
        #[arg(long, conflicts_with = "enable")]
        disable: bool,
    },
    /// Add or update an OAuth2 provider (e.g. google, github, discord, oidc)
    Oauth2Set {
        /// Provider key/slug (e.g. google, github, discord, apple, microsoft, oidc)
        provider: String,

        /// Target auth table name (default: users)
        #[arg(short, long, default_value = "users")]
        table: String,

        /// Display name shown to users
        #[arg(long)]
        display_name: Option<String>,

        /// OAuth2 Client ID
        #[arg(long)]
        client_id: Option<String>,

        /// OAuth2 Client Secret
        #[arg(long)]
        client_secret: Option<String>,

        /// OAuth2 Authorization URL (optional for built-in presets)
        #[arg(long)]
        auth_url: Option<String>,

        /// OAuth2 Token URL (optional for built-in presets)
        #[arg(long)]
        token_url: Option<String>,

        /// OAuth2 User Profile API URL (optional for built-in presets)
        #[arg(long)]
        user_api_url: Option<String>,

        /// Space-separated OAuth2 scopes (optional for built-in presets)
        #[arg(long)]
        scopes: Option<String>,

        /// Enable or disable PKCE (true/false)
        #[arg(long)]
        pkce: Option<bool>,
    },
    /// Remove an OAuth2 provider from an auth table
    Oauth2Remove {
        /// Provider key/slug to remove (e.g. google, github)
        provider: String,

        /// Target auth table name (default: users)
        #[arg(short, long, default_value = "users")]
        table: String,
    },
}

#[derive(Subcommand)]
pub enum MigrateCommands {
    /// Generate a new numbered migration JSON file (e.g. `padibase migrate make create_posts`)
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
    /// List all super admin accounts and their 2FA status
    List,
    /// Delete a super admin account by ID or email
    Delete {
        /// Admin ID or email address
        target: String,
    },
    /// Change a super admin account password (revokes active sessions)
    Passwd {
        /// Admin email address
        email: String,
        /// New password (minimum 8 characters)
        password: String,
    },
    /// Inspect or disable Google Authenticator 2FA for an admin (recovery helper)
    #[command(name = "2fa")]
    TwoFa {
        /// Action: `status` or `disable`
        action: String,
        /// Admin email address or ID
        target: String,
    },
}

#[derive(Subcommand)]
pub enum RoleCommands {
    /// List all active RBAC roles
    List,
    /// Add a new RBAC role (e.g. `padibase role add manager`)
    Add {
        /// Role name (lowercase letters, digits, underscores, or hyphens)
        name: String,
    },
    /// Remove an RBAC role (e.g. `padibase role remove manager`)
    Remove {
        /// Role name to remove
        name: String,
    },
}

#[derive(Subcommand)]
pub enum ResourceCommands {
    /// Show current Resource & Embedded Relations settings for a table
    #[command(alias = "show")]
    Get {
        /// Table/collection name
        table: String,
    },
    /// Set Resource & Embedded Relations mode for a table (`disabled`, `all`, or `custom`)
    Set {
        /// Table/collection name
        table: String,
        /// Relation loading mode: disabled | all | custom
        #[arg(short, long)]
        mode: String,
        /// Exposed table columns (comma-separated, e.g. "id,name,email", or "*" for all)
        #[arg(short, long)]
        fields: Option<String>,
        /// Custom relations to embed when --mode custom (comma-separated, e.g. "user,branch")
        #[arg(short, long)]
        relations: Option<String>,
        /// Custom relation sub-fields when --mode custom (e.g. "user:id,name;branch:id,code,name")
        #[arg(long)]
        relation_fields: Option<String>,
        /// Hide raw foreign-key columns (e.g. berth_id) when their embedded relation object (e.g. berth) is active
        #[arg(long)]
        hide_fk: Option<bool>,
    },
}

#[derive(Subcommand)]
pub enum CronCommands {
    /// List all configured cron jobs
    List,
    /// Add a new cron job (e.g. `padibase cron add "Cleanup" -s "@daily" -t sql --sql "DELETE FROM ..."`)
    Add {
        /// Cron job name
        name: String,
        /// Cron schedule expression or alias ("0 * * * *", "@hourly", "@daily", "@every 5m")
        #[arg(short, long)]
        schedule: String,
        /// Job type: sql, http, or function
        #[arg(short = 't', long = "type", default_value = "sql")]
        job_type: String,
        /// SQL query to execute (when --type sql)
        #[arg(long)]
        sql: Option<String>,
        /// Target URL (when --type http)
        #[arg(long)]
        url: Option<String>,
        /// HTTP method (when --type http)
        #[arg(long, default_value = "GET")]
        method: String,
        /// HTTP JSON body (when --type http)
        #[arg(long)]
        body: Option<String>,
        /// JS function filename in padi_functions/ (when --type function)
        #[arg(long)]
        function: Option<String>,
        /// JSON payload string for JS function (when --type function)
        #[arg(long)]
        payload: Option<String>,
        /// Create the job disabled initially
        #[arg(long)]
        disabled: bool,
    },
    /// Run a cron job immediately by ID or name
    Run {
        /// Cron job ID or exact name
        id_or_name: String,
    },
    /// Remove a cron job by ID or name
    Remove {
        /// Cron job ID or exact name
        id_or_name: String,
    },
    /// Enable a cron job by ID or name
    Enable {
        /// Cron job ID or exact name
        id_or_name: String,
    },
    /// Disable a cron job by ID or name
    Disable {
        /// Cron job ID or exact name
        id_or_name: String,
    },
}

#[derive(Subcommand)]
pub enum StorageCommands {
    /// List storage buckets or files inside a bucket/table
    #[command(alias = "ls")]
    List {
        /// Optional bucket or table name to inspect
        bucket: Option<String>,
    },
    /// Read a stored file's contents (e.g. `padibase storage read avatars/logo.txt` or `posts/rec123/note.md`)
    #[command(alias = "cat")]
    Read {
        /// Storage path (`bucket/filename` or `table/record_id/filename`)
        target: String,
        /// Limit output to first N lines (for text files)
        #[arg(short = 'n', long)]
        lines: Option<usize>,
    },
    /// Show storage driver, directory/bucket, and usage summary
    Info,
    /// Create a storage bucket (local or S3)
    #[command(name = "bucket-create")]
    BucketCreate {
        /// Bucket name (lowercase alphanumeric, dashes, underscores)
        name: String,
    },
    /// Delete a storage bucket and its contents (local or S3)
    #[command(name = "bucket-delete")]
    BucketDelete {
        /// Bucket name
        name: String,
    },
    /// Delete a stored file (`bucket/path`) via running server
    Delete {
        /// Storage path (`bucket/filename` or `bucket/folder/filename`)
        target: String,
    },
}

async fn export_api_collection_cli(
    state: &AppState,
    collection_name: Option<&str>,
    output_dir: &Path,
    base_url: &str,
    force: bool,
    include_admin: bool,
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
            let full_json = build_all_collections_with_options(&cols, &js_functions, base_url, include_admin);
            let formatted = serde_json::to_string_pretty(&full_json)?;
            fs::write(&full_path, formatted)?;
            println!("\x1b[32m✓ Full System API Collection saved:\x1b[0m {:?}", full_path);
        } else {
            println!(
                "\x1b[33mℹ Full API Collection already exists at {:?}. Skipping (use --force to overwrite).\x1b[0m",
                full_path
            );
        }

        // 1b. Export Postman Environment JSON
        let env_path = output_dir.join("padi_base_environment.json");
        if !env_path.exists() || force {
            let env_json = build_postman_environment_json(&cols, &js_functions, base_url, include_admin);
            let formatted = serde_json::to_string_pretty(&env_json)?;
            fs::write(&env_path, formatted)?;
            println!("\x1b[32m✓ Postman Environment saved:\x1b[0m {:?}", env_path);
        }

        // 1c. Export Insomnia v4 Workspace (includes Base Environment & Development sub-environment)
        let insomnia_path = output_dir.join("padi_base_api_collection_insomnia.json");
        if !insomnia_path.exists() || force {
            let insomnia_json = build_insomnia_v4_with_options(&cols, &js_functions, base_url, include_admin);
            let formatted = serde_json::to_string_pretty(&insomnia_json)?;
            fs::write(&insomnia_path, formatted)?;
            println!("\x1b[32m✓ Insomnia v4 Workspace saved:\x1b[0m {:?}", insomnia_path);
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
                                "\x1b[33m💡 Verify your database server/credentials in .env or re-run 'padibase init --force'.\x1b[0m"
                            );
                        }
                    }
                }
                println!("\n\x1b[32m🎉 Initialization complete! Run 'padibase serve' to start the server.\x1b[0m");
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
            let public_dir_display = state.public_dir.to_string_lossy().to_string();
            // Start background cron scheduler daemon
            crate::core::cron::start_cron_scheduler(state.db.clone());
            let db_for_shutdown = state.db.clone();
            let app = create_router(state);

            let bind_str = http.unwrap_or_else(|| {
                let host = Env::get_or("APP_HOST", "127.0.0.1");
                let port = Env::get_or("APP_PORT", "8085");
                format!("{}:{}", host, port)
            });

            let addr: SocketAddr = bind_str.parse()?;
            info!(
                "🌾 padibase v{} running at http://{} [env: {}, debug: {}, db: {}, format: {}, public: {}]",
                env!("PADIBASE_VERSION"),
                addr,
                app_env,
                app_debug,
                db_driver,
                resp_fmt,
                if Env::padi_public_enabled() { "on" } else { "off" }
            );
            info!("👉 Admin Dashboard available at http://{}/_padibase/", addr);
            info!("👉 REST API endpoints available at http://{}/api/", addr);
            if Env::padi_public_enabled() {
                info!(
                    "👉 Public site available at http://{}/ (dir: {})",
                    addr, public_dir_display
                );
            }

            let prewarm_raw = Env::get_or("SCHEMA_PREWARM", "true");
            let prewarm_enabled = !matches!(prewarm_raw.trim().to_ascii_lowercase().as_str(), "false" | "0" | "no" | "off");
            if prewarm_enabled {
                let warm_db = db_for_shutdown.clone();
                tokio::spawn(async move {
                    crate::core::db::prewarm_schema_cache(&warm_db).await;
                });
            }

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
                let ctrl_c = async {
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
                };

                #[cfg(unix)]
                let terminate = async {
                    match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
                        Ok(mut sig) => {
                            sig.recv().await;
                            info!("🛑 Shutdown signal (SIGTERM) received, draining active requests...");
                        }
                        Err(_) => {
                            std::future::pending::<()>().await;
                        }
                    }
                };

                #[cfg(not(unix))]
                let terminate = std::future::pending::<()>();

                tokio::select! {
                    _ = ctrl_c => {},
                    _ = terminate => {},
                }
            })
            .await?;

            if db_for_shutdown.is_sqlite() {
                let _ = db_for_shutdown
                    .execute("PRAGMA wal_checkpoint(TRUNCATE);", &[])
                    .await;
            }
        }
        Commands::Admin { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_admin_cli(&state, action)).await?;
        }
        Commands::Table { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_table_cli(&state, action)).await?;
        }
        Commands::Record { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_record_cli(&state, action)).await?;
        }
        Commands::Backup { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_backup_cli(&state, action)).await?;
        }
        Commands::Sql { query, execute } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_sql_cli(&state, &query, execute)).await?;
        }
        Commands::Fn { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_fn_cli(&state, action)).await?;
        }
        Commands::Settings { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_settings_cli(&state, action)).await?;
        }
        Commands::Role { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_role_cli(&state, action)).await?;
        }
        Commands::Resource { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_resource_cli(&state, action)).await?;
        }
        Commands::Cron { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_cron_cli(&state, action)).await?;
        }
        Commands::Storage { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_storage_cli(&state, action)).await?;
        }
        Commands::Seed {
            table,
            count,
            fresh,
        } => {
            Env::load(".env");
            if !Env::is_development() {
                let current_env = Env::get_or("APP_ENV", "production");
                anyhow::bail!(
                    "Refusing to run 'padibase seed': mock data seeding is strictly disabled outside development mode (APP_ENV='{}'). Set APP_ENV=development to seed mock data.",
                    current_env
                );
            }
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_seed_cli(&state, table.as_deref(), count, fresh)).await?;
        }
        Commands::ApiCollection {
            collection,
            output,
            base_url,
            force,
            include_admin,
        } => {
            Env::load(".env");
            if !Env::is_development() {
                let current_env = Env::get_or("APP_ENV", "production");
                anyhow::bail!(
                    "Refusing to run 'padibase api-collection': API collection export is disabled outside development mode (APP_ENV='{}'). Set APP_ENV=development to export API collections.",
                    current_env
                );
            }
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            if let Err(e) = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await {
                tracing::warn!("⚠️  Could not sync AI context in .agents/: {}", e);
            }
            Box::pin(export_api_collection_cli(&state, collection.as_deref(), &output, &base_url, force, include_admin)).await?;
        }
        Commands::Update { check, force } => {
            Box::pin(crate::cli::updater::run_self_update(check, force)).await?;
        }
        Commands::Refresh { url, token } => {
            Env::load(".env");
            Box::pin(refresh_cache_cli(&data_dir, db_url.as_deref(), url.as_deref(), token.as_deref())).await?;
        }
        Commands::Realtime { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_realtime_cli(&state, action)).await?;
        }
        Commands::Blameable { action } => {
            Env::load(".env");
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_blameable_cli(&state, action)).await?;
        }
        Commands::Auth { action } => {
            Env::load(".env");
            if !Env::is_development() {
                let current_env = Env::get_or("APP_ENV", "production");
                anyhow::bail!(
                    "Refusing to run 'padibase auth': auth settings CLI is strictly disabled outside development mode (APP_ENV='{}'). Set APP_ENV=development to manage auth settings via CLI.",
                    current_env
                );
            }
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_auth_cli(&state, action)).await?;
        }
        Commands::Email { action } => {
            Env::load(".env");
            if !Env::is_development() {
                let current_env = Env::get_or("APP_ENV", "production");
                anyhow::bail!(
                    "Refusing to run 'padibase email': email template CLI is strictly disabled outside development mode (APP_ENV='{}'). Set APP_ENV=development to manage email templates via CLI.",
                    current_env
                );
            }
            let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
            Box::pin(handle_email_cli(&state, action)).await?;
        }
        Commands::Version => {
            println!("padibase v{}", env!("PADIBASE_VERSION"));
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
                    "Refusing to run 'padibase migrate': migrations are strictly disabled outside development mode (APP_ENV='{}'). Set APP_ENV=development to run migrations.",
                    current_env
                );
            }
            match action {
                Some(MigrateCommands::Make { name, table }) => {
                    make_migration_file_cli(&path, &name, table.as_deref())?;
                }
                None => {
                    let state = AppState::new_with_db_url(&data_dir, db_url.as_deref()).await?;
                    Box::pin(run_migrations_cli(&state, &path, force)).await?;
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
    println!("👉 Edit the schema in {:?}, then run: padibase migrate", file_path);
    Ok(())
}

async fn run_migrations_cli(state: &AppState, migrations_dir: &Path, force: bool) -> Result<()> {
    if !migrations_dir.exists() {
        fs::create_dir_all(migrations_dir)?;
        println!(
            "📁 Created migrations directory at {:?}. Add *.json schema files and re-run `padibase migrate`.",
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

        let raw_items: Vec<serde_json::Value> = if json_val.is_array() {
            json_val.as_array().cloned().unwrap_or_default()
        } else if let Some(arr) = json_val.get("collections").and_then(|v| v.as_array()) {
            arr.clone()
        } else {
            vec![json_val]
        };

        for raw_item in raw_items {
            let explicit_auto_load = raw_item.get("autoLoadRelations").is_some()
                || raw_item.get("auto_load_relations").is_some();
            let raw_indexes = raw_item
                .get("indexes")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let mut col: Collection = serde_json::from_value(raw_item)?;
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
            if !explicit_auto_load && col.has_relations() {
                col.auto_load_relations = true;
            }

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
            if !raw_indexes.is_empty() {
                let idx_count = apply_custom_indexes(&state.db, &col.name, &raw_indexes).await?;
                if idx_count > 0 {
                    println!("  ✓ Applied {} custom index(es) on '{}'", idx_count, col.name);
                }
            }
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

    if env_path.exists() {
        Env::load(env_path);
        if Env::is_production() {
            anyhow::bail!(
                "Refusing to overwrite existing .env with 'padibase init' while APP_ENV=production. Edit .env manually or switch APP_ENV=development first."
            );
        }
        if !force {
            if !io::stdin().is_terminal() {
                println!("ℹ .env already exists. Use --force to overwrite.");
                return Ok(false);
            }
            if !prompt_yes_no(".env already exists. Overwrite it?", false)? {
                println!("Initialization cancelled. Existing .env was kept.");
                return Ok(false);
            }
        }
    } else {
        println!("No .env configuration found. Let's configure your environment!\n");
    }

    let app_name = prompt_line("App Name", Some("PadiBase Studio"))?;
    println!("\nSelect App Environment:");
    println!("  - development : For local/dev work (enables migrate, seed/mock, api-collection, .agents/ docs, APP_DEBUG=true)");
    println!("  - production  : For live servers (blocks migrate, seed/mock, api-collection, init --force; skips .agents/ docs, APP_DEBUG=false)");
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
    let padi_public_enabled =
        prompt_yes_no("Enable Public Static Hosting at / (PADI_PUBLIC_ENABLED)?", false)?;
    let padi_public_dir = if padi_public_enabled {
        prompt_line("Public Static Directory (PADI_PUBLIC_DIR)", Some("./padi_public"))?
    } else {
        "./padi_public".to_string()
    };

    let db_driver = prompt_db_driver()?;

    let mut cfg = InitEnvConfig {
        app_name,
        app_env,
        app_debug,
        app_host,
        app_port,
        padi_public_enabled,
        padi_public_dir: padi_public_dir.clone(),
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
    if padi_public_enabled {
        crate::core::app::ensure_public_dir(Path::new(&padi_public_dir))?;
        println!(
            "\x1b[32m✓ Initialized public directory '{}' with default index.html.\x1b[0m",
            padi_public_dir
        );
    }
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

    if prompt_yes_no(
        "\nEnable Google Authenticator (2FA) for this Super Admin account? (default: no; you can also configure this later in Studio UI -> Settings -> Superusers)",
        false,
    )? {
        let mode_raw = prompt_line(
            "2FA mode: [1] Online/remote only (skip localhost)  [2] Force everywhere incl. localhost",
            Some("1"),
        )?;
        let skip_local = mode_raw.trim() != "2";
        let env_path = Path::new(".env");
        if env_path.exists() {
            upsert_env_key(
                env_path,
                "ADMIN_2FA_SKIP_LOCAL",
                if skip_local { "true" } else { "false" },
            );
            Env::load_with(".env", true);
        }

        if let Some(admin) = state.get_admin_by_email(&email).await? {
            let secret = crate::core::totp::generate_base32_secret();
            let issuer = format!("{} (Admin)", Env::get_or("APP_NAME", "PadiBase"));
            let otpauth_uri = crate::core::totp::build_otpauth_uri(&issuer, &email, &secret);

            println!("\nAdd this account to Google Authenticator / Authy / 1Password:");
            println!("  Secret Key  : \x1b[33m{}\x1b[0m", secret);
            println!("  otpauth URI : {}", otpauth_uri);

            let verified_step = loop {
                let code = prompt_line(
                    "Enter 6-digit code to verify (leave empty to configure later in Studio)",
                    None,
                )?;
                let trimmed = code.trim();
                if trimmed.is_empty() {
                    println!("  Skipped 2FA verification. You can enable it later in Studio -> Settings -> Superusers.");
                    break None;
                }
                let now_unix = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                if let Some(step) = crate::core::totp::verify_totp(&secret, trimmed, now_unix, -1) {
                    break Some(step);
                }
                println!("  Invalid 6-digit code. Please try again.");
            };

            if let Some(step) = verified_step {
                let mut settings = crate::core::db::get_system_settings(&state.db)
                    .await
                    .unwrap_or_else(|_| serde_json::json!({}));
                if let Some(obj) = settings.as_object_mut() {
                    let totp_map = obj
                        .entry("admin_totp")
                        .or_insert_with(|| serde_json::json!({}));
                    if let Some(map_obj) = totp_map.as_object_mut() {
                        map_obj.insert(
                            admin.id.clone(),
                            serde_json::json!({
                                "enabled": true,
                                "secret": secret,
                                "lastUsedStep": step as i64,
                            }),
                        );
                    }
                    obj.remove("runtime_env");
                    obj.remove("smtp");
                }
                crate::core::db::save_system_settings(&state.db, settings).await?;
                println!(
                    "\x1b[32m✓ Google Authenticator 2FA enabled ({}).\x1b[0m",
                    if skip_local {
                        "required online/remote, skipped on direct localhost"
                    } else {
                        "enforced everywhere including localhost"
                    }
                );
            }
        }
    }

    Ok(())
}

fn upsert_env_key(path: &Path, key: &str, value: &str) {
    let Ok(content) = fs::read_to_string(path) else {
        return;
    };
    let nl = if content.contains("\r\n") { "\r\n" } else { "\n" };
    let target_prefix = format!("{}=", key);
    let mut found = false;
    let mut lines: Vec<String> = content
        .lines()
        .map(|line| {
            if line.trim_start().starts_with(&target_prefix) {
                found = true;
                format!("{}={}", key, value)
            } else {
                line.to_string()
            }
        })
        .collect();
    if !found {
        lines.push(format!("{}={}", key, value));
    }
    let mut updated = lines.join(nl);
    if content.ends_with('\n') {
        updated.push_str(nl);
    }
    let _ = fs::write(path, updated);
}

async fn find_cron_job<'a>(
    jobs: &'a [crate::core::cron::CronJob],
    id_or_name: &str,
) -> Result<&'a crate::core::cron::CronJob> {
    let key = id_or_name.trim();
    jobs.iter()
        .find(|j| j.id == key || j.name.eq_ignore_ascii_case(key))
        .ok_or_else(|| anyhow!("Cron job '{}' not found.", id_or_name))
}

async fn handle_cron_cli(state: &AppState, action: CronCommands) -> Result<()> {
    use crate::core::cron::{
        delete_cron_job, execute_cron_job, get_cron_jobs, next_cron_run, upsert_cron_job,
        validate_cron_schedule, CronJob,
    };

    match action {
        CronCommands::List => {
            let jobs = get_cron_jobs(&state.db).await?;
            if jobs.is_empty() {
                println!("ℹ No cron jobs configured.");
                return Ok(());
            }
            let now = chrono::Utc::now();
            println!("{:<36}  {:<20}  {:<15}  {:<8}  {:<7}  {}", "ID", "Name", "Schedule", "Type", "Enabled", "Next Run");
            println!("{}", "-".repeat(110));
            for job in jobs {
                let next = if job.enabled {
                    next_cron_run(&job.schedule, now)
                        .map(|d| d.to_rfc3339())
                        .unwrap_or_else(|| "-".to_string())
                } else {
                    "disabled".to_string()
                };
                println!(
                    "{:<36}  {:<20}  {:<15}  {:<8}  {:<7}  {}",
                    job.id, job.name, job.schedule, job.job_type, job.enabled, next
                );
            }
        }
        CronCommands::Add {
            name,
            schedule,
            job_type,
            sql,
            url,
            method,
            body,
            function,
            payload,
            disabled,
        } => {
            let clean_name = name.trim().to_string();
            if clean_name.is_empty() {
                anyhow::bail!("Cron job name cannot be empty.");
            }
            let valid_schedule = validate_cron_schedule(&schedule)
                .map_err(|e| anyhow!("Invalid cron schedule '{}': {}", schedule, e))?;

            let jtype = job_type.trim().to_lowercase();
            match jtype.as_str() {
                "sql" => {
                    if sql.as_deref().map(|s| s.trim().is_empty()).unwrap_or(true) {
                        anyhow::bail!("--sql is required when --type is 'sql'.");
                    }
                }
                "http" => {
                    if url.as_deref().map(|s| s.trim().is_empty()).unwrap_or(true) {
                        anyhow::bail!("--url is required when --type is 'http'.");
                    }
                }
                "function" => {
                    if function.as_deref().map(|s| s.trim().is_empty()).unwrap_or(true) {
                        anyhow::bail!("--function is required when --type is 'function'.");
                    }
                }
                _ => anyhow::bail!("Invalid --type '{}'. Must be 'sql', 'http', or 'function'.", jtype),
            }

            let now = chrono::Utc::now().to_rfc3339();
            let job = CronJob {
                id: uuid::Uuid::new_v4().to_string(),
                name: clean_name.clone(),
                schedule: valid_schedule.clone(),
                job_type: jtype.clone(),
                enabled: !disabled,
                sql_query: sql,
                http_method: if jtype == "http" { Some(method.to_uppercase()) } else { None },
                http_url: url,
                http_headers: None,
                http_body: body,
                function_name: function,
                function_payload: payload,
                last_run_at: None,
                last_status: None,
                last_duration_ms: None,
                last_error: None,
                last_result: None,
                created_at: now.clone(),
                updated_at: now,
            };

            let saved = upsert_cron_job(&state.db, job).await?;
            println!(
                "\x1b[32m✓ Created cron job '{}'\x1b[0m (id: {}, schedule: {}, type: {}, enabled: {})",
                saved.name, saved.id, saved.schedule, saved.job_type, saved.enabled
            );
        }
        CronCommands::Run { id_or_name } => {
            let jobs = get_cron_jobs(&state.db).await?;
            let job = find_cron_job(&jobs, &id_or_name).await?;
            println!("▶ Running cron job '{}' ({})...", job.name, job.id);
            let res = execute_cron_job(&state.db, &job.id).await?;
            if res.status == "success" {
                println!("\x1b[32m✓ Success\x1b[0m ({} ms)", res.duration_ms);
                if let Some(out) = res.result {
                    println!("  Result: {}", out);
                }
            } else {
                println!("\x1b[31m✗ Failed\x1b[0m ({} ms): {}", res.duration_ms, res.error.unwrap_or_default());
            }
        }
        CronCommands::Remove { id_or_name } => {
            let jobs = get_cron_jobs(&state.db).await?;
            let job_id = find_cron_job(&jobs, &id_or_name).await?.id.clone();
            delete_cron_job(&state.db, &job_id).await?;
            println!("\x1b[32m✓ Removed cron job '{}'.\x1b[0m", id_or_name);
        }
        CronCommands::Enable { ref id_or_name } | CronCommands::Disable { ref id_or_name } => {
            let enable = matches!(action, CronCommands::Enable { .. });
            let jobs = get_cron_jobs(&state.db).await?;
            let mut job = find_cron_job(&jobs, id_or_name).await?.clone();
            job.enabled = enable;
            job.updated_at = chrono::Utc::now().to_rfc3339();
            upsert_cron_job(&state.db, job.clone()).await?;
            println!(
                "\x1b[32m✓ Cron job '{}' is now {}.\x1b[0m",
                job.name,
                if enable { "enabled" } else { "disabled" }
            );
        }
    }

    Ok(())
}

async fn handle_seed_cli(
    state: &AppState,
    table_opt: Option<&str>,
    count: usize,
    fresh: bool,
) -> Result<()> {
    use crate::core::auth::{generate_token_key, hash_password};
    use crate::core::db::{get_available_roles, json_get_str};
    use crate::core::record::create_record;
    use crate::core::schema::{Collection, CollectionType, FieldType};
    use serde_json::{Map, Value};
    use std::collections::HashMap;

    if count == 0 {
        println!("ℹ --count is 0, nothing to seed.");
        return Ok(());
    }

    let targets: Vec<Collection> = if let Some(name) = table_opt {
        let col = get_collection_by_name_or_id(&state.db, name)
            .await?
            .ok_or_else(|| anyhow!("Collection/table '{}' not found.", name))?;
        vec![col]
    } else {
        list_collections(&state.db)
            .await?
            .into_iter()
            .filter(|c| !matches!(c.collection_type, CollectionType::View))
            .collect()
    };

    if targets.is_empty() {
        println!("ℹ No collections found to seed.");
        return Ok(());
    }

    let roles = get_available_roles(&state.db).await;
    let default_role = roles
        .iter()
        .find(|r| !r.eq_ignore_ascii_case("admin"))
        .cloned()
        .unwrap_or_else(|| "user".to_string());

    let mut relation_cache: HashMap<String, Vec<String>> = HashMap::new();

    for col in targets {
        if matches!(col.collection_type, CollectionType::View) {
            println!("⏭ Skipping view '{}'.", col.name);
            continue;
        }

        if fresh {
            let safe_tbl = col.name.replace('`', "");
            state.db.execute(&format!("DELETE FROM `{}`", safe_tbl), &[]).await?;
            println!("🧹 Cleared existing rows in '{}'.", col.name);
        }

        // Pre-fetch related IDs for any relation fields
        for field in &col.schema {
            if matches!(field.field_type, FieldType::Relation) {
                if let Some(rel_table) = field.options.get("collectionId").and_then(|v| v.as_str()) {
                    if !relation_cache.contains_key(rel_table) && is_safe_identifier(rel_table) {
                        let sql = format!("SELECT `id` FROM `{}` LIMIT 50", rel_table.replace('`', ""));
                        let ids = match state.db.fetch_all(&sql, &[]).await {
                            Ok(rows) => rows.into_iter().map(|r| json_get_str(&r, "id")).filter(|id| !id.is_empty()).collect(),
                            Err(_) => Vec::new(),
                        };
                        relation_cache.insert(rel_table.to_string(), ids);
                    }
                }
            }
        }

        let mut inserted = 0usize;
        let is_auth = matches!(col.collection_type, CollectionType::Auth);
        let auth_pass_hash = if is_auth {
            Some(hash_password("password123")?)
        } else {
            None
        };

        for i in 0..count {
            let mut payload = Map::new();
            let short_uid = uuid::Uuid::new_v4().simple().to_string();
            let short_uid = &short_uid[..6];

            for field in &col.schema {
                if is_system_schema_field(&field.name) {
                    continue;
                }
                let val = generate_mock_value(&col.name, field, i, short_uid, &default_role, &relation_cache);
                if !val.is_null() {
                    payload.insert(field.name.clone(), val);
                }
            }

            if is_auth {
                payload
                    .entry("email".to_string())
                    .or_insert_with(|| Value::String(format!("mock_{}_{}@example.com", i + 1, short_uid)));
                payload
                    .entry("username".to_string())
                    .or_insert_with(|| Value::String(format!("user_{}_{}", i + 1, short_uid)));
                if let Some(ref hash) = auth_pass_hash {
                    payload.insert("passwordHash".to_string(), Value::String(hash.clone()));
                }
                payload.insert("tokenKey".to_string(), Value::String(generate_token_key()));
                payload.entry("verified".to_string()).or_insert(Value::Bool(true));
                payload.entry("role".to_string()).or_insert_with(|| Value::String(default_role.clone()));
            }

            match create_record(&state.db, &col, payload).await {
                Ok(_) => inserted += 1,
                Err(e) => {
                    tracing::warn!("⚠️  Failed to insert mock row #{} into '{}': {}", i + 1, col.name, e);
                }
            }
        }

        if is_auth {
            println!(
                "\x1b[32m✓ Seeded {} mock record(s) into '{}'\x1b[0m (default password: password123)",
                inserted, col.name
            );
        } else {
            println!(
                "\x1b[32m✓ Seeded {} mock record(s) into '{}'\x1b[0m",
                inserted, col.name
            );
        }
    }

    Ok(())
}

fn generate_mock_value(
    table_name: &str,
    field: &crate::core::schema::SchemaField,
    idx: usize,
    short_uid: &str,
    default_role: &str,
    relation_cache: &std::collections::HashMap<String, Vec<String>>,
) -> serde_json::Value {
    use crate::core::schema::FieldType;
    use serde_json::{json, Value};

    let lower = field.name.to_lowercase();
    let table_lower = table_name.to_lowercase();
    let is_product_table = ["product", "produk", "item", "barang", "menu", "goods", "merch", "catalog", "catalogue"]
        .iter()
        .any(|kw| table_lower.contains(kw));
    let is_room_table = ["room", "channel", "group", "chat"]
        .iter()
        .any(|kw| table_lower.contains(kw));

    match field.field_type {
        FieldType::Bool => Value::Bool(idx % 2 == 0),
        FieldType::Number => {
            if lower.contains("price") || lower.contains("amount") || lower.contains("total") || lower.contains("salary") || lower.contains("cost") {
                json!((idx + 1) * 15000)
            } else if lower.contains("stock") || lower.contains("qty") || lower.contains("quantity") || lower.contains("age") {
                json!((idx % 50) + 1)
            } else {
                json!((idx + 1) * 10)
            }
        }
        FieldType::Email => Value::String(format!("user{}_{}@example.com", idx + 1, short_uid)),
        FieldType::Url => Value::String(format!("https://example.com/{}/{}", lower, idx + 1)),
        FieldType::Date => {
            let dt = chrono::Utc::now() - chrono::Duration::days(idx as i64);
            Value::String(dt.format("%Y-%m-%d %H:%M:%S").to_string())
        }
        FieldType::Select => {
            if let Some(vals) = field.options.get("values").and_then(|v| v.as_array()) {
                let strs: Vec<&str> = vals.iter().filter_map(|v| v.as_str()).collect();
                if !strs.is_empty() {
                    return Value::String(strs[idx % strs.len()].to_string());
                }
            }
            Value::String(format!("option_{}", (idx % 3) + 1))
        }
        FieldType::Json => json!({ "mock": true, "index": idx + 1 }),
        FieldType::File => {
            if field.required {
                Value::String(format!("mock_file_{}.txt", idx + 1))
            } else {
                Value::Null
            }
        }
        FieldType::Relation => {
            if let Some(rel_table) = field.options.get("collectionId").and_then(|v| v.as_str()) {
                if let Some(ids) = relation_cache.get(rel_table) {
                    if !ids.is_empty() {
                        return Value::String(ids[idx % ids.len()].clone());
                    }
                }
            }
            Value::Null
        }
        FieldType::Text => {
            if lower == "role" {
                return Value::String(default_role.to_string());
            }
            if lower == "status" {
                let statuses = ["active", "pending", "completed"];
                return Value::String(statuses[idx % statuses.len()].to_string());
            }
            if lower.contains("email") {
                return Value::String(format!("mock{}_{}@example.com", idx + 1, short_uid));
            }
            if lower.contains("phone") || lower.contains("telp") {
                return Value::String(format!("+1555{:07}", 1000000 + idx * 137));
            }
            if lower.contains("address") {
                return Value::String(format!("{} Market Street, Suite {}", (idx + 1) * 10, idx + 1));
            }
            if lower.contains("slug") {
                return Value::String(format!("sample-slug-{}-{}", idx + 1, short_uid));
            }
            if lower.contains("code") || lower.contains("sku") || lower.contains("invoice") {
                return Value::String(format!("MOCK-{:04}-{}", idx + 1, short_uid));
            }
            if lower.contains("category") || lower.contains("kategori") {
                let cats = if is_product_table {
                    ["Beverages", "Food", "Snacks", "Desserts"]
                } else {
                    ["General", "Popular", "New", "Featured"]
                };
                return Value::String(cats[idx % cats.len()].to_string());
            }
            if lower.contains("name") {
                let is_person_col = lower.contains("customer")
                    || lower.contains("user")
                    || lower.contains("member")
                    || lower.contains("owner")
                    || lower.contains("author")
                    || lower.contains("cashier")
                    || lower.contains("staff")
                    || lower.contains("employee")
                    || lower.contains("full_name")
                    || lower.contains("first_name")
                    || lower.contains("last_name");
                let is_product_col = lower.contains("product")
                    || lower.contains("item")
                    || lower.contains("barang")
                    || lower.contains("produk")
                    || (is_product_table && !is_person_col);

                let base = if is_product_col {
                    let products = [
                        "Iced Latte",
                        "Iced Americano",
                        "Classic Burger",
                        "Butter Croissant",
                        "Green Tea",
                        "Margherita Pizza",
                        "French Fries",
                        "Mineral Water 600ml",
                        "Matcha Latte",
                        "Grilled Cheese",
                        "Fresh Lemonade",
                        "Club Sandwich",
                    ];
                    products[idx % products.len()]
                } else if is_room_table && !is_person_col {
                    let rooms = ["Product Team", "General Chat", "Support Desk", "Daily Updates", "Announcements"];
                    rooms[idx % rooms.len()]
                } else {
                    let names = ["Alex Johnson", "Maya Patel", "Daniel Kim", "Sofia Garcia", "Liam Brown"];
                    names[idx % names.len()]
                };
                if field.unique {
                    return Value::String(format!("{} {}", base, short_uid));
                }
                return Value::String(base.to_string());
            }
            if lower.contains("title") {
                return Value::String(format!("Sample Title {} ({})", idx + 1, short_uid));
            }
            if lower.contains("desc") || lower.contains("content") || lower.contains("body") || lower.contains("note") {
                return Value::String(format!("Mock {} content for record #{}", field.name, idx + 1));
            }
            Value::String(format!("{}_{}_{}", field.name, idx + 1, short_uid))
        }
    }
}

struct CliStorageItem {
    key: String,
    size: u64,
}

fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.2} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

fn collect_local_storage(storage_dir: &Path, bucket_filter: Option<&str>) -> Result<(std::collections::BTreeMap<String, (usize, u64)>, Vec<CliStorageItem>)> {
    use std::collections::BTreeMap;

    let mut buckets: BTreeMap<String, (usize, u64)> = BTreeMap::new();
    let mut items: Vec<CliStorageItem> = Vec::new();

    if !storage_dir.exists() {
        return Ok((buckets, items));
    }

    fn walk_dir(
        dir: &Path,
        bucket: &str,
        rel_prefix: &str,
        buckets: &mut BTreeMap<String, (usize, u64)>,
        items: &mut Vec<CliStorageItem>,
    ) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let fname = entry.file_name().to_string_lossy().into_owned();
            if fname == ".keep" {
                continue;
            }
            let rel = if rel_prefix.is_empty() {
                fname.clone()
            } else {
                format!("{}/{}", rel_prefix, fname)
            };
            if path.is_dir() {
                walk_dir(&path, bucket, &rel, buckets, items)?;
            } else if path.is_file() {
                let size = entry.metadata()?.len();
                let stat = buckets.entry(bucket.to_string()).or_insert((0, 0));
                stat.0 += 1;
                stat.1 += size;
                items.push(CliStorageItem {
                    key: format!("{}/{}", bucket, rel),
                    size,
                });
            }
        }
        Ok(())
    }

    for entry in fs::read_dir(storage_dir)? {
        let entry = entry?;
        if !entry.path().is_dir() {
            continue;
        }
        let bname = entry.file_name().to_string_lossy().into_owned();
        if let Some(filter) = bucket_filter {
            if !bname.eq_ignore_ascii_case(filter) {
                continue;
            }
        }
        buckets.entry(bname.clone()).or_insert((0, 0));
        walk_dir(&entry.path(), &bname, "", &mut buckets, &mut items)?;
    }

    items.sort_by(|a, b| a.key.cmp(&b.key));
    Ok((buckets, items))
}

async fn handle_storage_cli(state: &AppState, action: StorageCommands) -> Result<()> {
    use crate::core::storage_s3::S3Client;
    use std::collections::BTreeMap;

    match action {
        StorageCommands::Info => {
            if let Some(s3) = S3Client::from_env() {
                let objs = s3.list_objects(None).await?;
                let mut buckets = std::collections::HashSet::new();
                let mut files = 0usize;
                let mut total_bytes = 0u64;
                for o in objs {
                    if let Some((b, rest)) = o.key.split_once('/') {
                        buckets.insert(b.to_string());
                        if !rest.ends_with(".keep") {
                            files += 1;
                            total_bytes += o.size;
                        }
                    }
                }
                println!("Driver  : S3");
                println!("Buckets : {}", buckets.len());
                println!("Files   : {}", files);
                println!("Size    : {}", format_bytes(total_bytes));
            } else {
                let (buckets, items) = collect_local_storage(&state.storage_dir, None)?;
                let total_bytes: u64 = items.iter().map(|i| i.size).sum();
                println!("Driver  : local ({:?})", state.storage_dir);
                println!("Buckets : {}", buckets.len());
                println!("Files   : {}", items.len());
                println!("Size    : {}", format_bytes(total_bytes));
            }
        }
        StorageCommands::BucketCreate { name } => {
            let (base_url, token) = local_server_url_and_admin_jwt(state).await?;
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()?;
            let resp = client
                .post(format!("{}/api/storage/buckets", base_url))
                .bearer_auth(&token)
                .json(&serde_json::json!({ "name": name }))
                .send()
                .await?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                anyhow::bail!("Failed to create bucket (HTTP {}): {}", status, body);
            }
            println!("\x1b[32m✓ Created storage bucket '{}'.\x1b[0m", name);
        }
        StorageCommands::BucketDelete { name } => {
            require_dev_mode("padibase storage bucket-delete")?;
            let (base_url, token) = local_server_url_and_admin_jwt(state).await?;
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()?;
            let resp = client
                .delete(format!("{}/api/storage/buckets/{}", base_url, name.trim_matches('/')))
                .bearer_auth(&token)
                .send()
                .await?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                anyhow::bail!("Failed to delete bucket (HTTP {}): {}", status, body);
            }
            println!("\x1b[32m✓ Deleted storage bucket '{}'.\x1b[0m", name);
        }
        StorageCommands::Delete { target } => {
            require_dev_mode("padibase storage delete")?;
            let (base_url, token) = local_server_url_and_admin_jwt(state).await?;
            let clean = target.trim().trim_start_matches('/');
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()?;
            let resp = client
                .delete(format!("{}/api/storage/{}", base_url, clean))
                .bearer_auth(&token)
                .send()
                .await?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                anyhow::bail!("Failed to delete file (HTTP {}): {}", status, body);
            }
            println!("\x1b[32m✓ Deleted storage file '{}'.\x1b[0m", clean);
        }
        StorageCommands::List { bucket } => {
            let filter = bucket.as_deref().map(str::trim).filter(|s| !s.is_empty());
            let (buckets, items) = if let Some(s3) = S3Client::from_env() {
                let objs = s3.list_objects(filter).await?;
                let mut bmap: BTreeMap<String, (usize, u64)> = BTreeMap::new();
                let mut list = Vec::new();
                for o in objs {
                    let Some((b, rest)) = o.key.split_once('/') else {
                        continue;
                    };
                    if let Some(f) = filter {
                        if !b.eq_ignore_ascii_case(f) {
                            continue;
                        }
                    }
                    bmap.entry(b.to_string()).or_insert((0, 0));
                    if rest == ".keep" || rest.ends_with("/.keep") {
                        continue;
                    }
                    let stat = bmap.entry(b.to_string()).or_insert((0, 0));
                    stat.0 += 1;
                    stat.1 += o.size;
                    list.push(CliStorageItem {
                        key: o.key,
                        size: o.size,
                    });
                }
                list.sort_by(|a, b| a.key.cmp(&b.key));
                (bmap, list)
            } else {
                collect_local_storage(&state.storage_dir, filter)?
            };

            if filter.is_none() {
                if buckets.is_empty() {
                    println!("ℹ No storage buckets found.");
                    return Ok(());
                }
                println!("{:<28}  {:>8}  {:>12}", "Bucket", "Files", "Size");
                println!("{}", "-".repeat(52));
                for (name, (count, size)) in &buckets {
                    println!("{:<28}  {:>8}  {:>12}", name, count, format_bytes(*size));
                }
                println!("\n👉 Inspect files in a bucket: padibase storage list <bucket>");
            } else if items.is_empty() {
                println!("ℹ No files found in bucket '{}'.", filter.unwrap_or(""));
            } else {
                println!("{:<60}  {:>12}", "Path", "Size");
                println!("{}", "-".repeat(74));
                for item in &items {
                    println!("{:<60}  {:>12}", item.key, format_bytes(item.size));
                }
            }
        }
        StorageCommands::Read { target, lines } => {
            let clean = target.trim().trim_start_matches('/').replace('\\', "/");
            if clean.is_empty() || clean.contains("..") {
                anyhow::bail!("Invalid storage path '{}'.", target);
            }

            let bytes = if let Some(s3) = S3Client::from_env() {
                match s3.get_object(&clean).await? {
                    Some((data, _)) => data,
                    None => anyhow::bail!("File '{}' not found in S3 storage.", clean),
                }
            } else {
                let mut full_path = state.storage_dir.clone();
                for seg in clean.split('/').filter(|s| !s.is_empty()) {
                    full_path.push(seg);
                }
                if !full_path.is_file() {
                    anyhow::bail!("File '{}' not found at {:?}.", clean, full_path);
                }
                fs::read(&full_path)?
            };

            match String::from_utf8(bytes) {
                Ok(text) => {
                    if let Some(limit) = lines {
                        for line in text.lines().take(limit) {
                            println!("{}", line);
                        }
                    } else {
                        print!("{}", text);
                        if !text.ends_with('\n') {
                            println!();
                        }
                    }
                }
                Err(e) => {
                    let raw = e.into_bytes();
                    println!(
                        "ℹ '{}' is a binary file ({}). Use the HTTP API or Dashboard to download it.",
                        clean,
                        format_bytes(raw.len() as u64)
                    );
                }
            }
        }
    }

    Ok(())
}

async fn handle_resource_cli(state: &AppState, action: ResourceCommands) -> Result<()> {
    use std::collections::HashMap;

    match action {
        ResourceCommands::Get { table } => {
            let col = get_collection_by_name_or_id(&state.db, table.trim())
                .await?
                .ok_or_else(|| anyhow!("Table '{}' not found.", table))?;

            let mode = match col.effective_resource_relations(Some("list")) {
                Some(list) if list.is_empty() => "disabled",
                Some(list) if list.len() == 1 && list[0] == "*" => "all",
                Some(_) => "custom",
                None => {
                    if col.auto_load_relations {
                        "all"
                    } else {
                        "disabled"
                    }
                }
            };

            println!("Table             : {}", col.name);
            println!("Relation Mode     : {}", mode);
            println!("autoLoadRelations : {}", col.auto_load_relations);
            println!("hideForeignKeys   : {}", col.hide_foreign_keys);
            println!(
                "resourceFields    : {}",
                col.resource_fields
                    .as_ref()
                    .map(|v| v.join(", "))
                    .unwrap_or_else(|| "* (all columns)".to_string())
            );
            println!(
                "resourceRelations : {}",
                col.resource_relations
                    .as_ref()
                    .map(|v| if v.is_empty() { "(none / disabled)".to_string() } else { v.join(", ") })
                    .unwrap_or_else(|| "(auto)".to_string())
            );
            if let Some(ref rf) = col.resource_relation_fields {
                if !rf.is_empty() {
                    println!("relationFields    : {:?}", rf);
                }
            }
        }
        ResourceCommands::Set {
            table,
            mode,
            fields,
            relations,
            relation_fields,
            hide_fk,
        } => {
            let mut col = get_collection_by_name_or_id(&state.db, table.trim())
                .await?
                .ok_or_else(|| anyhow!("Table '{}' not found.", table))?;

            let clean_mode = mode.trim().to_lowercase();
            match clean_mode.as_str() {
                "disabled" | "off" | "none" => {
                    col.auto_load_relations = false;
                    col.resource_relations = Some(Vec::new());
                    col.list_relations = None;
                    col.all_relations = None;
                    col.view_relations = None;
                    col.resource_relation_fields = None;
                }
                "all" | "*" | "auto" => {
                    col.auto_load_relations = true;
                    col.resource_relations = None;
                    col.list_relations = None;
                    col.all_relations = None;
                    col.view_relations = None;
                    col.resource_relation_fields = None;
                }
                "custom" => {
                    col.auto_load_relations = true;
                    if let Some(rels_str) = relations {
                        let parsed: Vec<String> = rels_str
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        if parsed.is_empty() {
                            anyhow::bail!("--relations cannot be empty when --mode is 'custom'.");
                        }
                        col.resource_relations = Some(parsed);
                        col.list_relations = None;
                        col.all_relations = None;
                        col.view_relations = None;
                    } else if col.resource_relations.as_ref().map(|v| v.is_empty()).unwrap_or(true) {
                        anyhow::bail!("--relations is required when switching --mode to 'custom' (e.g. --relations \"user,branch\").");
                    }

                    if let Some(rf_str) = relation_fields {
                        let mut map: HashMap<String, Vec<String>> = HashMap::new();
                        for entry in rf_str.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                            let Some((rel_name, cols_str)) = entry.split_once(':') else {
                                anyhow::bail!("Invalid --relation-fields segment '{}'. Expected format 'rel:col1,col2'.", entry);
                            };
                            let cols: Vec<String> = cols_str
                                .split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                            if !rel_name.trim().is_empty() && !cols.is_empty() {
                                map.insert(rel_name.trim().to_string(), cols);
                            }
                        }
                        col.resource_relation_fields = if map.is_empty() { None } else { Some(map) };
                    }
                }
                _ => anyhow::bail!("Invalid --mode '{}'. Must be 'disabled', 'all', or 'custom'.", mode),
            }

            if let Some(fields_str) = fields {
                let trimmed = fields_str.trim();
                if trimmed == "*" || trimmed.is_empty() {
                    col.resource_fields = None;
                } else {
                    let parsed: Vec<String> = trimmed
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    col.resource_fields = Some(parsed);
                }
                col.list_fields = None;
                col.all_fields = None;
                col.view_fields = None;
            }

            if let Some(hide) = hide_fk {
                col.hide_foreign_keys = hide;
            }

            col.updated = chrono::Utc::now().to_rfc3339();
            save_collection_metadata(&state.db, &col).await?;
            if let Err(e) = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await {
                tracing::warn!("⚠️  Could not sync AI context in .agents/: {}", e);
            }
            println!(
                "\x1b[32m✓ Updated resource settings for '{}'\x1b[0m (mode: {}, hideForeignKeys: {}, .agents/tables.md synced)",
                col.name, clean_mode, col.hide_foreign_keys
            );
        }
    }

    Ok(())
}

async fn load_auth_table_cli(
    state: &AppState,
    table: &str,
) -> Result<crate::core::schema::Collection> {
    let col = get_collection_by_name_or_id(&state.db, table)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Auth table '{}' not found.", table))?;
    if col.collection_type != crate::core::schema::CollectionType::Auth
        && !col.name.eq_ignore_ascii_case("users")
    {
        anyhow::bail!(
            "Table '{}' is not an auth table (type: {:?}).",
            col.name,
            col.collection_type
        );
    }
    Ok(col)
}

fn masked_auth_options_json(
    opts: &crate::core::schema::AuthOptions,
    reveal_secrets: bool,
) -> serde_json::Value {
    let mut val = serde_json::to_value(opts).unwrap_or_else(|_| serde_json::json!({}));
    if !reveal_secrets {
        if let Some(providers) = val
            .get_mut("oauth2")
            .and_then(|o| o.get_mut("providers"))
            .and_then(|p| p.as_array_mut())
        {
            for p in providers {
                if let Some(obj) = p.as_object_mut() {
                    if let Some(secret) = obj.get("clientSecret").and_then(|s| s.as_str()) {
                        if !secret.is_empty() {
                            obj.insert(
                                "clientSecret".to_string(),
                                serde_json::Value::String("***".to_string()),
                            );
                        }
                    }
                }
            }
        }
    }
    val
}

fn count_enabled_auth_methods(opts: &crate::core::schema::AuthOptions) -> usize {
    let mut count = 0;
    if opts.password.enabled {
        count += 1;
    }
    if opts.otp.enabled {
        count += 1;
    }
    if opts.totp.enabled {
        count += 1;
    }
    if opts.oauth2.enabled && !opts.oauth2.providers.is_empty() {
        count += 1;
    }
    count
}

async fn save_auth_options_cli(
    state: &AppState,
    mut col: crate::core::schema::Collection,
    opts: crate::core::schema::AuthOptions,
) -> Result<()> {
    col.auth_options = Some(opts.clone());
    col.updated = chrono::Utc::now().to_rfc3339();
    save_collection_metadata(&state.db, &col).await?;
    if let Err(e) = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await {
        tracing::warn!("⚠️  Could not sync AI context in .agents/: {}", e);
    }
    println!(
        "\x1b[32m✓ Updated authOptions for '{}'\x1b[0m",
        col.name
    );
    if opts.mfa.enabled && count_enabled_auth_methods(&opts) < 2 {
        println!(
            "\x1b[33m⚠ Warning: MFA is enabled but fewer than 2 distinct auth methods are active.\x1b[0m"
        );
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&masked_auth_options_json(&opts, false))?
    );
    Ok(())
}

async fn handle_auth_cli(state: &AppState, action: AuthCommands) -> Result<()> {
    match action {
        AuthCommands::Show {
            table,
            reveal_secrets,
        } => {
            let col = load_auth_table_cli(state, &table).await?;
            let opts = col.effective_auth_options();
            println!(
                "{}",
                serde_json::to_string_pretty(&masked_auth_options_json(&opts, reveal_secrets))?
            );
        }
        AuthCommands::Register {
            table,
            enable,
            disable,
            require_verification,
        } => {
            let col = load_auth_table_cli(state, &table).await?;
            let mut opts = col.effective_auth_options();
            if enable {
                opts.allow_register = true;
            } else if disable {
                opts.allow_register = false;
            }
            if let Some(req_ver) = require_verification {
                opts.require_email_verification = req_ver;
            }
            save_auth_options_cli(state, col, opts).await?;
        }
        AuthCommands::Password {
            table,
            enable,
            disable,
            identity_fields,
        } => {
            let col = load_auth_table_cli(state, &table).await?;
            let mut opts = col.effective_auth_options();
            if enable {
                opts.password.enabled = true;
            } else if disable {
                opts.password.enabled = false;
            }
            if let Some(fields) = identity_fields {
                let cleaned: Vec<String> = fields
                    .into_iter()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                if cleaned.is_empty() {
                    anyhow::bail!("--identity-fields must contain at least one column name.");
                }
                opts.password.identity_fields = cleaned;
            }
            save_auth_options_cli(state, col, opts).await?;
        }
        AuthCommands::Otp {
            table,
            enable,
            disable,
            duration,
            length,
        } => {
            let col = load_auth_table_cli(state, &table).await?;
            let mut opts = col.effective_auth_options();
            if enable {
                opts.otp.enabled = true;
            } else if disable {
                opts.otp.enabled = false;
            }
            if let Some(d) = duration {
                opts.otp.duration = d.clamp(30, 3600);
            }
            if let Some(l) = length {
                opts.otp.length = l.clamp(4, 8);
            }
            save_auth_options_cli(state, col, opts).await?;
        }
        AuthCommands::Totp {
            table,
            enable,
            disable,
            issuer,
        } => {
            let col = load_auth_table_cli(state, &table).await?;
            let mut opts = col.effective_auth_options();
            if enable {
                opts.totp.enabled = true;
            } else if disable {
                opts.totp.enabled = false;
            }
            if let Some(iss) = issuer {
                let trimmed = iss.trim();
                if !trimmed.is_empty() {
                    opts.totp.issuer = trimmed.to_string();
                }
            }
            save_auth_options_cli(state, col, opts).await?;
        }
        AuthCommands::Mfa {
            table,
            enable,
            disable,
            duration,
            skip_for_oauth2,
        } => {
            let col = load_auth_table_cli(state, &table).await?;
            let mut opts = col.effective_auth_options();
            if enable {
                opts.mfa.enabled = true;
            } else if disable {
                opts.mfa.enabled = false;
            }
            if let Some(d) = duration {
                opts.mfa.duration = d.clamp(60, 7200);
            }
            if let Some(skip) = skip_for_oauth2 {
                opts.mfa.skip_for_oauth2 = skip;
            }
            save_auth_options_cli(state, col, opts).await?;
        }
        AuthCommands::Session { table, mode } => {
            let clean_mode = match mode.trim().to_ascii_lowercase().as_str() {
                "multi" => "multi",
                "single" => "single",
                "single_per_device" | "per_device" | "single-per-device" => "single_per_device",
                _ => anyhow::bail!(
                    "Invalid --mode '{}'. Must be 'multi', 'single', or 'single_per_device'.",
                    mode
                ),
            };
            let col = load_auth_table_cli(state, &table).await?;
            let mut opts = col.effective_auth_options();
            opts.session_mode = clean_mode.to_string();
            save_auth_options_cli(state, col, opts).await?;
        }
        AuthCommands::Oauth2 {
            table,
            enable,
            disable,
        } => {
            let col = load_auth_table_cli(state, &table).await?;
            let mut opts = col.effective_auth_options();
            if enable {
                opts.oauth2.enabled = true;
            } else if disable {
                opts.oauth2.enabled = false;
            }
            save_auth_options_cli(state, col, opts).await?;
        }
        AuthCommands::Oauth2Set {
            provider,
            table,
            display_name,
            client_id,
            client_secret,
            auth_url,
            token_url,
            user_api_url,
            scopes,
            pkce,
        } => {
            let key = provider.trim().to_ascii_lowercase();
            if key.is_empty() {
                anyhow::bail!("Provider key cannot be empty.");
            }
            let col = load_auth_table_cli(state, &table).await?;
            let mut opts = col.effective_auth_options();

            let base_cfg = opts
                .oauth2
                .providers
                .iter()
                .find(|p| p.name.trim().eq_ignore_ascii_case(&key))
                .cloned()
                .unwrap_or_else(|| crate::core::schema::OAuth2ProviderConfig {
                    name: key.clone(),
                    display_name: String::new(),
                    client_id: String::new(),
                    client_secret: String::new(),
                    auth_url: String::new(),
                    token_url: String::new(),
                    user_api_url: String::new(),
                    scopes: String::new(),
                    pkce: true,
                });

            let resolved = crate::core::oauth2::resolve_provider(&base_cfg);
            let updated_cfg = crate::core::schema::OAuth2ProviderConfig {
                name: key.clone(),
                display_name: display_name
                    .map(|s| s.trim().to_string())
                    .unwrap_or(resolved.display_name),
                client_id: client_id
                    .map(|s| s.trim().to_string())
                    .unwrap_or(resolved.client_id),
                client_secret: client_secret
                    .map(|s| s.trim().to_string())
                    .unwrap_or(resolved.client_secret),
                auth_url: auth_url
                    .map(|s| s.trim().to_string())
                    .unwrap_or(resolved.auth_url),
                token_url: token_url
                    .map(|s| s.trim().to_string())
                    .unwrap_or(resolved.token_url),
                user_api_url: user_api_url
                    .map(|s| s.trim().to_string())
                    .unwrap_or(resolved.user_api_url),
                scopes: scopes
                    .map(|s| s.trim().to_string())
                    .unwrap_or(resolved.scopes),
                pkce: pkce.unwrap_or(resolved.pkce),
            };

            if let Some(existing) = opts
                .oauth2
                .providers
                .iter_mut()
                .find(|p| p.name.trim().eq_ignore_ascii_case(&key))
            {
                *existing = updated_cfg;
            } else {
                opts.oauth2.providers.push(updated_cfg);
            }

            save_auth_options_cli(state, col, opts).await?;
        }
        AuthCommands::Oauth2Remove { provider, table } => {
            let key = provider.trim().to_ascii_lowercase();
            let col = load_auth_table_cli(state, &table).await?;
            let mut opts = col.effective_auth_options();
            let before = opts.oauth2.providers.len();
            opts.oauth2
                .providers
                .retain(|p| !p.name.trim().eq_ignore_ascii_case(&key));
            if opts.oauth2.providers.len() == before {
                anyhow::bail!("OAuth2 provider '{}' not found on table '{}'.", key, col.name);
            }
            save_auth_options_cli(state, col, opts).await?;
        }
    }
    Ok(())
}

const EMAIL_TEMPLATE_KEYS: &[&str] = &[
    "welcome",
    "verification",
    "otp",
    "forgot_password",
    "password_changed",
    "admin_created",
];

fn normalize_email_template_key(raw: &str) -> Result<String> {
    let key = raw.trim().to_ascii_lowercase().replace('-', "_");
    if EMAIL_TEMPLATE_KEYS.contains(&key.as_str()) {
        Ok(key)
    } else {
        anyhow::bail!(
            "Unknown email template '{}'. Valid keys: {}",
            raw,
            EMAIL_TEMPLATE_KEYS.join(", ")
        );
    }
}

fn default_email_template_by_key(key: &str) -> crate::core::email::EmailTemplate {
    match key {
        "welcome" => crate::core::email::default_welcome_template(),
        "verification" => crate::core::email::default_verification_template(),
        "otp" => crate::core::email::default_otp_template(),
        "forgot_password" => crate::core::email::default_forgot_password_template(),
        "password_changed" => crate::core::email::default_password_changed_template(),
        "admin_created" => crate::core::email::default_admin_created_template(),
        _ => unreachable!(),
    }
}

async fn handle_email_cli(state: &AppState, action: EmailCommands) -> Result<()> {
    let mut settings = crate::core::db::get_system_settings(&state.db).await?;
    if !settings.is_object() {
        settings = serde_json::json!({});
    }

    match action {
        EmailCommands::Show { template } => {
            let map = settings
                .get("email_templates")
                .and_then(|v| v.as_object());

            if let Some(raw_key) = template {
                let key = normalize_email_template_key(&raw_key)?;
                let def = default_email_template_by_key(&key);
                let custom = map
                    .and_then(|m| m.get(&key))
                    .and_then(|v| serde_json::from_value::<crate::core::email::EmailTemplate>(v.clone()).ok())
                    .filter(|t| !t.subject.trim().is_empty() || !t.body.trim().is_empty());

                let (status, active) = match custom {
                    Some(c) => ("CUSTOM", c),
                    None => ("DEFAULT", def),
                };

                println!("Template : {} [{}]", key, status);
                println!("Subject  : {}", active.subject);
                println!("Body     :\n{}", active.body);
            } else {
                println!("Email Templates (stored in system settings 'email_templates'):");
                for key in EMAIL_TEMPLATE_KEYS {
                    let def = default_email_template_by_key(key);
                    let custom = map
                        .and_then(|m| m.get(*key))
                        .and_then(|v| serde_json::from_value::<crate::core::email::EmailTemplate>(v.clone()).ok())
                        .filter(|t| !t.subject.trim().is_empty() || !t.body.trim().is_empty());

                    let (status, subject) = match custom {
                        Some(c) => (
                            "CUSTOM ",
                            if c.subject.trim().is_empty() {
                                def.subject
                            } else {
                                c.subject
                            },
                        ),
                        None => ("DEFAULT", def.subject),
                    };
                    println!("  - {:<17} [{}]  {}", key, status, subject);
                }
            }
        }
        EmailCommands::Set {
            template,
            subject,
            body,
            body_file,
        } => {
            if subject.is_none() && body.is_none() && body_file.is_none() {
                anyhow::bail!("Provide at least one of --subject, --body, or --body-file.");
            }
            let key = normalize_email_template_key(&template)?;
            let def = default_email_template_by_key(&key);

            let resolved_body = if let Some(path) = body_file {
                Some(fs::read_to_string(&path).map_err(|e| {
                    anyhow::anyhow!("Failed to read body file '{}': {}", path, e)
                })?)
            } else {
                body
            };

            let obj = settings
                .as_object_mut()
                .ok_or_else(|| anyhow::anyhow!("Invalid system settings object"))?;
            let tpl_map = obj
                .entry("email_templates".to_string())
                .or_insert_with(|| serde_json::json!({}))
                .as_object_mut()
                .ok_or_else(|| anyhow::anyhow!("Invalid email_templates object"))?;

            let existing = tpl_map
                .get(&key)
                .and_then(|v| serde_json::from_value::<crate::core::email::EmailTemplate>(v.clone()).ok())
                .unwrap_or(def);

            let next = crate::core::email::EmailTemplate {
                subject: subject.unwrap_or(existing.subject),
                body: resolved_body.unwrap_or(existing.body),
            };

            if next.subject.trim().is_empty() && next.body.trim().is_empty() {
                tpl_map.remove(&key);
            } else {
                tpl_map.insert(key.clone(), serde_json::to_value(&next)?);
            }

            obj.remove("runtime_env");
            obj.remove("smtp");
            crate::core::db::save_system_settings(&state.db, settings).await?;
            println!("\x1b[32m✓ Updated email template '{}'\x1b[0m", key);
            println!("Subject: {}", next.subject);
        }
        EmailCommands::Reset { template } => {
            let raw = template.trim().to_ascii_lowercase();
            let obj = settings
                .as_object_mut()
                .ok_or_else(|| anyhow::anyhow!("Invalid system settings object"))?;

            if raw == "all" {
                obj.insert("email_templates".to_string(), serde_json::json!({}));
                obj.remove("runtime_env");
                obj.remove("smtp");
                crate::core::db::save_system_settings(&state.db, settings).await?;
                println!("\x1b[32m✓ Reset all email templates to built-in defaults.\x1b[0m");
            } else {
                let key = normalize_email_template_key(&raw)?;
                if let Some(tpl_map) = obj
                    .get_mut("email_templates")
                    .and_then(|v| v.as_object_mut())
                {
                    tpl_map.remove(&key);
                }
                obj.remove("runtime_env");
                obj.remove("smtp");
                crate::core::db::save_system_settings(&state.db, settings).await?;
                println!(
                    "\x1b[32m✓ Reset email template '{}' to built-in default.\x1b[0m",
                    key
                );
            }
        }
    }

    Ok(())
}

async fn refresh_cache_cli(
    data_dir: &Path,
    db_url: Option<&str>,
    url: Option<&str>,
    token: Option<&str>,
) -> Result<()> {
    let base_url = match url.map(str::trim).filter(|s| !s.is_empty()) {
        Some(u) => u.trim_end_matches('/').to_string(),
        None => {
            let raw_host = Env::get_or("APP_HOST", "127.0.0.1");
            let host = match raw_host.trim() {
                "0.0.0.0" | "" => "127.0.0.1",
                "::" | "[::]" => "[::1]",
                other => other,
            };
            let port = Env::get_or("APP_PORT", "8085");
            format!("http://{}:{}", host, port.trim())
        }
    };

    let bearer_token = match token.map(str::trim).filter(|s| !s.is_empty()) {
        Some(t) => t.to_string(),
        None => {
            let state = AppState::new_with_db_url(data_dir, db_url).await?;
            let rows = state
                .db
                .fetch_all(
                    "SELECT `id`, `email`, `tokenKey` FROM `_admins` ORDER BY `created` ASC LIMIT 1",
                    &[],
                )
                .await?;
            let Some(admin) = rows.into_iter().next() else {
                anyhow::bail!(
                    "No admin account found in _admins. Create one with `padibase admin create` or pass --token."
                );
            };
            let id = crate::core::db::json_get_str(&admin, "id");
            let email = crate::core::db::json_get_str(&admin, "email");
            let token_key = crate::core::db::json_get_str(&admin, "tokenKey");
            crate::core::auth::create_jwt_with_key(
                &id,
                &email,
                "admin",
                None,
                1,
                if token_key.is_empty() {
                    None
                } else {
                    Some(token_key.as_str())
                },
            )?
        }
    };

    let endpoint = format!("{}/api/admins/cache/refresh", base_url);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()?;

    let resp = client
        .post(&endpoint)
        .bearer_auth(&bearer_token)
        .send()
        .await
        .map_err(|e| {
            anyhow!(
                "Could not reach running server at {}: {}. Make sure `padibase serve` is running.",
                endpoint,
                e
            )
        })?;

    let status = resp.status();
    let body_text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        anyhow::bail!(
            "Cache refresh failed (HTTP {}) at {}: {}",
            status,
            endpoint,
            body_text
        );
    }

    let cleared_functions = serde_json::from_str::<serde_json::Value>(&body_text)
        .ok()
        .and_then(|v| v.get("clearedFunctions").and_then(|c| c.as_u64()))
        .unwrap_or(0);

    println!(
        "\x1b[32m✓ Server cache refreshed at {} (schema, settings, cron, {} JS function(s) cleared, AI context synced).\x1b[0m",
        base_url, cleared_functions
    );
    Ok(())
}

#[derive(Subcommand)]
pub enum RealtimeCommands {
    /// Show Realtime SSE status for all tables or a specific table
    #[command(alias = "list")]
    Status {
        /// Optional table name (if omitted, lists all tables)
        table: Option<String>,
    },
    /// Enable Realtime SSE for a table or all tables (--all)
    On {
        /// Target table name (omit when using --all)
        table: Option<String>,
        /// Enable Realtime SSE on all tables
        #[arg(long, default_value_t = false)]
        all: bool,
    },
    /// Disable Realtime SSE for a table or all tables (--all)
    Off {
        /// Target table name (omit when using --all)
        table: Option<String>,
        /// Disable Realtime SSE on all tables
        #[arg(long, default_value_t = false)]
        all: bool,
    },
}

async fn handle_realtime_cli(state: &AppState, action: RealtimeCommands) -> Result<()> {
    match action {
        RealtimeCommands::Status { table } => {
            let collections = list_collections(&state.db).await?;
            let filtered: Vec<_> = match table.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                Some(name) => collections
                    .into_iter()
                    .filter(|c| c.name.eq_ignore_ascii_case(name) || c.id == name)
                    .collect(),
                None => collections,
            };
            if filtered.is_empty() {
                if let Some(name) = table {
                    anyhow::bail!("Table '{}' not found.", name);
                }
                println!("No tables found.");
                return Ok(());
            }
            println!("Realtime SSE status ({} table(s)):", filtered.len());
            for col in filtered {
                let badge = if col.realtime {
                    "\x1b[32mON\x1b[0m"
                } else {
                    "\x1b[90mOFF\x1b[0m"
                };
                println!("  - {:<32} [{}]", col.name, badge);
            }
            Ok(())
        }
        RealtimeCommands::On { table, all } => {
            set_realtime_cli(state, table.as_deref(), all, true).await
        }
        RealtimeCommands::Off { table, all } => {
            set_realtime_cli(state, table.as_deref(), all, false).await
        }
    }
}

async fn set_realtime_cli(
    state: &AppState,
    table: Option<&str>,
    all: bool,
    enabled: bool,
) -> Result<()> {
    let label = if enabled { "ON" } else { "OFF" };
    if all {
        let collections = list_collections(&state.db).await?;
        let mut updated_count = 0usize;
        for mut col in collections {
            if col.realtime != enabled {
                col.realtime = enabled;
                col.updated = chrono::Utc::now().to_rfc3339();
                save_collection_metadata(&state.db, &col).await?;
                updated_count += 1;
            }
        }
        println!(
            "\x1b[32m✓ Realtime SSE set to {} for {} table(s) (updated {}).\x1b[0m",
            label,
            list_collections(&state.db).await?.len(),
            updated_count
        );
        println!("Run `padibase refresh` so the running server reloads the updated settings.");
        return Ok(());
    }

    let Some(name) = table.map(str::trim).filter(|s| !s.is_empty()) else {
        anyhow::bail!(
            "Specify a table name or pass --all (e.g. `padibase realtime {} posts` or `padibase realtime {} --all`).",
            if enabled { "on" } else { "off" },
            if enabled { "on" } else { "off" }
        );
    };

    let Some(mut col) = get_collection_by_name_or_id(&state.db, name).await? else {
        anyhow::bail!("Table '{}' not found.", name);
    };
    col.realtime = enabled;
    col.updated = chrono::Utc::now().to_rfc3339();
    save_collection_metadata(&state.db, &col).await?;
    println!(
        "\x1b[32m✓ Realtime SSE set to {} for table '{}'.\x1b[0m",
        label, col.name
    );
    println!("Run `padibase refresh` so the running server reloads the updated settings.");
    Ok(())
}

#[derive(Subcommand)]
pub enum BlameableCommands {
    /// Show Blameable Behaviour (`created_by` / `updated_by`) status for all tables or a specific table
    #[command(alias = "list")]
    Status {
        /// Optional table name (if omitted, lists all tables)
        table: Option<String>,
    },
    /// Enable Blameable Behaviour for a table or all tables (--all)
    On {
        /// Target table name (omit when using --all)
        table: Option<String>,
        /// Enable Blameable Behaviour on all tables
        #[arg(long, default_value_t = false)]
        all: bool,
    },
    /// Disable Blameable Behaviour for a table or all tables (--all)
    Off {
        /// Target table name (omit when using --all)
        table: Option<String>,
        /// Disable Blameable Behaviour on all tables
        #[arg(long, default_value_t = false)]
        all: bool,
    },
}

async fn handle_blameable_cli(state: &AppState, action: BlameableCommands) -> Result<()> {
    match action {
        BlameableCommands::Status { table } => {
            let collections = list_collections(&state.db).await?;
            let filtered: Vec<_> = match table.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                Some(name) => collections
                    .into_iter()
                    .filter(|c| c.name.eq_ignore_ascii_case(name) || c.id == name)
                    .collect(),
                None => collections,
            };
            if filtered.is_empty() {
                if let Some(name) = table {
                    anyhow::bail!("Table '{}' not found.", name);
                }
                println!("No tables found.");
                return Ok(());
            }
            println!("Blameable Behaviour status ({} table(s)):", filtered.len());
            for col in filtered {
                let badge = if col.blameable {
                    "\x1b[32mON\x1b[0m"
                } else {
                    "\x1b[90mOFF\x1b[0m"
                };
                println!("  - {:<32} [{}]", col.name, badge);
            }
            Ok(())
        }
        BlameableCommands::On { table, all } => {
            set_blameable_cli(state, table.as_deref(), all, true).await
        }
        BlameableCommands::Off { table, all } => {
            set_blameable_cli(state, table.as_deref(), all, false).await
        }
    }
}

async fn set_blameable_cli(
    state: &AppState,
    table: Option<&str>,
    all: bool,
    enabled: bool,
) -> Result<()> {
    let label = if enabled { "ON" } else { "OFF" };
    if all {
        let collections = list_collections(&state.db).await?;
        let total = collections.len();
        let mut updated_count = 0usize;
        for mut col in collections {
            if col.blameable != enabled {
                col.blameable = enabled;
                col.updated = chrono::Utc::now().to_rfc3339();
                save_collection_metadata(&state.db, &col).await?;
                updated_count += 1;
            }
        }
        println!(
            "\x1b[32m✓ Blameable Behaviour set to {} for {} table(s) (updated {}).\x1b[0m",
            label, total, updated_count
        );
        println!("Run `padibase refresh` so the running server reloads the updated settings.");
        return Ok(());
    }

    let Some(name) = table.map(str::trim).filter(|s| !s.is_empty()) else {
        anyhow::bail!(
            "Specify a table name or pass --all (e.g. `padibase blameable {} posts` or `padibase blameable {} --all`).",
            if enabled { "on" } else { "off" },
            if enabled { "on" } else { "off" }
        );
    };

    let Some(mut col) = get_collection_by_name_or_id(&state.db, name).await? else {
        anyhow::bail!("Table '{}' not found.", name);
    };
    col.blameable = enabled;
    col.updated = chrono::Utc::now().to_rfc3339();
    save_collection_metadata(&state.db, &col).await?;
    println!(
        "\x1b[32m✓ Blameable Behaviour set to {} for table '{}'.\x1b[0m",
        label, col.name
    );
    println!("Run `padibase refresh` so the running server reloads the updated settings.");
    Ok(())
}

// ============================================================================
// Extended CLI Commands: Table, Admin, Record, Backup, SQL, Fn, Settings
// ============================================================================

#[derive(Subcommand)]
pub enum TableCommands {
    /// List all registered tables with type, realtime, blameable, and column count
    List,
    /// Introspect physical database tables and sync metadata into `_tables`
    Sync,
    /// Show physical database indexes (`PRIMARY`, `UNIQUE`, `INDEX`) for a table
    Indexes {
        /// Table name or ID
        table: String,
    },
    /// View or update API access rules for a table (`list`, `view`, `create`, `update`, `delete`, `all`)
    Rules {
        #[command(subcommand)]
        action: TableRulesCommands,
    },
    /// Rename a table (system tables and `users` cannot be renamed)
    Rename {
        /// Current table name or ID
        old_name: String,
        /// New table name
        new_name: String,
    },
    /// Permanently delete a table and drop its SQL table (system tables and `users` cannot be deleted)
    Delete {
        /// Table name or ID
        table: String,
        /// Confirm permanent deletion without prompting
        #[arg(long, default_value_t = false)]
        yes: bool,
    },
}

#[derive(Subcommand)]
pub enum TableRulesCommands {
    /// Show current access rules for a table
    Get {
        /// Table name or ID
        table: String,
    },
    /// Update one or more access rules on a table
    Set {
        /// Table name or ID
        table: String,
        #[arg(long)]
        list: Option<String>,
        #[arg(long)]
        view: Option<String>,
        #[arg(long)]
        create: Option<String>,
        #[arg(long)]
        update: Option<String>,
        #[arg(long)]
        delete: Option<String>,
        #[arg(long)]
        all: Option<String>,
    },
}

fn require_dev_mode(command_name: &str) -> Result<()> {
    if !Env::is_development() {
        let current_env = Env::get_or("APP_ENV", "production");
        anyhow::bail!(
            "Refusing to run '{}': this command is strictly disabled outside development mode (APP_ENV='{}'). Set APP_ENV=development to use it.",
            command_name,
            current_env
        );
    }
    Ok(())
}

async fn handle_table_cli(state: &AppState, action: TableCommands) -> Result<()> {
    match action {
        TableCommands::List => {
            let cols = list_collections(&state.db).await?;
            println!("Tables ({}):", cols.len());
            for c in cols {
                let kind = if c.collection_type == crate::core::schema::CollectionType::Auth {
                    "auth"
                } else {
                    "base"
                };
                let rt = if c.realtime { "ON" } else { "OFF" };
                let bl = if c.blameable { "ON" } else { "OFF" };
                println!(
                    "  - {:<30} [{:<4}] cols={:<2} realtime={:<3} blameable={:<3}",
                    c.name,
                    kind,
                    c.schema.len(),
                    rt,
                    bl
                );
            }
            Ok(())
        }
        TableCommands::Sync => {
            let synced = crate::core::db::sync_existing_tables(&state.db).await?;
            let _ = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await;
            println!(
                "\x1b[32m✓ Synchronized {} table(s) from database.\x1b[0m",
                synced.len()
            );
            for t in synced {
                println!("  - {}", t);
            }
            println!("Run `padibase refresh` so the running server reloads the updated schema.");
            Ok(())
        }
        TableCommands::Indexes { table } => {
            let col = get_collection_by_name_or_id(&state.db, &table)
                .await?
                .ok_or_else(|| anyhow!("Table '{}' not found.", table))?;
            let indexes = crate::core::db::introspect_table_indexes(&state.db, &col.name).await?;
            println!("Indexes for '{}' ({}):", col.name, indexes.len());
            for idx in indexes {
                let kind = if idx.primary {
                    "PRIMARY"
                } else if idx.unique {
                    "UNIQUE"
                } else {
                    "INDEX"
                };
                println!("  - [{:<7}] {:<36} ({})", kind, idx.name, idx.columns.join(", "));
            }
            Ok(())
        }
        TableCommands::Rules { action } => match action {
            TableRulesCommands::Get { table } => {
                let col = get_collection_by_name_or_id(&state.db, &table)
                    .await?
                    .ok_or_else(|| anyhow!("Table '{}' not found.", table))?;
                println!("Access rules for '{}':", col.name);
                println!("  listRule   : {}", col.list_rule.as_deref().unwrap_or("(public)"));
                println!("  viewRule   : {}", col.view_rule.as_deref().unwrap_or("(public)"));
                println!("  createRule : {}", col.create_rule.as_deref().unwrap_or("(auth)"));
                println!("  updateRule : {}", col.update_rule.as_deref().unwrap_or("(auth)"));
                println!("  deleteRule : {}", col.delete_rule.as_deref().unwrap_or("(auth)"));
                println!("  allRule    : {}", col.all_rule.as_deref().unwrap_or("(inherit listRule)"));
                Ok(())
            }
            TableRulesCommands::Set {
                table,
                list,
                view,
                create,
                update,
                delete,
                all,
            } => {
                require_dev_mode("padibase table rules set")?;
                let mut col = get_collection_by_name_or_id(&state.db, &table)
                    .await?
                    .ok_or_else(|| anyhow!("Table '{}' not found.", table))?;
                let mut changed = false;
                if let Some(v) = list { col.list_rule = Some(v); changed = true; }
                if let Some(v) = view { col.view_rule = Some(v); changed = true; }
                if let Some(v) = create { col.create_rule = Some(v); changed = true; }
                if let Some(v) = update { col.update_rule = Some(v); changed = true; }
                if let Some(v) = delete { col.delete_rule = Some(v); changed = true; }
                if let Some(v) = all { col.all_rule = Some(v); changed = true; }
                if !changed {
                    anyhow::bail!("Provide at least one rule flag (--list, --view, --create, --update, --delete, --all).");
                }
                col.updated = chrono::Utc::now().to_rfc3339();
                save_collection_metadata(&state.db, &col).await?;
                println!("\x1b[32m✓ Updated access rules for '{}'.\x1b[0m", col.name);
                println!("Run `padibase refresh` so the running server reloads the updated rules.");
                Ok(())
            }
        },
        TableCommands::Rename { old_name, new_name } => {
            require_dev_mode("padibase table rename")?;
            let col = get_collection_by_name_or_id(&state.db, &old_name)
                .await?
                .ok_or_else(|| anyhow!("Table '{}' not found.", old_name))?;
            if col.name.starts_with('_') || col.name.eq_ignore_ascii_case("users") {
                anyhow::bail!("System tables and 'users' cannot be renamed.");
            }
            let target = new_name.trim().to_lowercase();
            if !is_safe_identifier(&target) {
                anyhow::bail!("Invalid new table name '{}'.", target);
            }
            let renamed = crate::core::db::rename_collection(&state.db, &col.id, &target).await?;
            let _ = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await;
            println!("\x1b[32m✓ Renamed table '{}' -> '{}'.\x1b[0m", col.name, renamed.name);
            println!("Run `padibase refresh` so the running server reloads the updated schema.");
            Ok(())
        }
        TableCommands::Delete { table, yes } => {
            require_dev_mode("padibase table delete")?;
            let col = get_collection_by_name_or_id(&state.db, &table)
                .await?
                .ok_or_else(|| anyhow!("Table '{}' not found.", table))?;
            if col.name.starts_with('_') || col.name.eq_ignore_ascii_case("users") {
                anyhow::bail!("System tables and 'users' cannot be deleted.");
            }
            if !yes {
                anyhow::bail!("Pass --yes to permanently drop table '{}'.", col.name);
            }
            crate::core::db::delete_collection(&state.db, &col.id).await?;
            let _ = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await;
            println!("\x1b[32m✓ Deleted table '{}'.\x1b[0m", col.name);
            println!("Run `padibase refresh` so the running server reloads the updated schema.");
            Ok(())
        }
    }
}

async fn handle_admin_cli(state: &AppState, action: AdminCommands) -> Result<()> {
    match action {
        AdminCommands::Create { email, password } => {
            if let Err(e) = crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await {
                tracing::warn!("⚠️  Could not sync AI context in .agents/: {}", e);
            }
            state.create_admin(&email, &password).await?;
            println!("\x1b[32m✓ Successfully created admin account: {}\x1b[0m", email);
            Ok(())
        }
        AdminCommands::List => {
            let rows = state
                .db
                .fetch_all("SELECT `id`, `email`, `created` FROM `_admins` ORDER BY `created` ASC", &[])
                .await?;
            let settings = crate::core::db::get_system_settings(&state.db).await.unwrap_or_else(|_| serde_json::json!({}));
            println!("Super Admins ({}):", rows.len());
            for r in rows {
                let id = crate::core::db::json_get_str(&r, "id");
                let email = crate::core::db::json_get_str(&r, "email");
                let two_fa = settings
                    .get("admin_totp")
                    .and_then(|m| m.get(&id))
                    .and_then(|e| e.get("enabled"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                println!(
                    "  - {:<32} id={} 2FA={}",
                    email,
                    id,
                    if two_fa { "ON" } else { "OFF" }
                );
            }
            Ok(())
        }
        AdminCommands::Delete { target } => {
            require_dev_mode("padibase admin delete")?;
            let rows = state
                .db
                .fetch_all("SELECT `id`, `email` FROM `_admins`", &[])
                .await?;
            if rows.len() <= 1 {
                anyhow::bail!("Cannot delete the last remaining super admin account.");
            }
            let Some(found) = rows.into_iter().find(|r| {
                crate::core::db::json_get_str(r, "id") == target
                    || crate::core::db::json_get_str(r, "email").eq_ignore_ascii_case(&target)
            }) else {
                anyhow::bail!("Admin '{}' not found.", target);
            };
            let id = crate::core::db::json_get_str(&found, "id");
            let email = crate::core::db::json_get_str(&found, "email");
            state
                .db
                .execute("DELETE FROM `_admins` WHERE `id` = ?", &[Val::from(&id)])
                .await?;
            println!("\x1b[32m✓ Deleted admin account '{}' ({}).\x1b[0m", email, id);
            Ok(())
        }
        AdminCommands::Passwd { email, password } => {
            if password.len() < 8 {
                anyhow::bail!("Password must be at least 8 characters.");
            }
            let hash = crate::core::auth::hash_password(&password)?;
            let new_tk = uuid::Uuid::new_v4().to_string();
            let now = chrono::Utc::now().to_rfc3339();
            let (affected, _) = state
                .db
                .execute(
                    "UPDATE `_admins` SET `passwordHash` = ?, `tokenKey` = ?, `updated` = ? WHERE `email` = ?",
                    &[Val::from(hash), Val::from(new_tk), Val::from(now), Val::from(email.trim())],
                )
                .await?;
            if affected == 0 {
                anyhow::bail!("Admin '{}' not found.", email);
            }
            println!("\x1b[32m✓ Password updated for '{}' (active sessions revoked).\x1b[0m", email);
            Ok(())
        }
        AdminCommands::TwoFa { action, target } => {
            let rows = state
                .db
                .fetch_all("SELECT `id`, `email` FROM `_admins`", &[])
                .await?;
            let Some(found) = rows.into_iter().find(|r| {
                crate::core::db::json_get_str(r, "id") == target
                    || crate::core::db::json_get_str(r, "email").eq_ignore_ascii_case(&target)
            }) else {
                anyhow::bail!("Admin '{}' not found.", target);
            };
            let id = crate::core::db::json_get_str(&found, "id");
            let email = crate::core::db::json_get_str(&found, "email");
            let mut settings = crate::core::db::get_system_settings(&state.db).await?;
            match action.trim().to_ascii_lowercase().as_str() {
                "status" => {
                    let enabled = settings
                        .get("admin_totp")
                        .and_then(|m| m.get(&id))
                        .and_then(|e| e.get("enabled"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    println!("Admin '{}' ({}) 2FA: {}", email, id, if enabled { "ON" } else { "OFF" });
                    Ok(())
                }
                "disable" | "off" => {
                    if let Some(obj) = settings.as_object_mut() {
                        if let Some(m) = obj.get_mut("admin_totp").and_then(|v| v.as_object_mut()) {
                            m.remove(&id);
                        }
                        if let Some(p) = obj.get_mut("admin_totp_pending").and_then(|v| v.as_object_mut()) {
                            p.remove(&id);
                        }
                        obj.remove("runtime_env");
                        obj.remove("smtp");
                    }
                    crate::core::db::save_system_settings(&state.db, settings).await?;
                    println!("\x1b[32m✓ Disabled 2FA for admin '{}' ({}).\x1b[0m", email, id);
                    println!("Run `padibase refresh` so the running server reloads the updated settings.");
                    Ok(())
                }
                other => anyhow::bail!("Unknown 2FA action '{}'. Use 'status' or 'disable'.", other),
            }
        }
    }
}

#[derive(Subcommand)]
pub enum RecordCommands {
    /// List records in a table
    List {
        table: String,
        #[arg(long)]
        filter: Option<String>,
        #[arg(long)]
        sort: Option<String>,
        #[arg(long, default_value_t = 20)]
        limit: i64,
    },
    /// Get a single record by ID
    Get {
        table: String,
        id: String,
    },
    /// Create a record from a JSON object string
    Create {
        table: String,
        #[arg(long)]
        json: String,
    },
    /// Update a record by ID from a JSON object string
    Update {
        table: String,
        id: String,
        #[arg(long)]
        json: String,
    },
    /// Delete a record by ID
    Delete {
        table: String,
        id: String,
    },
}

async fn handle_record_cli(state: &AppState, action: RecordCommands) -> Result<()> {
    require_dev_mode("padibase record")?;
    match action {
        RecordCommands::List { table, filter, sort, limit } => {
            let col = get_collection_by_name_or_id(&state.db, &table)
                .await?
                .ok_or_else(|| anyhow!("Table '{}' not found.", table))?;
            let res = crate::core::record::list_records_with_options(
                &state.db,
                &col,
                1,
                limit,
                sort.as_deref(),
                filter.as_deref(),
                None,
                None,
                false,
            )
            .await?;
            println!("{}", serde_json::to_string_pretty(&res.items)?);
            Ok(())
        }
        RecordCommands::Get { table, id } => {
            let col = get_collection_by_name_or_id(&state.db, &table)
                .await?
                .ok_or_else(|| anyhow!("Table '{}' not found.", table))?;
            let rec = crate::core::record::get_record_raw(&state.db, &col, &id)
                .await?
                .ok_or_else(|| anyhow!("Record '{}' not found in '{}'.", id, col.name))?;
            println!("{}", serde_json::to_string_pretty(&rec)?);
            Ok(())
        }
        RecordCommands::Create { table, json } => {
            let col = get_collection_by_name_or_id(&state.db, &table)
                .await?
                .ok_or_else(|| anyhow!("Table '{}' not found.", table))?;
            let payload: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&json)?;
            let rec = crate::core::record::create_record(&state.db, &col, payload).await?;
            println!("{}", serde_json::to_string_pretty(&rec)?);
            Ok(())
        }
        RecordCommands::Update { table, id, json } => {
            let col = get_collection_by_name_or_id(&state.db, &table)
                .await?
                .ok_or_else(|| anyhow!("Table '{}' not found.", table))?;
            let payload: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&json)?;
            let rec = crate::core::record::update_record(&state.db, &col, &id, payload).await?;
            println!("{}", serde_json::to_string_pretty(&rec)?);
            Ok(())
        }
        RecordCommands::Delete { table, id } => {
            let col = get_collection_by_name_or_id(&state.db, &table)
                .await?
                .ok_or_else(|| anyhow!("Table '{}' not found.", table))?;
            let deleted = crate::core::record::delete_record(&state.db, &col, &id).await?;
            if !deleted {
                anyhow::bail!("Record '{}' not found in '{}'.", id, col.name);
            }
            println!("\x1b[32m✓ Deleted record '{}' from '{}'.\x1b[0m", id, col.name);
            Ok(())
        }
    }
}

async fn local_server_url_and_admin_jwt(state: &AppState) -> Result<(String, String)> {
    let raw_host = Env::get_or("APP_HOST", "127.0.0.1");
    let host = match raw_host.trim() {
        "0.0.0.0" | "" => "127.0.0.1",
        "::" | "[::]" => "[::1]",
        other => other,
    };
    let port = Env::get_or("APP_PORT", "8085");
    let base_url = format!("http://{}:{}", host, port.trim());
    let rows = state
        .db
        .fetch_all(
            "SELECT `id`, `email`, `tokenKey` FROM `_admins` ORDER BY `created` ASC LIMIT 1",
            &[],
        )
        .await?;
    let Some(admin) = rows.into_iter().next() else {
        anyhow::bail!("No admin account found in _admins. Create one with `padibase admin create`.");
    };
    let id = crate::core::db::json_get_str(&admin, "id");
    let email = crate::core::db::json_get_str(&admin, "email");
    let tk = crate::core::db::json_get_str(&admin, "tokenKey");
    let token = crate::core::auth::create_jwt_with_key(
        &id,
        &email,
        "admin",
        None,
        1,
        if tk.is_empty() { None } else { Some(tk.as_str()) },
    )?;
    Ok((base_url, token))
}

#[derive(Subcommand)]
pub enum BackupCommands {
    /// List available backup archives on the running server
    List,
    /// Create a new backup archive on the running server
    Create,
    /// Restore a backup archive by filename on the running server
    Restore {
        filename: String,
    },
}

async fn handle_backup_cli(state: &AppState, action: BackupCommands) -> Result<()> {
    let (base_url, token) = local_server_url_and_admin_jwt(state).await?;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()?;
    let resp = match action {
        BackupCommands::List => {
            client
                .get(format!("{}/api/backups", base_url))
                .bearer_auth(&token)
                .send()
                .await?
        }
        BackupCommands::Create => {
            client
                .post(format!("{}/api/backups", base_url))
                .bearer_auth(&token)
                .send()
                .await?
        }
        BackupCommands::Restore { filename } => {
            client
                .post(format!("{}/api/backups/{}/restore", base_url, filename))
                .bearer_auth(&token)
                .send()
                .await?
        }
    };
    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        anyhow::bail!("Backup command failed (HTTP {}): {}", status, body);
    }
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body) {
        println!("{}", serde_json::to_string_pretty(&json)?);
    } else {
        println!("{}", body);
    }
    Ok(())
}

async fn handle_sql_cli(state: &AppState, query: &str, execute: bool) -> Result<()> {
    require_dev_mode("padibase sql")?;
    let trimmed = query.trim();
    if trimmed.is_empty() {
        anyhow::bail!("SQL query cannot be empty.");
    }
    if execute {
        let (affected, _) = state.db.execute(trimmed, &[]).await?;
        println!("\x1b[32m✓ Executed successfully ({} row(s) affected).\x1b[0m", affected);
    } else {
        let rows = state.db.fetch_all(trimmed, &[]).await?;
        println!("{}", serde_json::to_string_pretty(&rows)?);
    }
    Ok(())
}

#[derive(Subcommand)]
pub enum FnCommands {
    /// List all JS functions in ./padi_functions/
    List,
    /// Regenerate .agents/skills/padibase/ docs and padi_functions/padibase.d.ts
    #[command(name = "sync-types")]
    SyncTypes,
    /// Invoke/test a JS function via the running server
    Test {
        name: String,
        #[arg(long)]
        body: Option<String>,
    },
}

async fn handle_fn_cli(state: &AppState, action: FnCommands) -> Result<()> {
    match action {
        FnCommands::List => {
            let fns = list_functions(&state.functions_dir)?;
            println!("JS Functions ({}):", fns.len());
            for f in fns {
                println!("  - {:<32} ({})", f.name, f.route.as_deref().unwrap_or("/api/fn/..."));
            }
            Ok(())
        }
        FnCommands::SyncTypes => {
            crate::core::functions::sync_ai_context(&state.db, &state.functions_dir).await?;
            println!("\x1b[32m✓ Synced .agents/skills/padibase/ docs and padi_functions/padibase.d.ts.\x1b[0m");
            Ok(())
        }
        FnCommands::Test { name, body } => {
            require_dev_mode("padibase fn test")?;
            let (base_url, token) = local_server_url_and_admin_jwt(state).await?;
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(60))
                .build()?;
            let mut req = client
                .post(format!("{}/api/functions/test/{}", base_url, name.trim_start_matches('/')))
                .bearer_auth(&token);
            if let Some(raw) = body {
                req = req.header("Content-Type", "application/json").body(raw);
            }
            let resp = req.send().await?;
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                anyhow::bail!("Function test failed (HTTP {}): {}", status, text);
            }
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                println!("{}", text);
            }
            Ok(())
        }
    }
}

#[derive(Subcommand)]
pub enum SettingsCommands {
    /// Print current system settings JSON
    Get,
    /// Set a top-level system setting key (e.g. `padibase settings set appName "My App"`)
    Set {
        key: String,
        value: String,
    },
}

async fn handle_settings_cli(state: &AppState, action: SettingsCommands) -> Result<()> {
    match action {
        SettingsCommands::Get => {
            let settings = crate::core::db::get_system_settings(&state.db).await?;
            println!("{}", serde_json::to_string_pretty(&settings)?);
            Ok(())
        }
        SettingsCommands::Set { key, value } => {
            require_dev_mode("padibase settings set")?;
            let mut settings = crate::core::db::get_system_settings(&state.db).await?;
            let parsed_val = serde_json::from_str::<serde_json::Value>(&value)
                .unwrap_or_else(|_| serde_json::Value::String(value));
            if let Some(obj) = settings.as_object_mut() {
                obj.insert(key.clone(), parsed_val);
                obj.remove("runtime_env");
                obj.remove("smtp");
            }
            crate::core::db::save_system_settings(&state.db, settings).await?;
            println!("\x1b[32m✓ Updated setting '{}'.\x1b[0m", key);
            println!("Run `padibase refresh` so the running server reloads the updated settings.");
            Ok(())
        }
    }
}
