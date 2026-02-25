use crate::exchange::ExchangeState;
use crate::types::requests::CandleSnapshotReq;
use actix_web::HttpResponse;
use std::sync::Arc;

/// GET allMids -> flat map {"BTC": "100000.5", "ETH": "3500.2", ...}
pub fn get_all_mids(state: &Arc<ExchangeState>) -> HttpResponse {
    let mids = state.market_data.mid_prices.read().unwrap().clone();
    HttpResponse::Ok().json(mids)
}

/// GET l2Book for a specific coin -> {"coin":"BTC","time":...,"levels":[[bids],[asks]]}
pub fn get_l2_book(state: &Arc<ExchangeState>, coin: &str) -> HttpResponse {
    let books = state.market_data.order_books.read().unwrap();
    match books.get(coin) {
        Some(book) => HttpResponse::Ok().json(book),
        None => HttpResponse::Ok().json(serde_json::json!({
            "error": format!("No l2Book data for coin: {coin}")
        })),
    }
}

/// GET recentTrades for a specific coin -> [trade, ...]
pub fn get_recent_trades(state: &Arc<ExchangeState>, coin: &str) -> HttpResponse {
    let trades = state.market_data.recent_trades.read().unwrap();
    match trades.get(coin) {
        Some(t) => HttpResponse::Ok().json(t),
        None => HttpResponse::Ok().json(serde_json::json!([])),
    }
}

/// GET candleSnapshot for a specific coin + interval + time range -> [candle, ...]
pub fn get_candle_snapshot(
    state: &Arc<ExchangeState>,
    req: &Option<CandleSnapshotReq>,
) -> HttpResponse {
    let req = match req {
        Some(r) => r,
        None => {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "Missing 'req' field for candleSnapshot"}));
        }
    };

    let key = format!("{}:{}", req.coin, req.interval);
    let candles = state.market_data.candles.read().unwrap();
    match candles.get(&key) {
        Some(c) => {
            let filtered: Vec<_> = c
                .iter()
                .filter(|candle| candle.t >= req.start_time && candle.t <= req.end_time)
                .collect();
            HttpResponse::Ok().json(filtered)
        }
        None => HttpResponse::Ok().json(serde_json::json!([])),
    }
}

/// GET maxMarketOrderNtls -> [[leverage_index, "notional"], ...]
pub fn get_max_market_order_ntls(state: &Arc<ExchangeState>) -> HttpResponse {
    let ntls = state.market_data.max_market_order_ntls.read().unwrap().clone();
    HttpResponse::Ok().json(ntls)
}
