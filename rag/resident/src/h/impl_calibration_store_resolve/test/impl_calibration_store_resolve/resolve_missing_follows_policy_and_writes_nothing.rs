use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::c::combination::Combination;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy;
use crate::h::impl_calibration_store_resolve::a::missing_resolution::MissingResolution;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::comb::comb;
use crate::a::lock::lock;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::default::Default;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy::ExplicitCalibrate;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy::MostPreciseValid;
use crate::h::impl_calibration_store_resolve::a::missing_resolution::MissingResolution::CalibrateCommand;
use crate::h::impl_calibration_store_resolve::a::missing_resolution::MissingResolution::Fallback;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration::Missing;

#[test]
fn resolve_missing_follows_policy_and_writes_nothing() {
    let t = TempDirCalibration::new("missing");
    let s = storeCalibration(&t);
    let req = requestCalibration("1", TestBackend::default());
    match s.resolve(&req, ExplicitCalibrate) {
        Missing(CalibrateCommand) => {}
        _ => panic!("expected calibrate command"),
    }
    match s.resolve(&req, MostPreciseValid) {
        Missing(Fallback(c)) => {
            assert_eq!(c, comb(& [("batch_size", "1"), ("tile_size", "16")]));
        }
        _ => panic!("expected fallback"),
    }
    assert!(! t.0.exists());
    assert!(lock(& s.in_flight).is_empty());
}
