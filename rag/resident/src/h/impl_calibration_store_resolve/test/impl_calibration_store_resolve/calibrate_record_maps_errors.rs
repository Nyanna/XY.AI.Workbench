use crate::a::calibration_error::CalibrationError;
use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::c::capability_set::CapabilitySet;
use crate::b::persist_error::PersistError;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::calibrate_record::calibrate_record;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
use std::convert::Into;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn calibrate_record_maps_errors() {
    let mut req = requestCalibration("1", TestBackend::default());
    req.capabilities = CapabilitySet::new();
    assert_eq!(
        calibrate_record(& req),
        Err(PersistError::Calibration(CalibrationError::Capability))
    );
    let req = requestCalibration(
        "1",
        TestBackend {
            fail: true,
            ..TestBackend::default()
        },
    );
    assert_eq!(
        calibrate_record(& req),
        Err(PersistError::Calibration(CalibrationError::Backend("boom".into())))
    );
}
