use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::b::persist_error::PersistError;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::result::Result::Err;

#[test]
fn new_and_load_create_nothing() {
    let t = TempDirCalibration::new("nothing");
    let s = storeCalibration(&t);
    assert_eq!(s.dir(), t.0.as_path());
    assert_eq!(s.load("cpu", "m"), Err(PersistError::NotFound));
    assert!(! t.0.exists());
}
