use crate::f::active_calibration::ActiveCalibration;
use crate::e::calibration_record::CalibrationRecord;
use crate::a::calibration_status::CalibrationStatus;
use crate::a::fingerprint::Fingerprint;
use crate::c::precision_profile::PrecisionProfile;
use crate::g::resource_calibration::ResourceCalibration;
use crate::h::impl_resource_calibration_ready::tests::cache_dir::cache_dir;
use crate::h::impl_resource_calibration_ready::tests::fingerprint_fn::fingerprint;
use crate::h::impl_resource_calibration_ready::tests::measured::measured;
use std::clone::Clone;
use std::fs::remove_dir_all;

#[test]
fn activates_once_and_reopens_without_measuring() {
    let dir = cache_dir();
    let fp = fingerprint();
    let state = ResourceCalibration::new(dir.clone(), fp.clone(), false, |_| true);
    assert!(state.ready().is_err());
    assert!(!dir.exists());
    assert_eq!(state.activate(measured).unwrap().status, CalibrationStatus::Measured);
    assert!(state.activate(|_| panic!("measured twice")).is_ok());

    let reopened = ResourceCalibration::new(dir.clone(), fp, false, |_| true);
    assert_eq!(reopened.activate(|_| panic!("valid cache was not reused")).unwrap().status,
        CalibrationStatus::Cached);
    remove_dir_all(dir).unwrap();
}
