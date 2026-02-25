use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Debug)]
pub struct PerpetualsState {
    /// meta: universe of perp assets
    pub universe: Arc<RwLock<Vec<Asset>>>,

    /// meta: margin tables as [[id, table], ...] — matches HL format
    pub margin_tables: Arc<RwLock<Vec<MarginTableEntry>>>,

    /// meta: collateral token index
    pub collateral_token: Arc<RwLock<u64>>,

    /// metaAndAssetCtxs: per-coin asset context (parallel to universe vec)
    pub asset_contexts: Arc<RwLock<Vec<AssetContext>>>,

    /// perpDexs — currently returns null from HL API
    pub dexs: Arc<RwLock<serde_json::Value>>,

    /// perpDexLimits: dex_name -> limits
    pub dex_limits: Arc<RwLock<HashMap<String, serde_json::Value>>>,

    /// perpDexStatus: dex_name -> status
    pub dex_status: Arc<RwLock<HashMap<String, serde_json::Value>>>,

    /// perpDeployAuctionStatus
    pub perp_deploy_auction: Arc<RwLock<serde_json::Value>>,

    /// perpsAtOpenInterestCap — list of coin names
    pub oi_capped_coins: Arc<RwLock<Vec<String>>>,

    /// perpCategories — HL returns a list (can be empty)
    pub categories: Arc<RwLock<serde_json::Value>>,

    /// perpAnnotation: coin -> annotation value
    pub annotations: Arc<RwLock<HashMap<String, serde_json::Value>>>,

    /// fundingHistory: coin -> funding rates
    pub funding_history: Arc<RwLock<HashMap<String, Vec<FundingRate>>>>,

    /// predictedFundings — stored as raw because format is nested tuples:
    /// [["COIN", [["venue", {...}], ...]], ...]
    pub predicted_fundings: Arc<RwLock<serde_json::Value>>,
}

impl PerpetualsState {
    pub fn new() -> Self {
        Self {
            universe: Arc::new(RwLock::new(Vec::new())),
            margin_tables: Arc::new(RwLock::new(Vec::new())),
            collateral_token: Arc::new(RwLock::new(0)),
            asset_contexts: Arc::new(RwLock::new(Vec::new())),
            dexs: Arc::new(RwLock::new(serde_json::Value::Null)),
            dex_limits: Arc::new(RwLock::new(HashMap::new())),
            dex_status: Arc::new(RwLock::new(HashMap::new())),
            perp_deploy_auction: Arc::new(RwLock::new(serde_json::Value::Null)),
            oi_capped_coins: Arc::new(RwLock::new(Vec::new())),
            categories: Arc::new(RwLock::new(serde_json::json!([]))),
            annotations: Arc::new(RwLock::new(HashMap::new())),
            funding_history: Arc::new(RwLock::new(HashMap::new())),
            predicted_fundings: Arc::new(RwLock::new(serde_json::json!([]))),
        }
    }
}

// ── Asset (universe entry) ──────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    pub sz_decimals: u32,
    pub name: String,
    pub max_leverage: u32,
    pub margin_table_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_isolated: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_delisted: Option<bool>,
}

// ── Margin Tables ───────────────────────────────────────────────
// HL format: [[50, {"description":"","marginTiers":[...]}], ...]

pub type MarginTableEntry = (u64, MarginTable);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarginTable {
    pub description: String,
    pub margin_tiers: Vec<MarginTier>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarginTier {
    pub lower_bound: String,
    pub max_leverage: u32,
}

// ── Asset Context ───────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetContext {
    pub funding: String,
    pub open_interest: String,
    pub prev_day_px: String,
    pub day_ntl_vlm: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium: Option<String>,
    pub oracle_px: String,
    pub mark_px: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid_px: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impact_pxs: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_base_vlm: Option<String>,
}

// ── Funding Rate ────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FundingRate {
    pub coin: String,
    pub funding_rate: String,
    pub premium: String,
    pub time: u64,
}

// ── Auction Status ──────────────────────────────────────────────
// HL format: startGas/currentGas/endGas are Strings, currentGas can be null

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuctionStatus {
    pub start_time_seconds: u64,
    pub duration_seconds: u64,
    pub start_gas: String,
    pub current_gas: Option<String>,
    pub end_gas: String,
}
