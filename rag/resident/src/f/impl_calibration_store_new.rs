use crate::d::background_pool::BackgroundPool;
use crate::e::calibration_store::CalibrationStore;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;

impl CalibrationStore {
    pub(crate) fn new(dir: PathBuf, pool: Arc<BackgroundPool>) -> CalibrationStore {
        CalibrationStore {
            dir,
            pool,
            in_flight: Arc::new(Mutex::new(HashSet::new())),
        }
    }
}
