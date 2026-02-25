use crate::config::Config;
use crate::exchange::ExchangeState;
use crate::exchange::state::perpetuals::{
    Asset, AssetContext, FundingRate, MarginTableEntry,
};
use crate::exchange::state::spot::{SpotAssetContext, Token, TradingPair};
use anyhow::Result;
use std::sync::Arc;
use std::time::Duration;

pub struct RestPoller {
    state: Arc<ExchangeState>,
    config: Arc<Config>,
    client: reqwest::Client,
}

impl RestPoller {
    pub fn new(state: Arc<ExchangeState>, config: Arc<Config>) -> Self {
        Self {
            state,
            config,
            client: reqwest::Client::new(),
        }
    }

    /// Spawns all polling tasks. Does not block — each runs independently.
    pub async fn start(&self) {
        // Do initial fetches of critical metadata before starting periodic polls
        if let Err(e) = self.poll_meta().await {
            tracing::error!("Initial meta poll failed: {e}");
        }
        if let Err(e) = self.poll_meta_and_asset_ctxs().await {
            tracing::error!("Initial metaAndAssetCtxs poll failed: {e}");
        }
        if let Err(e) = self.poll_spot_meta().await {
            tracing::error!("Initial spotMeta poll failed: {e}");
        }
        if let Err(e) = self.poll_spot_meta_and_asset_ctxs().await {
            tracing::error!("Initial spotMetaAndAssetCtxs poll failed: {e}");
        }
        if let Err(e) = self.poll_predicted_fundings().await {
            tracing::error!("Initial predictedFundings poll failed: {e}");
        }
        if let Err(e) = self.poll_max_market_order_ntls().await {
            tracing::error!("Initial maxMarketOrderNtls poll failed: {e}");
        }
        if let Err(e) = self.poll_perps_at_oi_cap().await {
            tracing::error!("Initial perpsAtOiCap poll failed: {e}");
        }
        if let Err(e) = self.poll_perp_deploy_auction().await {
            tracing::error!("Initial perpDeployAuction poll failed: {e}");
        }
        if let Err(e) = self.poll_spot_pair_auction().await {
            tracing::error!("Initial spotPairAuction poll failed: {e}");
        }
        if let Err(e) = self.poll_perp_dexs().await {
            tracing::error!("Initial perpDexs poll failed: {e}");
        }
        if let Err(e) = self.poll_perp_categories().await {
            tracing::error!("Initial perpCategories poll failed: {e}");
        }
        if let Err(e) = self.poll_funding_history().await {
            tracing::error!("Initial fundingHistory poll failed: {e}");
        }

        // Spawn periodic tasks
        self.spawn_poll("meta", self.config.polling.meta_secs, |p| {
            Box::pin(async move { p.poll_meta().await })
        });
        self.spawn_poll(
            "metaAndAssetCtxs",
            self.config.polling.meta_and_asset_ctxs_secs,
            |p| Box::pin(async move { p.poll_meta_and_asset_ctxs().await }),
        );
        self.spawn_poll("spotMeta", self.config.polling.spot_meta_secs, |p| {
            Box::pin(async move { p.poll_spot_meta().await })
        });
        self.spawn_poll(
            "spotMetaAndAssetCtxs",
            self.config.polling.spot_meta_and_asset_ctxs_secs,
            |p| Box::pin(async move { p.poll_spot_meta_and_asset_ctxs().await }),
        );
        self.spawn_poll(
            "predictedFundings",
            self.config.polling.predicted_fundings_secs,
            |p| Box::pin(async move { p.poll_predicted_fundings().await }),
        );
        self.spawn_poll(
            "maxMarketOrderNtls",
            self.config.polling.max_market_order_ntls_secs,
            |p| Box::pin(async move { p.poll_max_market_order_ntls().await }),
        );
        self.spawn_poll(
            "perpsAtOiCap",
            self.config.polling.perps_at_oi_cap_secs,
            |p| Box::pin(async move { p.poll_perps_at_oi_cap().await }),
        );
        self.spawn_poll(
            "perpDeployAuction",
            self.config.polling.perp_deploy_auction_secs,
            |p| Box::pin(async move { p.poll_perp_deploy_auction().await }),
        );
        self.spawn_poll(
            "spotPairAuction",
            self.config.polling.spot_pair_auction_secs,
            |p| Box::pin(async move { p.poll_spot_pair_auction().await }),
        );
        self.spawn_poll(
            "perpDexs",
            self.config.polling.perp_dexs_secs,
            |p| Box::pin(async move { p.poll_perp_dexs().await }),
        );
        self.spawn_poll(
            "perpDexStatus",
            self.config.polling.perp_dex_status_secs,
            |p| Box::pin(async move { p.poll_perp_dex_status().await }),
        );
        self.spawn_poll(
            "perpDexLimits",
            self.config.polling.perp_dex_limits_secs,
            |p| Box::pin(async move { p.poll_perp_dex_limits().await }),
        );
        self.spawn_poll(
            "perpCategories",
            self.config.polling.perp_categories_secs,
            |p| Box::pin(async move { p.poll_perp_categories().await }),
        );
        self.spawn_poll(
            "fundingHistory",
            self.config.polling.funding_history_secs,
            |p| Box::pin(async move { p.poll_funding_history().await }),
        );
    }

    fn spawn_poll<F>(&self, name: &'static str, interval_secs: u64, f: F)
    where
        F: Fn(Arc<RestPoller>) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send>>
            + Send
            + Sync
            + 'static,
    {
        let poller = Arc::new(RestPoller {
            state: self.state.clone(),
            config: self.config.clone(),
            client: self.client.clone(),
        });
        tokio::spawn(async move {
            let interval = Duration::from_secs(interval_secs);
            loop {
                tokio::time::sleep(interval).await;
                if let Err(e) = f(poller.clone()).await {
                    tracing::warn!("Poll {name} failed: {e}");
                }
            }
        });
    }

    async fn post_info(&self, body: serde_json::Value) -> Result<serde_json::Value> {
        let url = format!("{}/info", self.config.hyperliquid.rest_url());
        let resp = self.client.post(&url).json(&body).send().await?;
        let json = resp.json::<serde_json::Value>().await?;
        Ok(json)
    }

    // ── Perpetuals Meta ─────────────────────────────────────────

    async fn poll_meta(&self) -> Result<()> {
        let resp = self
            .post_info(serde_json::json!({"type": "meta"}))
            .await?;

        // Parse universe
        if let Some(universe_arr) = resp.get("universe").and_then(|u| u.as_array()) {
            let assets: Vec<Asset> = universe_arr
                .iter()
                .filter_map(|a| serde_json::from_value(a.clone()).ok())
                .collect();
            *self.state.perpetuals.universe.write().unwrap() = assets;
        }

        // Parse margin tables: [[id, table], ...]
        if let Some(tables) = resp.get("marginTables").and_then(|t| t.as_array()) {
            let entries: Vec<MarginTableEntry> = tables
                .iter()
                .filter_map(|t| serde_json::from_value(t.clone()).ok())
                .collect();
            *self.state.perpetuals.margin_tables.write().unwrap() = entries;
        }

        // Parse collateral token
        if let Some(ct) = resp.get("collateralToken").and_then(|c| c.as_u64()) {
            *self.state.perpetuals.collateral_token.write().unwrap() = ct;
        }

        tracing::debug!("Polled meta successfully");
        Ok(())
    }

    async fn poll_meta_and_asset_ctxs(&self) -> Result<()> {
        let resp = self
            .post_info(serde_json::json!({"type": "metaAndAssetCtxs"}))
            .await?;

        // Response is [meta, [assetCtx, ...]]
        let arr = resp
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("metaAndAssetCtxs: not an array"))?;

        // Update universe from meta part
        if let Some(meta) = arr.first() {
            if let Some(universe_arr) = meta.get("universe").and_then(|u| u.as_array()) {
                let assets: Vec<Asset> = universe_arr
                    .iter()
                    .filter_map(|a| serde_json::from_value(a.clone()).ok())
                    .collect();
                *self.state.perpetuals.universe.write().unwrap() = assets;
            }
            if let Some(tables) = meta.get("marginTables").and_then(|t| t.as_array()) {
                let entries: Vec<MarginTableEntry> = tables
                    .iter()
                    .filter_map(|t| serde_json::from_value(t.clone()).ok())
                    .collect();
                *self.state.perpetuals.margin_tables.write().unwrap() = entries;
            }
            if let Some(ct) = meta.get("collateralToken").and_then(|c| c.as_u64()) {
                *self.state.perpetuals.collateral_token.write().unwrap() = ct;
            }
        }

        // Update asset contexts
        if let Some(ctxs_val) = arr.get(1) {
            if let Some(ctxs_arr) = ctxs_val.as_array() {
                let contexts: Vec<AssetContext> = ctxs_arr
                    .iter()
                    .filter_map(|c| serde_json::from_value(c.clone()).ok())
                    .collect();
                *self.state.perpetuals.asset_contexts.write().unwrap() = contexts;
            }
        }

        tracing::debug!("Polled metaAndAssetCtxs successfully");
        Ok(())
    }

    async fn poll_perp_dexs(&self) -> Result<()> {
        let resp = self
            .post_info(serde_json::json!({"type": "perpDexs"}))
            .await?;
        *self.state.perpetuals.dexs.write().unwrap() = resp;
        tracing::debug!("Polled perpDexs successfully");
        Ok(())
    }

    async fn poll_perp_categories(&self) -> Result<()> {
        let resp = self
            .post_info(serde_json::json!({"type": "perpCategories"}))
            .await?;
        *self.state.perpetuals.categories.write().unwrap() = resp;
        tracing::debug!("Polled perpCategories successfully");
        Ok(())
    }

    async fn poll_predicted_fundings(&self) -> Result<()> {
        let resp = self
            .post_info(serde_json::json!({"type": "predictedFundings"}))
            .await?;
        *self.state.perpetuals.predicted_fundings.write().unwrap() = resp;
        tracing::debug!("Polled predictedFundings successfully");
        Ok(())
    }

    async fn poll_perps_at_oi_cap(&self) -> Result<()> {
        let resp = self
            .post_info(serde_json::json!({"type": "perpsAtOpenInterestCap"}))
            .await?;
        if let Some(arr) = resp.as_array() {
            let coins: Vec<String> = arr
                .iter()
                .filter_map(|c| c.as_str().map(|s| s.to_string()))
                .collect();
            *self.state.perpetuals.oi_capped_coins.write().unwrap() = coins;
        }
        tracing::debug!("Polled perpsAtOpenInterestCap successfully");
        Ok(())
    }

    async fn poll_perp_deploy_auction(&self) -> Result<()> {
        let resp = self
            .post_info(serde_json::json!({"type": "perpDeployAuctionStatus"}))
            .await?;
        *self.state.perpetuals.perp_deploy_auction.write().unwrap() = resp;
        tracing::debug!("Polled perpDeployAuctionStatus successfully");
        Ok(())
    }

    async fn poll_perp_dex_status(&self) -> Result<()> {
        // perpDexStatus requires a dex name — we need to know which dexs exist.
        // If dexs is null or not a list, skip.
        let dexs_val = self.state.perpetuals.dexs.read().unwrap().clone();
        if let Some(dexs_arr) = dexs_val.as_array() {
            let mut statuses = std::collections::HashMap::new();
            for dex in dexs_arr {
                if let Some(name) = dex.get("name").and_then(|n| n.as_str()) {
                    let resp = self
                        .post_info(serde_json::json!({"type": "perpDexStatus", "dex": name}))
                        .await?;
                    statuses.insert(name.to_string(), resp);
                }
            }
            *self.state.perpetuals.dex_status.write().unwrap() = statuses;
            tracing::debug!("Polled perpDexStatus for {} dexs", dexs_arr.len());
        }
        Ok(())
    }

    async fn poll_perp_dex_limits(&self) -> Result<()> {
        let dexs_val = self.state.perpetuals.dexs.read().unwrap().clone();
        if let Some(dexs_arr) = dexs_val.as_array() {
            let mut limits = std::collections::HashMap::new();
            for dex in dexs_arr {
                if let Some(name) = dex.get("name").and_then(|n| n.as_str()) {
                    let resp = self
                        .post_info(serde_json::json!({"type": "perpDexLimits", "dex": name}))
                        .await?;
                    limits.insert(name.to_string(), resp);
                }
            }
            *self.state.perpetuals.dex_limits.write().unwrap() = limits;
            tracing::debug!("Polled perpDexLimits for {} dexs", dexs_arr.len());
        }
        Ok(())
    }

    async fn poll_funding_history(&self) -> Result<()> {
        let now = chrono::Utc::now().timestamp_millis() as u64;
        let one_day_ago = now.saturating_sub(86_400_000);

        for coin in &self.config.coins {
            let resp = self
                .post_info(serde_json::json!({
                    "type": "fundingHistory",
                    "coin": coin,
                    "startTime": one_day_ago,
                    "endTime": now,
                }))
                .await?;
            if let Ok(rates) = serde_json::from_value::<Vec<FundingRate>>(resp) {
                self.state
                    .perpetuals
                    .funding_history
                    .write()
                    .unwrap()
                    .insert(coin.clone(), rates);
            }
        }
        tracing::debug!("Polled fundingHistory for {} coins", self.config.coins.len());
        Ok(())
    }

    // ── Market Data ─────────────────────────────────────────────

    async fn poll_max_market_order_ntls(&self) -> Result<()> {
        let resp = self
            .post_info(serde_json::json!({"type": "maxMarketOrderNtls"}))
            .await?;
        *self.state.market_data.max_market_order_ntls.write().unwrap() = resp;
        tracing::debug!("Polled maxMarketOrderNtls successfully");
        Ok(())
    }

    // ── Spot Meta ───────────────────────────────────────────────

    async fn poll_spot_meta(&self) -> Result<()> {
        let resp = self
            .post_info(serde_json::json!({"type": "spotMeta"}))
            .await?;

        if let Some(tokens_arr) = resp.get("tokens").and_then(|t| t.as_array()) {
            let tokens: Vec<Token> = tokens_arr
                .iter()
                .filter_map(|t| serde_json::from_value(t.clone()).ok())
                .collect();
            *self.state.spot.tokens.write().unwrap() = tokens;
        }

        if let Some(universe_arr) = resp.get("universe").and_then(|u| u.as_array()) {
            let pairs: Vec<TradingPair> = universe_arr
                .iter()
                .filter_map(|p| serde_json::from_value(p.clone()).ok())
                .collect();
            *self.state.spot.universe.write().unwrap() = pairs;
        }

        tracing::debug!("Polled spotMeta successfully");
        Ok(())
    }

    async fn poll_spot_meta_and_asset_ctxs(&self) -> Result<()> {
        let resp = self
            .post_info(serde_json::json!({"type": "spotMetaAndAssetCtxs"}))
            .await?;

        let arr = resp
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("spotMetaAndAssetCtxs: not an array"))?;

        // Update tokens + universe from meta part
        if let Some(meta) = arr.first() {
            if let Some(tokens_arr) = meta.get("tokens").and_then(|t| t.as_array()) {
                let tokens: Vec<Token> = tokens_arr
                    .iter()
                    .filter_map(|t| serde_json::from_value(t.clone()).ok())
                    .collect();
                *self.state.spot.tokens.write().unwrap() = tokens;
            }
            if let Some(universe_arr) = meta.get("universe").and_then(|u| u.as_array()) {
                let pairs: Vec<TradingPair> = universe_arr
                    .iter()
                    .filter_map(|p| serde_json::from_value(p.clone()).ok())
                    .collect();
                *self.state.spot.universe.write().unwrap() = pairs;
            }
        }

        // Update spot asset contexts
        if let Some(ctxs_val) = arr.get(1) {
            if let Some(ctxs_arr) = ctxs_val.as_array() {
                let contexts: Vec<SpotAssetContext> = ctxs_arr
                    .iter()
                    .filter_map(|c| serde_json::from_value(c.clone()).ok())
                    .collect();
                *self.state.spot.spot_asset_contexts.write().unwrap() = contexts;
            }
        }

        tracing::debug!("Polled spotMetaAndAssetCtxs successfully");
        Ok(())
    }

    async fn poll_spot_pair_auction(&self) -> Result<()> {
        let resp = self
            .post_info(serde_json::json!({"type": "spotPairDeployAuctionStatus"}))
            .await?;
        *self.state.spot.spot_pair_auction.write().unwrap() = resp;
        tracing::debug!("Polled spotPairDeployAuctionStatus successfully");
        Ok(())
    }
}
