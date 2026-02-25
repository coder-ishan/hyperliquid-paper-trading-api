use crate::exchange::ExchangeState;
use actix_web::HttpResponse;
use std::sync::Arc;

/// GET meta -> {"universe":[...],"marginTables":[[id,table],...],"collateralToken":0}
pub fn get_meta(state: &Arc<ExchangeState>) -> HttpResponse {
    let universe = state.perpetuals.universe.read().unwrap().clone();
    let margin_tables = state.perpetuals.margin_tables.read().unwrap().clone();
    let collateral_token = *state.perpetuals.collateral_token.read().unwrap();
    HttpResponse::Ok().json(serde_json::json!({
        "universe": universe,
        "marginTables": margin_tables,
        "collateralToken": collateral_token,
    }))
}

/// GET metaAndAssetCtxs -> [meta, [assetCtx, ...]]
pub fn get_meta_and_asset_ctxs(state: &Arc<ExchangeState>) -> HttpResponse {
    let universe = state.perpetuals.universe.read().unwrap().clone();
    let margin_tables = state.perpetuals.margin_tables.read().unwrap().clone();
    let collateral_token = *state.perpetuals.collateral_token.read().unwrap();
    let contexts = state.perpetuals.asset_contexts.read().unwrap().clone();

    let meta = serde_json::json!({
        "universe": universe,
        "marginTables": margin_tables,
        "collateralToken": collateral_token,
    });

    HttpResponse::Ok().json(serde_json::json!([meta, contexts]))
}

/// GET perpDexs -> raw value (null or array)
pub fn get_perp_dexs(state: &Arc<ExchangeState>) -> HttpResponse {
    let dexs = state.perpetuals.dexs.read().unwrap().clone();
    HttpResponse::Ok().json(dexs)
}

/// GET perpDexLimits for a specific dex
pub fn get_perp_dex_limits(state: &Arc<ExchangeState>, dex: &Option<String>) -> HttpResponse {
    let dex_name = match dex {
        Some(d) => d,
        None => {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "Missing 'dex' field"}));
        }
    };
    let limits = state.perpetuals.dex_limits.read().unwrap();
    match limits.get(dex_name) {
        Some(l) => HttpResponse::Ok().json(l),
        None => HttpResponse::Ok().json(serde_json::Value::Null),
    }
}

/// GET perpDexStatus for a specific dex
pub fn get_perp_dex_status(state: &Arc<ExchangeState>, dex: &Option<String>) -> HttpResponse {
    let dex_name = match dex {
        Some(d) => d,
        None => {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "Missing 'dex' field"}));
        }
    };
    let status = state.perpetuals.dex_status.read().unwrap();
    match status.get(dex_name) {
        Some(s) => HttpResponse::Ok().json(s),
        None => HttpResponse::Ok().json(serde_json::Value::Null),
    }
}

/// GET perpDeployAuctionStatus -> raw value
pub fn get_perp_deploy_auction_status(state: &Arc<ExchangeState>) -> HttpResponse {
    let auction = state.perpetuals.perp_deploy_auction.read().unwrap().clone();
    HttpResponse::Ok().json(auction)
}

/// GET perpsAtOpenInterestCap -> ["COIN1", "COIN2", ...]
pub fn get_perps_at_oi_cap(state: &Arc<ExchangeState>) -> HttpResponse {
    let coins = state.perpetuals.oi_capped_coins.read().unwrap().clone();
    HttpResponse::Ok().json(coins)
}

/// GET perpAnnotation for a specific coin
pub fn get_perp_annotation(state: &Arc<ExchangeState>, coin: &Option<String>) -> HttpResponse {
    let coin_name = match coin {
        Some(c) => c,
        None => {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "Missing 'coin' field"}));
        }
    };
    let annotations = state.perpetuals.annotations.read().unwrap();
    match annotations.get(coin_name) {
        Some(a) => HttpResponse::Ok().json(a),
        None => HttpResponse::Ok().json(serde_json::Value::Null),
    }
}

/// GET perpCategories -> raw value (list)
pub fn get_perp_categories(state: &Arc<ExchangeState>) -> HttpResponse {
    let categories = state.perpetuals.categories.read().unwrap().clone();
    HttpResponse::Ok().json(categories)
}

/// GET fundingHistory for a coin with optional time range -> [fundingRate, ...]
pub fn get_funding_history(
    state: &Arc<ExchangeState>,
    coin: &Option<String>,
    start_time: Option<u64>,
    end_time: Option<u64>,
) -> HttpResponse {
    let coin_name = match coin {
        Some(c) => c,
        None => {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "Missing 'coin' field"}));
        }
    };
    let history = state.perpetuals.funding_history.read().unwrap();
    match history.get(coin_name) {
        Some(rates) => {
            let filtered: Vec<_> = rates
                .iter()
                .filter(|r| {
                    let after_start = start_time.is_none_or(|st| r.time >= st);
                    let before_end = end_time.is_none_or(|et| r.time <= et);
                    after_start && before_end
                })
                .collect();
            HttpResponse::Ok().json(filtered)
        }
        None => HttpResponse::Ok().json(serde_json::json!([])),
    }
}

/// GET predictedFundings -> raw value (nested tuples)
pub fn get_predicted_fundings(state: &Arc<ExchangeState>) -> HttpResponse {
    let fundings = state.perpetuals.predicted_fundings.read().unwrap().clone();
    HttpResponse::Ok().json(fundings)
}
