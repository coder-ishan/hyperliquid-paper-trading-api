mod config;
mod error;
mod exchange;
mod server;
mod types;

use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    // Load config
    let config = Arc::new(config::Config::load("../config.yaml")?);
    tracing::info!(
        "Loaded config: {} coins, {} candle intervals",
        config.coins.len(),
        config.wss.candle_intervals.len()
    );

    // Initialize exchange state
    let state = Arc::new(exchange::ExchangeState::new());

    // Start data feeds (WSS + REST polling)
    let feed_state = state.clone();
    let feed_config = config.clone();
    tokio::spawn(async move {
        exchange::feeds::start_feeds(feed_state, feed_config).await;
    });

    // Start HTTP server (blocks until shutdown)
    server::start_server(state, &config.server.host, config.server.port).await?;

    Ok(())
}
