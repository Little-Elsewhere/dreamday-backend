use tokio::signal;
use tokio_util::task::TaskTracker;

use crate::app::constants::SHUTDOWN_DRAIN_TIMEOUT;

pub(super) async fn wait_for_signal() {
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

pub(super) async fn drain(background_tasks: &TaskTracker) {
    tracing::info!("waiting for background tasks to finish");
    background_tasks.close();
    if tokio::time::timeout(SHUTDOWN_DRAIN_TIMEOUT, background_tasks.wait())
        .await
        .is_err()
    {
        tracing::warn!(
            unfinished = background_tasks.len(),
            "gave up waiting for background tasks"
        );
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn drain_waits_for_background_tasks_to_finish() {
        let background_tasks = TaskTracker::new();
        let finished = Arc::new(AtomicBool::new(false));
        let flag = finished.clone();
        background_tasks.spawn(async move {
            tokio::time::sleep(Duration::from_secs(5)).await;
            flag.store(true, Ordering::SeqCst);
        });

        drain(&background_tasks).await;

        assert!(finished.load(Ordering::SeqCst));
    }

    #[tokio::test(start_paused = true)]
    async fn drain_gives_up_after_the_drain_timeout() {
        let background_tasks = TaskTracker::new();
        background_tasks.spawn(tokio::time::sleep(Duration::from_secs(60)));
        let started = tokio::time::Instant::now();

        drain(&background_tasks).await;

        assert_eq!(started.elapsed(), SHUTDOWN_DRAIN_TIMEOUT);
    }
}
