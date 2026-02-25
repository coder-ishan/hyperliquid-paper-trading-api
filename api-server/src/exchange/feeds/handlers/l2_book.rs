use crate::exchange::ExchangeState;
use crate::exchange::state::market_data::{Level, OrderBook};
use anyhow::Result;
use std::sync::Arc;

/// Handle `l2Book` WSS channel messages.
/// Format: {"channel":"l2Book","data":{"coin":"BTC","time":1234,"levels":[[bids],[asks]]}}
pub fn handle(state: &Arc<ExchangeState>, data: &serde_json::Value) -> Result<()> {
    let coin = data
        .get("coin")
        .and_then(|c| c.as_str())
        .ok_or_else(|| anyhow::anyhow!("l2Book: missing coin"))?
        .to_string();

    let time = data
        .get("time")
        .and_then(|t| t.as_u64())
        .unwrap_or(0);

    let levels_arr = data
        .get("levels")
        .and_then(|l| l.as_array())
        .ok_or_else(|| anyhow::anyhow!("l2Book: missing levels array"))?;

    let bids = parse_levels(levels_arr.first())?;
    let asks = parse_levels(levels_arr.get(1))?;

    let book = OrderBook {
        coin: coin.clone(),
        time,
        levels: (bids, asks),
    };

    state
        .market_data
        .order_books
        .write()
        .unwrap()
        .insert(coin, book);

    Ok(())
}

fn parse_levels(val: Option<&serde_json::Value>) -> Result<Vec<Level>> {
    let arr = val
        .and_then(|v| v.as_array())
        .unwrap_or(&Vec::new())
        .clone();

    let mut levels = Vec::with_capacity(arr.len());
    for entry in &arr {
        let px = entry
            .get("px")
            .and_then(|p| p.as_str())
            .unwrap_or("0")
            .to_string();
        let sz = entry
            .get("sz")
            .and_then(|s| s.as_str())
            .unwrap_or("0")
            .to_string();
        let n = entry.get("n").and_then(|n| n.as_u64()).unwrap_or(0);
        levels.push(Level { px, sz, n });
    }
    Ok(levels)
}
