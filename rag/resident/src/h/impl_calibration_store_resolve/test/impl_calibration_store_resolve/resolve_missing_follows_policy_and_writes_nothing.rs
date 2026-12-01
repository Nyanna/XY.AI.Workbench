use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::c::combination::Combination;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy;
use crate::h::impl_calibration_store_resolve::a::missing_resolution::MissingResolution;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::comb::comb;
use crate::a::lock::lock;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::default::Default;

#[test]
fn resolve_missing_follows_policy_and_writes_nothing() {
    let t = TempDirCalibration::new("missing");
    let s = storeCalibration(&t);
    let req = requestCalibration("1", TestBackend::default());
    match s.resolve(&req, MissingPolicy::ExplicitCalibrate) {
        ResolutionCalibration::Missing(MissingResolution::CalibrateCommand) => {}
        _ => panic!("expected calibrate command"),
    }
    match s.resolve(&req, MissingPolicy::MostPreciseValid) {
        ResolutionCalibration::Missing(MissingResolution::Fallback(c)) => {
            assert_eq!(c, comb(& [("batch_size", "1"), ("tile_size", "16")]));
        }
        _ => panic!("expected fallback"),
    }
    assert!(! t.0.exists());
    assert!(lock(& s.in_flight).is_empty());
}
