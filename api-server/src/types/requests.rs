use serde::Deserialize;

/// Unified request body for POST /info.
/// Hyperliquid uses `{"type": "...", ...extra_fields}` as the request format.
#[derive(Debug, Deserialize)]
pub struct InfoRequest {
    #[serde(rename = "type")]
    pub type_: String,

    // Market data params
    pub coin: Option<String>,
    pub req: Option<CandleSnapshotReq>,

    // Perpetuals params
    pub dex: Option<String>,
    #[serde(rename = "startTime")]
    pub start_time: Option<u64>,
    #[serde(rename = "endTime")]
    pub end_time: Option<u64>,

    // Spot params
    #[serde(rename = "tokenId")]
    pub token_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CandleSnapshotReq {
    pub coin: String,
    pub interval: String,
    #[serde(rename = "startTime")]
    pub start_time: u64,
    #[serde(rename = "endTime")]
    pub end_time: u64,
}
