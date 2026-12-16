use std::fs::remove_dir_all;
use crate::f::active_calibration::ActiveCalibration;
use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::a::fingerprint::Fingerprint;
use crate::b::persist_error::PersistError;
use crate::c::precision_profile::PrecisionProfile;
use crate::g::resource_calibration::ResourceCalibration;
use crate::h::impl_resource_calibration_ready::tests::cache_dir::cache_dir;
use crate::h::impl_resource_calibration_ready::tests::fingerprint_fn::fingerprint;
use crate::h::impl_resource_calibration_ready::tests::measured::measured;
use std::clone::Clone;

#[test]
fn rejects_unsupported_cached_and_measured_records() {
    let dir = cache_dir();
    let fp = fingerprint();
    CalibrationStore::save_at(&dir, &measured(&fp).unwrap()).unwrap();
    let unsupported = ResourceCalibration::new(dir.clone(), fp, false, |_| false);
    assert!(unsupported.ready().is_err());
    assert!(unsupported.activate(measured).is_err());
    assert!(unsupported.activate(|_| panic!("failed activation was retried")).is_err());
    remove_dir_all(dir).unwrap();
}
