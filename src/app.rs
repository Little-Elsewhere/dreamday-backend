mod constants;
mod middleware;
mod router;
mod shutdown;
mod state;
pub mod telemetry;

use std::error::Error;
use std::net::SocketAddr;
use std::num::NonZero;
use std::sync::Arc;

use secrecy::ExposeSecret;
use tokio::net::TcpListener;
use tokio::sync::Semaphore;
use tokio_util::task::TaskTracker;

use crate::app::constants::{CPU_WAIT_TIMEOUT, MAX_CPU_SLOTS};
use crate::config::Config;
use crate::infra::clock::SystemClock;
use crate::infra::cpu_limiter::CpuLimiter;
use crate::infra::db;
use crate::infra::mailer::SmtpMailer;
use crate::infra::storage::S3Storage;

pub use router::build_router;
pub use state::AppState;

pub async fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let mailer = SmtpMailer::new(config.smtp_url.expose_secret(), &config.smtp_from)?;
    let storage = S3Storage::new(&config.s3);
    let pool = db::connect(config.database_url.expose_secret()).await?;
    db::migrate(&pool).await?;
    tracing::info!("database migrations are up to date");

    let address = SocketAddr::from(([0, 0, 0, 0], config.port));
    let background_tasks = TaskTracker::new();
    let cpu_slots = std::thread::available_parallelism()
        .map_or(1, NonZero::get)
        .min(MAX_CPU_SLOTS);
    let state = AppState {
        config: Arc::new(config),
        clock: Arc::new(SystemClock),
        db: pool,
        mailer: Arc::new(mailer),
        background_tasks: background_tasks.clone(),
        cpu_limiter: CpuLimiter::new(Arc::new(Semaphore::new(cpu_slots)), CPU_WAIT_TIMEOUT),
        storage: Arc::new(storage),
    };

    let listener = TcpListener::bind(address).await?;
    tracing::info!(%address, "listening");

    axum::serve(listener, build_router(state))
        .with_graceful_shutdown(shutdown::wait_for_signal())
        .await?;

    shutdown::drain(&background_tasks).await;
    Ok(())
}
