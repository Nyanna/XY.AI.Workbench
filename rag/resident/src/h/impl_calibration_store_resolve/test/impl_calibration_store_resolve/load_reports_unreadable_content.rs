use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::b::persist_error::PersistError;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::fs;
use std::result::Result::Err;

#[test]
fn load_reports_unreadable_content() {
    let t = TempDirCalibration::new("unreadable");
    let s = storeCalibration(&t);
    fs::create_dir_all(&t.0).unwrap();
    fs::write(s.path_for("cpu", "a"), "nothing useful\n").unwrap();
    assert!(matches!(s.load("cpu", "a"), Err(PersistError::Unreadable(_))));
    fs::write(s.path_for("cpu", "b"), [0xff, 0xfe, b'=', 0x80]).unwrap();
    assert!(matches!(s.load("cpu", "b"), Err(PersistError::Unreadable(_))));
    fs::create_dir(s.path_for("cpu", "c")).unwrap();
    assert!(matches!(s.load("cpu", "c"), Err(PersistError::Unreadable(_))));
}
