use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy;
use crate::b::persist_error::PersistError;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
use crate::a::lock::lock;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::default::Default;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy::ExplicitCalibrate;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration::Calibrated;

#[test]
fn resolve_calibrated_starts_nothing() {
    let t = TempDirCalibration::new("calibrated");
    let s = storeCalibration(&t);
    let r = recordCalibration("1");
    s.save(&r).unwrap();
    let req = requestCalibration("1", TestBackend::default());
    match s.resolve(&req, ExplicitCalibrate) {
        Calibrated { record } => assert_eq!(record, r),
        _ => panic!("expected calibrated"),
    }
    assert!(lock(& s.in_flight).is_empty());
}
