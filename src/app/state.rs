use std::sync::Arc;

use sqlx::PgPool;
use tokio_util::task::TaskTracker;

use crate::config::Config;
use crate::infra::clock::Clock;
use crate::infra::mailer::Mailer;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub clock: Arc<dyn Clock>,
    pub db: PgPool,
    pub mailer: Arc<dyn Mailer>,
    pub background_tasks: TaskTracker,
}
