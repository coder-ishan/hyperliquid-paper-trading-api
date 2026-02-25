use crate::exchange::ExchangeState;
use crate::exchange::state::perpetuals::AssetContext;
use anyhow::Result;
use std::sync::Arc;

/// Handle `activeAssetCtx` WSS channel messages.
/// These arrive per-coin and update the corresponding asset context in the vec.
/// Format: {"channel":"activeAssetCtx","data":{"coin":"BTC","ctx":{...}}}
pub fn handle(state: &Arc<ExchangeState>, data: &serde_json::Value) -> Result<()> {
    let coin = data
        .get("coin")
        .and_then(|c| c.as_str())
        .ok_or_else(|| anyhow::anyhow!("activeAssetCtx: missing coin"))?;

    let ctx_val = data
        .get("ctx")
        .ok_or_else(|| anyhow::anyhow!("activeAssetCtx: missing ctx"))?;

    let ctx: AssetContext = serde_json::from_value(ctx_val.clone())?;

    // Find and update the matching asset context by index.
    // The asset_contexts vec is parallel to the universe vec.
    let universe = state.perpetuals.universe.read().unwrap();
    let idx = universe.iter().position(|a| a.name == coin);
    drop(universe);

    if let Some(idx) = idx {
        let mut contexts = state.perpetuals.asset_contexts.write().unwrap();
        if idx < contexts.len() {
            contexts[idx] = ctx;
        }
    }

    Ok(())
}
