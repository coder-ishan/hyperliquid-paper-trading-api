use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Debug)]
pub struct MarketDataState {
    /// allMids: coin -> mid price string (flat map)
    pub mid_prices: Arc<RwLock<HashMap<String, String>>>,

    /// l2Book: coin -> order book snapshot
    pub order_books: Arc<RwLock<HashMap<String, OrderBook>>>,

    /// recentTrades: coin -> last N trades
    pub recent_trades: Arc<RwLock<HashMap<String, Vec<Trade>>>>,

    /// candleSnapshot: "coin:interval" -> candles
    pub candles: Arc<RwLock<HashMap<String, Vec<Candle>>>>,

    /// maxMarketOrderNtls: [[leverage_index, "notional"], ...]
    pub max_market_order_ntls: Arc<RwLock<serde_json::Value>>,
}

impl MarketDataState {
    pub fn new() -> Self {
        Self {
            mid_prices: Arc::new(RwLock::new(HashMap::new())),
            order_books: Arc::new(RwLock::new(HashMap::new())),
            recent_trades: Arc::new(RwLock::new(HashMap::new())),
            candles: Arc::new(RwLock::new(HashMap::new())),
            max_market_order_ntls: Arc::new(RwLock::new(serde_json::json!([]))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBook {
    pub coin: String,
    pub time: u64,
    pub levels: (Vec<Level>, Vec<Level>), // (bids, asks)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Level {
    pub px: String,
    pub sz: String,
    pub n: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub coin: String,
    pub side: String,
    pub px: String,
    pub sz: String,
    pub hash: String,
    pub time: u64,
    pub tid: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub users: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candle {
    #[serde(rename = "T")]
    pub close_time: u64,
    pub c: String,
    pub h: String,
    pub i: String,
    pub l: String,
    pub n: u64,
    pub o: String,
    pub s: String,
    pub t: u64,
    pub v: String,
}
