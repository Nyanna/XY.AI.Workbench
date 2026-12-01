use crate::d::background_pool::BackgroundPool;
use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::d::impl_model_descriptor_e5_small_repo_default::a::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::b::persist_error::PersistError;
use crate::a::pool_error::PoolError;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::leftover_tmp_files::leftover_tmp_files;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn save_then_load_roundtrips_and_creates_directories() {
    let t = TempDirCalibration::new("save");
    let s = CalibrationStore::new(
        t.0.join("nested").join("dir"),
        Arc::new(BackgroundPool::new("calib-test", 1).unwrap()),
    );
    let r = recordCalibration("1");
    s.save(&r).unwrap();
    assert_eq!(s.load("cpu", E5_SMALL_MODEL_ID).unwrap(), r);
    let mut r2 = r.clone();
    r2.unstable = true;
    s.save(&r2).unwrap();
    assert_eq!(s.load("cpu", E5_SMALL_MODEL_ID).unwrap(), r2);
    assert_eq!(leftover_tmp_files(s.dir()), 0);
}
