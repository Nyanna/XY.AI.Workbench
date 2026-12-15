use crate::d::background_pool::BackgroundPool;
use crate::a::in_flight_key::InFlightKey;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;

/// Send + Sync; shareable via `Arc`.
pub(crate) struct CalibrationStore {
    pub(crate) dir: PathBuf,
    pub(crate) pool: Arc<BackgroundPool>,
    pub(crate) in_flight: Arc<Mutex<HashSet<InFlightKey>>>,
}

#[cfg(test)]
#[path = "test/calibration_store.rs"]
mod tests;
