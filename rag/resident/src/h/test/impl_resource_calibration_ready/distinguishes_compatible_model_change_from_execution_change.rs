use crate::f::active_calibration::ActiveCalibration;
use crate::e::calibration_record::CalibrationRecord;
use crate::a::calibration_status::CalibrationStatus;
use crate::e::calibration_store::CalibrationStore;
use crate::a::fingerprint::Fingerprint;
use crate::b::persist_error::PersistError;
use crate::c::precision_profile::PrecisionProfile;
use crate::g::resource_calibration::ResourceCalibration;
use crate::h::impl_resource_calibration_ready::tests::cache_dir::cache_dir;
use crate::h::impl_resource_calibration_ready::tests::fingerprint_fn::fingerprint;
use crate::h::impl_resource_calibration_ready::tests::measured::measured;
use std::clone::Clone;
use std::convert::Into;
use std::fs::remove_dir_all;

#[test]
fn distinguishes_compatible_model_change_from_execution_change() {
    let dir = cache_dir();
    let mut fp = fingerprint();
    CalibrationStore::save_at(&dir, &measured(&fp).unwrap()).unwrap();
    fp.model_revision = "updated".into();
    let stale = ResourceCalibration::new(dir.clone(), fp.clone(), true, |_| true);
    assert_eq!(stale.ready().unwrap().status, CalibrationStatus::StaleModel);
    fp.execution = "similarity-v2".into();
    let incompatible = ResourceCalibration::new(dir.clone(), fp, true, |_| true);
    assert!(incompatible.ready().is_err());
    assert_eq!(incompatible.activate(measured).unwrap().status, CalibrationStatus::Measured);
    remove_dir_all(dir).unwrap();
}
