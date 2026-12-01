use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::a::fingerprint::Fingerprint;
use crate::b::persist_error::PersistError;
use crate::c::precision_profile::PrecisionProfile;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::calibrate_record::calibrate_record;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::fingerprint_calibration::fingerprintCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
use std::default::Default;

#[test]
fn calibrate_record_runs_calibration() {
    let r = calibrate_record(&requestCalibration("1", TestBackend::default())).unwrap();
    assert_eq!(r.fingerprint, fingerprintCalibration("1"));
    assert!(! r.profiles.is_empty());
}
