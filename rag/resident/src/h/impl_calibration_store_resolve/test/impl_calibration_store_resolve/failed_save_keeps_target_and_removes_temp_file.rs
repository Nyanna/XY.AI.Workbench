use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::d::impl_model_descriptor_e5_small_repo_default::a::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::b::persist_error::PersistError;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::leftover_tmp_files::leftover_tmp_files;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::fs;
use std::result::Result::Err;

#[test]
fn failed_save_keeps_target_and_removes_temp_file() {
    let t = TempDirCalibration::new("failsave");
    let s = storeCalibration(&t);
    fs::create_dir_all(&t.0).unwrap();
    let target = s.path_for("cpu", E5_SMALL_MODEL_ID);
    fs::create_dir(&target).unwrap();
    assert!(matches!(s.save(& recordCalibration("1")), Err(PersistError::Io(_))));
    assert!(target.is_dir());
    assert_eq!(leftover_tmp_files(& t.0), 0);
}
