use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::b::persist_error::PersistError;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::fs;
use std::result::Result::Err;
use std::fs::create_dir;
use std::fs::create_dir_all;
use std::fs::write;

#[test]
fn load_reports_unreadable_content() {
    let t = TempDirCalibration::new("unreadable");
    let s = storeCalibration(&t);
    create_dir_all(&t.0).unwrap();
    write(s.path_for("cpu", "a"), "nothing useful\n").unwrap();
    assert!(matches!(s.load("cpu", "a"), Err(PersistError::Unreadable(_))));
    write(s.path_for("cpu", "b"), [0xff, 0xfe, b'=', 0x80]).unwrap();
    assert!(matches!(s.load("cpu", "b"), Err(PersistError::Unreadable(_))));
    create_dir(s.path_for("cpu", "c")).unwrap();
    assert!(matches!(s.load("cpu", "c"), Err(PersistError::Unreadable(_))));
}
