use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::gate_calibration::GateCalibration;
use crate::d::job_future::JobFuture;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy;
use crate::b::persist_error::PersistError;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::finish::finish;
use crate::a::lock::lock;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use std::sync::Arc;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy::ExplicitCalibrate;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration::Stale;

#[test]
fn stale_with_running_job_returns_no_second_future() {
    let t = TempDirCalibration::new("inflight");
    let s = storeCalibration(&t);
    let old = recordCalibration("old");
    s.save(&old).unwrap();
    let gate = GateCalibration::new();
    let slow = requestCalibration(
        "new",
        TestBackend {
            gate: Some(Arc::clone(&gate)),
            ..TestBackend::default()
        },
    );
    let first = s.request_calibration(slow.clone()).unwrap().expect("started");
    assert!(s.request_calibration(slow.clone()).unwrap().is_none());
    let Stale { recalibration, .. } = s
        .resolve(&slow, ExplicitCalibrate) else {
        panic!("expected stale");
    };
    assert!(recalibration.is_none());
    assert_eq!(s.load("cpu", E5_SMALL_MODEL_ID).unwrap(), old);
    gate.release();
    assert!(finish(first).is_ok());
    assert!(lock(& s.in_flight).is_empty());
    assert!(s.request_calibration(slow).unwrap().is_some());
}
