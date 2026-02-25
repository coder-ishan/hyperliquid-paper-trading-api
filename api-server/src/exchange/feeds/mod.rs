pub mod handlers;
pub mod poller;
pub mod wss;

use crate::config::Config;
use crate::exchange::ExchangeState;
use std::sync::Arc;

/// Starts all data feeds (WSS + REST polling).
pub async fn start_feeds(state: Arc<ExchangeState>, config: Arc<Config>) {
    let wss_state = state.clone();
    let wss_config = config.clone();
    tokio::spawn(async move {
        let client = wss::WssClient::new(wss_state, wss_config);
        client.run().await;
    });

    let poller = poller::RestPoller::new(state, config);
    poller.start().await;
}
