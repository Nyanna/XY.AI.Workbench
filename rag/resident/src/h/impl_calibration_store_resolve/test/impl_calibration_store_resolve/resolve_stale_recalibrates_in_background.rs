use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::a::fingerprint::Fingerprint;
use crate::d::job_future::JobFuture;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy;
use crate::b::persist_error::PersistError;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::fingerprint_calibration::fingerprintCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::finish::finish;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::default::Default;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy::ExplicitCalibrate;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration::Stale;

#[test]
fn resolve_stale_recalibrates_in_background() {
    let t = TempDirCalibration::new("stale");
    let s = storeCalibration(&t);
    let old = recordCalibration("old");
    s.save(&old).unwrap();
    let req = requestCalibration("new", TestBackend::default());
    let Stale { record, recalibration } = s
        .resolve(&req, ExplicitCalibrate) else {
        panic!("expected stale");
    };
    assert_eq!(record, old);
    let new = finish(recalibration.expect("job started")).unwrap();
    assert_eq!(new.fingerprint, fingerprintCalibration("new"));
    assert_eq!(s.load("cpu", E5_SMALL_MODEL_ID).unwrap(), new);
    assert!(
        matches!(s.resolve(& req, MissingPolicy::ExplicitCalibrate),
        ResolutionCalibration::Calibrated { .. })
    );
}
