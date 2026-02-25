use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Debug)]
pub struct SpotState {
    /// spotMeta: token definitions
    pub tokens: Arc<RwLock<Vec<Token>>>,

    /// spotMeta: trading pair definitions
    pub universe: Arc<RwLock<Vec<TradingPair>>>,

    /// spotMetaAndAssetCtxs: per-pair asset context (parallel to universe vec)
    pub spot_asset_contexts: Arc<RwLock<Vec<SpotAssetContext>>>,

    /// spotPairDeployAuctionStatus
    pub spot_pair_auction: Arc<RwLock<serde_json::Value>>,

    /// tokenDetails: token_id -> detail
    pub token_details: Arc<RwLock<HashMap<String, TokenDetail>>>,
}

impl SpotState {
    pub fn new() -> Self {
        Self {
            tokens: Arc::new(RwLock::new(Vec::new())),
            universe: Arc::new(RwLock::new(Vec::new())),
            spot_asset_contexts: Arc::new(RwLock::new(Vec::new())),
            spot_pair_auction: Arc::new(RwLock::new(serde_json::Value::Null)),
            token_details: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Token {
    pub name: String,
    pub sz_decimals: u32,
    pub wei_decimals: u32,
    pub index: u64,
    pub token_id: String,
    pub is_canonical: bool,
    pub evm_contract: Option<EvmContract>,
    pub full_name: Option<String>,
    pub deployer_trading_fee_share: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvmContract {
    pub address: String,
    pub evm_extra_wei_decimals: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradingPair {
    pub name: String,
    pub tokens: (u64, u64),
    pub index: u64,
    pub is_canonical: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotAssetContext {
    pub prev_day_px: String,
    pub day_ntl_vlm: String,
    pub mark_px: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid_px: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub circulating_supply: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_supply: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_base_vlm: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenDetail {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_supply: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_supply: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub circulating_supply: Option<String>,
    pub sz_decimals: u32,
    pub wei_decimals: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid_px: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mark_px: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev_day_px: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genesis: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deploy_gas: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deploy_time: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seeded_usdc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_circulating_user_balances: Option<Vec<(String, String)>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub future_emissions: Option<String>,
}
