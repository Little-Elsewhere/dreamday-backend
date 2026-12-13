mod constants;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

use crate::infra::db::constants::{DB_ACQUIRE_TIMEOUT, MAX_CONNECTIONS};

pub(crate) async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(DB_ACQUIRE_TIMEOUT)
        .connect(database_url)
        .await
}

pub(crate) async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!().run(pool).await
}
