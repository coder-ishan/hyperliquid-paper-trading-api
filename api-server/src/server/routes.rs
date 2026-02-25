use crate::exchange::api::{market_data, perpetuals, spot};
use crate::exchange::ExchangeState;
use crate::types::requests::InfoRequest;
use actix_web::{web, HttpResponse};
use std::sync::Arc;

/// POST /info — dispatches to the appropriate handler based on request type.
pub async fn handle_info(
    state: web::Data<Arc<ExchangeState>>,
    body: web::Json<InfoRequest>,
) -> HttpResponse {
    let req = body.into_inner();

    match req.type_.as_str() {
        // ── Market Data (01) ─────────────────────────────────
        "allMids" => market_data::get_all_mids(&state),
        "l2Book" => match &req.coin {
            Some(coin) => market_data::get_l2_book(&state, coin),
            None => HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "Missing 'coin' for l2Book"})),
        },
        "recentTrades" => match &req.coin {
            Some(coin) => market_data::get_recent_trades(&state, coin),
            None => HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "Missing 'coin' for recentTrades"})),
        },
        "candleSnapshot" => market_data::get_candle_snapshot(&state, &req.req),
        "maxMarketOrderNtls" => market_data::get_max_market_order_ntls(&state),

        // ── Perpetuals Metadata (02) ─────────────────────────
        "meta" => perpetuals::get_meta(&state),
        "metaAndAssetCtxs" => perpetuals::get_meta_and_asset_ctxs(&state),
        "perpDexs" => perpetuals::get_perp_dexs(&state),
        "perpDexLimits" => perpetuals::get_perp_dex_limits(&state, &req.dex),
        "perpDexStatus" => perpetuals::get_perp_dex_status(&state, &req.dex),
        "perpDeployAuctionStatus" => perpetuals::get_perp_deploy_auction_status(&state),
        "perpsAtOpenInterestCap" => perpetuals::get_perps_at_oi_cap(&state),
        "perpAnnotation" => perpetuals::get_perp_annotation(&state, &req.coin),
        "perpCategories" => perpetuals::get_perp_categories(&state),
        "fundingHistory" => {
            perpetuals::get_funding_history(&state, &req.coin, req.start_time, req.end_time)
        }
        "predictedFundings" => perpetuals::get_predicted_fundings(&state),

        // ── Spot (03) ────────────────────────────────────────
        "spotMeta" => spot::get_spot_meta(&state),
        "spotMetaAndAssetCtxs" => spot::get_spot_meta_and_asset_ctxs(&state),
        "spotPairDeployAuctionStatus" => spot::get_spot_pair_deploy_auction_status(&state),
        "tokenDetails" => spot::get_token_details(&state, &req.token_id),

        _ => HttpResponse::BadRequest().json(serde_json::json!({
            "error": format!("Unknown info type: {}", req.type_)
        })),
    }
}
