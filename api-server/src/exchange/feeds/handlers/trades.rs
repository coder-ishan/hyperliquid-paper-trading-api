use crate::exchange::ExchangeState;
use crate::exchange::state::market_data::Trade;
use anyhow::Result;
use std::sync::Arc;

const MAX_RECENT_TRADES: usize = 100;

/// Handle `trades` WSS channel messages.
/// Format: {"channel":"trades","data":[{"coin":"BTC","side":"B","px":"100000","sz":"0.1",...}]}
pub fn handle(state: &Arc<ExchangeState>, data: &serde_json::Value) -> Result<()> {
    let trades_arr = data
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("trades: data is not an array"))?;

    let mut recent = state.market_data.recent_trades.write().unwrap();

    for trade_val in trades_arr {
        let trade: Trade = serde_json::from_value(trade_val.clone())?;
        let coin = trade.coin.clone();

        let coin_trades = recent.entry(coin).or_insert_with(Vec::new);
        coin_trades.push(trade);

        // Keep only last MAX_RECENT_TRADES
        if coin_trades.len() > MAX_RECENT_TRADES {
            let drain_count = coin_trades.len() - MAX_RECENT_TRADES;
            coin_trades.drain(..drain_count);
        }
    }

    Ok(())
}
