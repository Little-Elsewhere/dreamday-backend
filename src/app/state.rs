use std::sync::Arc;

use sqlx::PgPool;
use tokio_util::task::TaskTracker;

use crate::shared::clock::Clock;
use crate::shared::config::Config;
use crate::shared::mailer::Mailer;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub clock: Arc<dyn Clock>,
    pub db: PgPool,
    pub mailer: Arc<dyn Mailer>,
    pub background_tasks: TaskTracker,
}
