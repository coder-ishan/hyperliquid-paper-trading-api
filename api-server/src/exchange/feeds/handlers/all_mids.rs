use crate::exchange::ExchangeState;
use anyhow::Result;
use std::sync::Arc;

/// Handle `allMids` WSS channel messages.
/// Format: {"channel":"allMids","data":{"mids":{"BTC":"100000.5","ETH":"3500.2",...}}}
pub fn handle(state: &Arc<ExchangeState>, data: &serde_json::Value) -> Result<()> {
    let mids = data
        .get("mids")
        .and_then(|m| m.as_object())
        .ok_or_else(|| anyhow::anyhow!("allMids: missing mids object"))?;

    let mut map = state.market_data.mid_prices.write().unwrap();
    for (coin, price) in mids {
        if let Some(px) = price.as_str() {
            map.insert(coin.clone(), px.to_string());
        }
    }

    Ok(())
}
