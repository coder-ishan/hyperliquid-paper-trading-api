use crate::config::Config;
use crate::exchange::ExchangeState;
use crate::exchange::feeds::handlers;
use anyhow::Result;
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;
use std::time::Duration;
use tokio_tungstenite::{connect_async, tungstenite::Message};

pub struct WssClient {
    state: Arc<ExchangeState>,
    config: Arc<Config>,
}

impl WssClient {
    pub fn new(state: Arc<ExchangeState>, config: Arc<Config>) -> Self {
        Self { state, config }
    }

    /// Main loop: connect → subscribe → read → on disconnect: reconnect
    pub async fn run(&self) {
        loop {
            tracing::info!("WSS: connecting to {}", self.config.hyperliquid.wss_url());
            match self.connect_and_run().await {
                Ok(()) => tracing::warn!("WSS: connection closed, reconnecting..."),
                Err(e) => tracing::error!("WSS: error: {e}, reconnecting..."),
            }
            tokio::time::sleep(Duration::from_secs(self.config.wss.reconnect_delay_secs)).await;
        }
    }

    async fn connect_and_run(&self) -> Result<()> {
        let (ws_stream, _) = connect_async(self.config.hyperliquid.wss_url()).await?;
        let (mut write, mut read) = ws_stream.split();

        tracing::info!("WSS: connected, subscribing...");

        // 1. allMids
        if self.config.wss.subscribe_all_mids {
            let msg = subscribe_msg("allMids", serde_json::json!(true));
            write.send(Message::Text(msg.into())).await?;
        }

        // 2. activeAssetCtx for each configured coin
        if self.config.wss.subscribe_asset_ctx {
            for coin in &self.config.coins {
                let msg =
                    subscribe_msg("activeAssetCtx", serde_json::json!({"coin": coin}));
                write.send(Message::Text(msg.into())).await?;
            }
        }

        // 3. l2Book for each configured coin
        if self.config.wss.subscribe_l2_book {
            for coin in &self.config.coins {
                let msg = subscribe_msg("l2Book", serde_json::json!({"coin": coin}));
                write.send(Message::Text(msg.into())).await?;
            }
        }

        // 4. trades for each configured coin
        if self.config.wss.subscribe_trades {
            for coin in &self.config.coins {
                let msg = subscribe_msg("trades", serde_json::json!({"coin": coin}));
                write.send(Message::Text(msg.into())).await?;
            }
        }

        // 5. candle for each coin × each interval
        if self.config.wss.subscribe_candles {
            for coin in &self.config.coins {
                for interval in &self.config.wss.candle_intervals {
                    let msg = subscribe_msg(
                        "candle",
                        serde_json::json!({"coin": coin, "interval": interval}),
                    );
                    write.send(Message::Text(msg.into())).await?;
                }
            }
        }

        let sub_count = self.subscription_count();
        tracing::info!("WSS: subscribed to {sub_count} channels");

        // Read loop
        while let Some(msg) = read.next().await {
            let msg = msg?;
            match msg {
                Message::Text(text) => {
                    if let Err(e) = self.handle_message(&text) {
                        tracing::warn!("WSS: message handling error: {e}");
                    }
                }
                Message::Ping(data) => {
                    write.send(Message::Pong(data)).await?;
                }
                Message::Close(_) => {
                    tracing::info!("WSS: received close frame");
                    break;
                }
                _ => {}
            }
        }

        Ok(())
    }

    fn handle_message(&self, text: &str) -> Result<()> {
        let msg: serde_json::Value = serde_json::from_str(text)?;

        let channel = msg
            .get("channel")
            .and_then(|c| c.as_str())
            .unwrap_or("");

        let data = match msg.get("data") {
            Some(d) => d,
            None => return Ok(()), // heartbeat or other non-data message
        };

        match channel {
            "allMids" => handlers::all_mids::handle(&self.state, data)?,
            "activeAssetCtx" => handlers::asset_ctx::handle(&self.state, data)?,
            "l2Book" => handlers::l2_book::handle(&self.state, data)?,
            "trades" => handlers::trades::handle(&self.state, data)?,
            "candle" => handlers::candle::handle(&self.state, data)?,
            "" => {} // subscription confirmation or heartbeat
            other => tracing::trace!("WSS: unknown channel: {other}"),
        }

        Ok(())
    }

    fn subscription_count(&self) -> usize {
        let mut count = 0;
        let coins = self.config.coins.len();
        if self.config.wss.subscribe_all_mids {
            count += 1;
        }
        if self.config.wss.subscribe_asset_ctx {
            count += coins;
        }
        if self.config.wss.subscribe_l2_book {
            count += coins;
        }
        if self.config.wss.subscribe_trades {
            count += coins;
        }
        if self.config.wss.subscribe_candles {
            count += coins * self.config.wss.candle_intervals.len();
        }
        count
    }
}

fn subscribe_msg(channel: &str, payload: serde_json::Value) -> String {
    let mut sub = serde_json::Map::new();
    sub.insert("type".to_string(), serde_json::Value::String(channel.to_string()));
    if let serde_json::Value::Object(map) = payload {
        for (k, v) in map {
            sub.insert(k, v);
        }
    }
    serde_json::json!({
        "method": "subscribe",
        "subscription": sub,
    })
    .to_string()
}
