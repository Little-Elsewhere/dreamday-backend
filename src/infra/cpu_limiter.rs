mod error;

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Semaphore;

pub(crate) use error::CpuLimitError;

#[derive(Debug, Clone)]
pub struct CpuLimiter {
    semaphore: Arc<Semaphore>,
    max_wait: Duration,
}

impl CpuLimiter {
    pub fn new(semaphore: Arc<Semaphore>, max_wait: Duration) -> CpuLimiter {
        CpuLimiter {
            semaphore,
            max_wait,
        }
    }

    pub(crate) async fn run<T, F>(&self, task: F) -> Result<T, CpuLimitError>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let permit = tokio::time::timeout(self.max_wait, self.semaphore.clone().acquire_owned())
            .await
            .map_err(|_| CpuLimitError::Busy)?
            .expect("the CPU semaphore is never closed");
        let result = tokio::task::spawn_blocking(move || {
            let result = task();
            drop(permit);
            result
        })
        .await?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use tokio::sync::oneshot;

    use super::*;

    const MAX_WAIT: Duration = Duration::from_secs(5);

    fn limiter_with_one_slot() -> (CpuLimiter, Arc<Semaphore>) {
        let semaphore = Arc::new(Semaphore::new(1));
        (CpuLimiter::new(semaphore.clone(), MAX_WAIT), semaphore)
    }

    #[tokio::test]
    async fn a_task_runs_when_a_slot_is_free() {
        let (limiter, _) = limiter_with_one_slot();

        let result = limiter.run(|| 2 + 2).await;

        assert_eq!(result.unwrap(), 4);
    }

    #[tokio::test(start_paused = true)]
    async fn a_task_is_refused_when_no_slot_frees_up_in_time() {
        let (limiter, semaphore) = limiter_with_one_slot();
        let _taken = semaphore.acquire_owned().await.unwrap();

        let result = limiter.run(|| 2 + 2).await;

        assert!(matches!(result, Err(CpuLimitError::Busy)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_task_waits_for_a_slot_freed_within_the_wait() {
        let (limiter, semaphore) = limiter_with_one_slot();
        let taken = semaphore.acquire_owned().await.unwrap();

        let (result, ()) = tokio::join!(limiter.run(|| 2 + 2), async {
            tokio::time::sleep(MAX_WAIT / 2).await;
            drop(taken);
        });

        assert_eq!(result.unwrap(), 4);
    }

    #[tokio::test]
    async fn a_slot_stays_taken_until_the_task_ends_even_if_the_caller_gives_up() {
        let (limiter, semaphore) = limiter_with_one_slot();
        let (started_tx, started_rx) = oneshot::channel();
        let (finish_tx, finish_rx) = std::sync::mpsc::channel::<()>();
        let mut caller = Box::pin(limiter.run(move || {
            started_tx.send(()).unwrap();
            finish_rx.recv().unwrap();
        }));

        tokio::select! {
            _ = &mut caller => panic!("the task finished before it was released"),
            started = started_rx => started.unwrap(),
        }
        drop(caller);

        assert_eq!(semaphore.available_permits(), 0);
        finish_tx.send(()).unwrap();
        let freed = tokio::time::timeout(Duration::from_secs(1), semaphore.acquire()).await;
        assert!(freed.is_ok(), "the slot is given back once the task ends");
    }
}
