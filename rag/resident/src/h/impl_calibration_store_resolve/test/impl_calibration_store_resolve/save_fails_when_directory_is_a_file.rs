use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::b::persist_error::PersistError;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::fs;
use std::result::Result::Err;

#[test]
fn save_fails_when_directory_is_a_file() {
    let t = TempDirCalibration::new("filedir");
    fs::write(&t.0, "x").unwrap();
    let s = storeCalibration(&t);
    assert!(matches!(s.save(& recordCalibration("1")), Err(PersistError::Io(_))));
}
