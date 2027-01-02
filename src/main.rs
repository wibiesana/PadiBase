use std::io::{IsTerminal, Write};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

fn main() {
    // Windows defaults the main thread stack to 1 MB, which unoptimized debug builds
    // (clap parser + async CLI futures) can exceed. Match Linux/macOS with an 8 MB
    // virtual stack (pages are committed lazily on demand).
    let handle = std::thread::Builder::new()
        .name("padibase-main".to_string())
        .stack_size(8 * 1024 * 1024)
        .spawn(|| {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .thread_stack_size(4 * 1024 * 1024)
                .build()
                .expect("Failed to initialize Tokio runtime");
            rt.block_on(async_main());
        })
        .expect("Failed to spawn main thread");

    if let Err(payload) = handle.join() {
        std::panic::resume_unwind(payload);
    }
}

async fn async_main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "PadiBase=info,tower_http=warn".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Global panic hook so any unexpected task panic is logged clearly instead of failing silently
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let location = panic_info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".to_string());
        let msg = if let Some(s) = panic_info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = panic_info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "unknown panic payload".to_string()
        };
        tracing::error!("🚨 PANIC caught at {}: {}", location, msg);
        default_hook(panic_info);
    }));

    if let Err(err) = Box::pin(PadiBase::run_cli()).await {
        tracing::error!("Fatal error: {:#}", err);

        PadiBase::core::env::Env::ensure_loaded();
        if PadiBase::core::env::Env::is_development() {
            let db_driver = PadiBase::core::env::Env::get_or("DB_DRIVER", "sqlite");
            let db_host = PadiBase::core::env::Env::get_or("DB_HOST", "-");
            let db_port = PadiBase::core::env::Env::get_or("DB_PORT", "-");
            let db_database = PadiBase::core::env::Env::get_or("DB_DATABASE", "-");

            eprintln!("\n==================================================");
            eprintln!(" PadiBase Startup Error (APP_ENV=development)");
            eprintln!("==================================================");
            eprintln!("Error      : {:#}", err);
            eprintln!("DB_DRIVER  : {}", db_driver);
            eprintln!("DB_HOST    : {}", db_host);
            eprintln!("DB_PORT    : {}", db_port);
            eprintln!("DB_DATABASE: {}", db_database);
            eprintln!("==================================================\n");

            // Best-effort dev log file next to the app so the error is preserved even if the window closes
            let log_path = std::path::Path::new("dev_error.log");
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(log_path)
            {
                let ts = chrono::Utc::now().to_rfc3339();
                let _ = writeln!(
                    file,
                    "[{}] ERROR: {:#} | DB_DRIVER={} DB_HOST={} DB_PORT={} DB_DATABASE={}",
                    ts, err, db_driver, db_host, db_port, db_database
                );
                eprintln!("Saved error log to {}", log_path.display());
            }

            if std::io::stdin().is_terminal() {
                eprint!("Press Enter to exit...");
                let _ = std::io::stderr().flush();
                let mut line = String::new();
                let _ = std::io::stdin().read_line(&mut line);
            }
        }

        std::process::exit(1);
    }
}
