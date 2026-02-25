pub mod api;
pub mod feeds;
pub mod state;

use state::{MarketDataState, PerpetualsState, SpotState};
use std::sync::{Arc, RwLock};
use std::time::SystemTime;

/// Master state container for all exchange-level (non-user) data.
/// Updated by WSS feeds and REST polling, read by API handlers.
pub struct ExchangeState {
    pub market_data: MarketDataState,
    pub perpetuals: PerpetualsState,
    pub spot: SpotState,
    pub last_updated: Arc<RwLock<UpdateTimestamps>>,
}

pub struct UpdateTimestamps {
    pub market_data: SystemTime,
    pub perpetuals: SystemTime,
    pub spot: SystemTime,
}

impl ExchangeState {
    pub fn new() -> Self {
        let now = SystemTime::now();
        Self {
            market_data: MarketDataState::new(),
            perpetuals: PerpetualsState::new(),
            spot: SpotState::new(),
            last_updated: Arc::new(RwLock::new(UpdateTimestamps {
                market_data: now,
                perpetuals: now,
                spot: now,
            })),
        }
    }
}
