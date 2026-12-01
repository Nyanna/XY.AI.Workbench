use crate::d::background_pool::BackgroundPool;
use crate::e::calibration_store::CalibrationStore;
use crate::a::pool_error::PoolError;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn storeCalibration(dir: &TempDirCalibration) -> CalibrationStore {
    let pool = Arc::new(BackgroundPool::new("calib-test", 1).unwrap());
    CalibrationStore::new(dir.0.clone(), pool)
}
