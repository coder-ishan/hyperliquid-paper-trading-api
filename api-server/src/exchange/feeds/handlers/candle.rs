use crate::exchange::ExchangeState;
use crate::exchange::state::market_data::Candle;
use anyhow::Result;
use std::sync::Arc;

const MAX_CANDLES: usize = 1000;

/// Handle `candle` WSS channel messages.
/// Format: {"channel":"candle","data":{"s":"BTC","i":"1m","t":...,"T":...,"o":...,...}}
pub fn handle(state: &Arc<ExchangeState>, data: &serde_json::Value) -> Result<()> {
    let candle: Candle = serde_json::from_value(data.clone())?;

    // Key: "COIN:interval"
    let key = format!("{}:{}", candle.s, candle.i);

    let mut candles_map = state.market_data.candles.write().unwrap();
    let candles = candles_map.entry(key).or_insert_with(Vec::new);

    // Update existing candle with same open time, or append new one
    if let Some(existing) = candles.iter_mut().find(|c| c.t == candle.t) {
        *existing = candle;
    } else {
        candles.push(candle);
        if candles.len() > MAX_CANDLES {
            candles.drain(..candles.len() - MAX_CANDLES);
        }
    }

    Ok(())
}
