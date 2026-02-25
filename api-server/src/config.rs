use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub server: ServerConfig,
    pub hyperliquid: HyperliquidConfig,
    pub wss: WssConfig,
    pub polling: PollingConfig,
    pub coins: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct HyperliquidConfig {
    pub mainnet_rest: String,
    pub mainnet_wss: String,
    pub testnet_rest: String,
    pub testnet_wss: String,
    pub use_testnet: bool,
}

impl HyperliquidConfig {
    pub fn rest_url(&self) -> &str {
        if self.use_testnet {
            &self.testnet_rest
        } else {
            &self.mainnet_rest
        }
    }

    pub fn wss_url(&self) -> &str {
        if self.use_testnet {
            &self.testnet_wss
        } else {
            &self.mainnet_wss
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct WssConfig {
    pub reconnect_delay_secs: u64,
    pub subscribe_all_mids: bool,
    pub subscribe_asset_ctx: bool,
    pub subscribe_l2_book: bool,
    pub subscribe_trades: bool,
    pub subscribe_candles: bool,
    pub candle_intervals: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct PollingConfig {
    pub meta_secs: u64,
    pub spot_meta_secs: u64,
    pub perp_dexs_secs: u64,
    pub perp_categories_secs: u64,
    pub meta_and_asset_ctxs_secs: u64,
    pub spot_meta_and_asset_ctxs_secs: u64,
    pub predicted_fundings_secs: u64,
    pub max_market_order_ntls_secs: u64,
    pub perps_at_oi_cap_secs: u64,
    pub perp_deploy_auction_secs: u64,
    pub spot_pair_auction_secs: u64,
    pub perp_dex_status_secs: u64,
    pub perp_dex_limits_secs: u64,
    pub funding_history_secs: u64,
}

impl Config {
    pub fn load(path: &str) -> anyhow::Result<Self> {
        let contents = std::fs::read_to_string(path)?;
        let config: Config = serde_yaml::from_str(&contents)?;
        Ok(config)
    }
}
