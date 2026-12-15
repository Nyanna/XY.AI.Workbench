use crate::d::background_pool::BackgroundPool;
use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::d::job_future::JobFuture;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy;
use crate::b::persist_error::PersistError;
use crate::a::pool_error::PoolError;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
use crate::a::lock::lock;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
use std::clone::Clone;
use std::default::Default;
use std::result::Result::Err;
use std::sync::Arc;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy::ExplicitCalibrate;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration::Stale;

#[test]
fn shut_down_pool_rejects_requests() {
    let t = TempDirCalibration::new("shutdown");
    let pool = Arc::new(BackgroundPool::new("calib-test", 1).unwrap());
    let s = CalibrationStore::new(t.0.clone(), Arc::clone(&pool));
    s.save(&recordCalibration("old")).unwrap();
    pool.shutdown();
    let req = requestCalibration("new", TestBackend::default());
    assert!(matches!(s.request_calibration(req.clone()), Err(PersistError::Pool(_))));
    assert!(lock(& s.in_flight).is_empty());
    let Stale { record: stale, recalibration } = s
        .resolve(&req, ExplicitCalibrate) else {
        panic!("expected stale");
    };
    assert!(recalibration.is_none());
    assert_eq!(stale, crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration("old"));
}
