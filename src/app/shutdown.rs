use tokio_util::task::TaskTracker;

pub(super) async fn drain(_background_tasks: &TaskTracker) {}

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
}
