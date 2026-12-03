use std::error::Error;

use dreamday_backend::app;
use dreamday_backend::shared::config::Config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    app::telemetry::init();

    let config = Config::from_env().unwrap_or_else(|error| {
        eprintln!("configuration error: {error}");
        std::process::exit(1);
    });

    app::run(config).await
}
