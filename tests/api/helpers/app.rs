use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use chrono::{DateTime, TimeZone, Utc};
use dreamday_backend::app::{AppState, build_router};
use dreamday_backend::config::{Config, S3Config};
use dreamday_backend::infra::clock::FakeClock;
use dreamday_backend::infra::cpu_limiter::CpuLimiter;
use dreamday_backend::infra::mailer::{Email, FakeMailer};
use dreamday_backend::infra::storage::FakeStorage;
use dreamday_backend::shared::crypto::SecretKey;
use secrecy::SecretString;
use sqlx::PgPool;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio_util::task::TaskTracker;

use super::constants::{APP_URL, CPU_SLOTS, CPU_WAIT, ENCRYPTION_KEY, HMAC_KEY, MEDIA_PUBLIC_URL};

pub(crate) struct TestApp {
    pub(crate) router: Router,
    pub(crate) clock: Arc<FakeClock>,
    pub(crate) mailer: Arc<FakeMailer>,
    pub(crate) db: PgPool,
    pub(crate) storage: Arc<FakeStorage>,
    background_tasks: TaskTracker,
    cpu_slots: Arc<Semaphore>,
}

pub(crate) fn get_start_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 15, 9, 0, 0).unwrap()
}

pub(crate) fn build_test_app(db: PgPool) -> TestApp {
    let clock = Arc::new(FakeClock::new(get_start_time()));
    let mailer = Arc::new(FakeMailer::default());
    let background_tasks = TaskTracker::new();
    let storage = Arc::new(FakeStorage::default());
    let cpu_slots = Arc::new(Semaphore::new(CPU_SLOTS));
    let state = AppState {
        config: Arc::new(Config {
            port: 0,
            database_url: SecretString::from(""),
            app_url: APP_URL.to_string(),
            media_public_url: MEDIA_PUBLIC_URL.to_string(),
            smtp_url: SecretString::from(""),
            smtp_from: String::new(),
            data_encryption_key: SecretKey::from_base64(ENCRYPTION_KEY).unwrap(),
            data_hmac_key: SecretKey::from_base64(HMAC_KEY).unwrap(),
            s3: S3Config {
                endpoint: String::new(),
                public_endpoint: String::new(),
                region: String::new(),
                access_key_id: String::new(),
                secret_access_key: SecretString::from(""),
                public_bucket: String::new(),
                private_bucket: String::new(),
            },
        }),
        clock: clock.clone(),
        db: db.clone(),
        mailer: mailer.clone(),
        background_tasks: background_tasks.clone(),
        cpu_limiter: CpuLimiter::new(cpu_slots.clone(), CPU_WAIT),
        storage: storage.clone(),
    };

    TestApp {
        router: build_router(state),
        clock,
        mailer,
        db,
        storage,
        background_tasks,
        cpu_slots,
    }
}

impl TestApp {
    pub(crate) async fn occupy_every_cpu_slot(&self) -> OwnedSemaphorePermit {
        self.cpu_slots
            .clone()
            .acquire_many_owned(CPU_SLOTS as u32)
            .await
            .unwrap()
    }

    pub(crate) async fn wait_for_emails(&self, count: usize) -> Vec<Email> {
        for _ in 0..100 {
            let sent = self.mailer.sent();
            if sent.len() >= count {
                return sent;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("expected {count} emails, got {}", self.mailer.sent().len());
    }

    pub(crate) fn count_background_tasks(&self) -> usize {
        self.background_tasks.len()
    }

    pub(crate) async fn finish_background_tasks(&self) -> Vec<Email> {
        self.background_tasks.close();
        self.background_tasks.wait().await;
        self.background_tasks.reopen();
        self.mailer.sent()
    }
}
