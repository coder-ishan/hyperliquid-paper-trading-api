use crate::exchange::ExchangeState;
use actix_web::HttpResponse;
use std::sync::Arc;

/// GET spotMeta -> {"tokens":[...],"universe":[...]}
pub fn get_spot_meta(state: &Arc<ExchangeState>) -> HttpResponse {
    let tokens = state.spot.tokens.read().unwrap().clone();
    let universe = state.spot.universe.read().unwrap().clone();
    HttpResponse::Ok().json(serde_json::json!({
        "universe": universe,
        "tokens": tokens,
    }))
}

/// GET spotMetaAndAssetCtxs -> [spotMeta, [assetCtx, ...]]
pub fn get_spot_meta_and_asset_ctxs(state: &Arc<ExchangeState>) -> HttpResponse {
    let tokens = state.spot.tokens.read().unwrap().clone();
    let universe = state.spot.universe.read().unwrap().clone();
    let contexts = state.spot.spot_asset_contexts.read().unwrap().clone();

    let meta = serde_json::json!({
        "universe": universe,
        "tokens": tokens,
    });

    HttpResponse::Ok().json(serde_json::json!([meta, contexts]))
}

/// GET spotPairDeployAuctionStatus -> raw value
pub fn get_spot_pair_deploy_auction_status(state: &Arc<ExchangeState>) -> HttpResponse {
    let auction = state.spot.spot_pair_auction.read().unwrap().clone();
    HttpResponse::Ok().json(auction)
}

/// GET tokenDetails for a specific token_id
pub fn get_token_details(state: &Arc<ExchangeState>, token_id: &Option<String>) -> HttpResponse {
    let tid = match token_id {
        Some(t) => t,
        None => {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "Missing 'tokenId' field"}));
        }
    };
    let details = state.spot.token_details.read().unwrap();
    match details.get(tid) {
        Some(d) => HttpResponse::Ok().json(d),
        None => HttpResponse::Ok().json(serde_json::Value::Null),
    }
}
