use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{DateTime, TimeZone, Utc};
use dreamday_backend::app::{AppState, build_router};
use dreamday_backend::config::Config;
use dreamday_backend::infra::clock::FakeClock;
use dreamday_backend::infra::mailer::{Email, FakeMailer};
use dreamday_backend::shared::crypto::SecretKey;
use http_body_util::BodyExt;
use secrecy::SecretString;
use serde_json::Value;
use sqlx::PgPool;
use tokio_util::task::TaskTracker;
use tower::ServiceExt;

const ENCRYPTION_KEY: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
const HMAC_KEY: &str = "AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=";

pub(crate) const APP_URL: &str = "http://dreamday.test";

pub(crate) struct TestApp {
    pub(crate) router: Router,
    pub(crate) clock: Arc<FakeClock>,
    pub(crate) mailer: Arc<FakeMailer>,
    pub(crate) db: PgPool,
}

pub(crate) struct TestResponse {
    pub(crate) status: StatusCode,
    pub(crate) body: Vec<u8>,
}

impl TestResponse {
    pub(crate) fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }
}

pub(crate) fn get_start_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 15, 9, 0, 0).unwrap()
}

pub(crate) fn build_test_app(db: PgPool) -> TestApp {
    let clock = Arc::new(FakeClock::new(get_start_time()));
    let mailer = Arc::new(FakeMailer::default());
    let state = AppState {
        config: Arc::new(Config {
            port: 0,
            database_url: SecretString::from(""),
            app_url: APP_URL.to_string(),
            smtp_url: SecretString::from(""),
            smtp_from: String::new(),
            data_encryption_key: SecretKey::from_base64(ENCRYPTION_KEY).unwrap(),
            data_hmac_key: SecretKey::from_base64(HMAC_KEY).unwrap(),
        }),
        clock: clock.clone(),
        db: db.clone(),
        mailer: mailer.clone(),
        background_tasks: TaskTracker::new(),
    };

    TestApp {
        router: build_router(state),
        clock,
        mailer,
        db,
    }
}

impl TestApp {
    pub(crate) async fn get(&self, path: &str) -> TestResponse {
        let request = Request::builder().uri(path).body(Body::empty()).unwrap();
        self.send(request).await
    }

    pub(crate) async fn post_json(&self, path: &str, locale: &str, body: Value) -> TestResponse {
        let request = Request::builder()
            .method("POST")
            .uri(path)
            .header("content-type", "application/json")
            .header("accept-language", locale)
            .body(Body::from(body.to_string()))
            .unwrap();
        self.send(request).await
    }

    pub(crate) async fn post_raw(
        &self,
        path: &str,
        content_type: Option<&str>,
        body: &str,
    ) -> TestResponse {
        let mut builder = Request::builder().method("POST").uri(path);
        if let Some(content_type) = content_type {
            builder = builder.header("content-type", content_type);
        }
        let request = builder.body(Body::from(body.to_string())).unwrap();
        self.send(request).await
    }

    async fn send(&self, request: Request<Body>) -> TestResponse {
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        TestResponse {
            status,
            body: body.to_vec(),
        }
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
}
