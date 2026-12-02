use std::error::Error;
use std::net::SocketAddr;
use std::sync::Arc;

use dreamday_backend::build_router;
use dreamday_backend::shared::clock::SystemClock;
use dreamday_backend::shared::config::Config;
use dreamday_backend::shared::db;
use dreamday_backend::shared::mailer::SmtpMailer;
use dreamday_backend::shared::state::AppState;
use secrecy::ExposeSecret;
use tokio::net::TcpListener;
use tokio::signal;
use tokio_util::task::TaskTracker;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt::init();

    let config = match Config::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("configuration error: {error}");
            std::process::exit(1);
        }
    };

    let mailer = SmtpMailer::new(config.smtp_url.expose_secret(), &config.smtp_from)?;
    let pool = db::connect(config.database_url.expose_secret()).await?;
    db::migrate(&pool).await?;
    tracing::info!("database migrations are up to date");

    let address = SocketAddr::from(([0, 0, 0, 0], config.port));
    let background_tasks = TaskTracker::new();
    let state = AppState {
        config: Arc::new(config),
        clock: Arc::new(SystemClock),
        db: pool,
        mailer: Arc::new(mailer),
        background_tasks: background_tasks.clone(),
    };

    let listener = TcpListener::bind(address).await?;
    tracing::info!(%address, "listening");

    axum::serve(listener, build_router(state))
        .with_graceful_shutdown(wait_for_shutdown_signal())
        .await?;

    tracing::info!("waiting for background tasks to finish");
    background_tasks.close();
    background_tasks.wait().await;

    Ok(())
}

async fn wait_for_shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("the Ctrl+C handler can be installed");
    };
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("the SIGTERM handler can be installed")
            .recv()
            .await;
    };

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received");
}
