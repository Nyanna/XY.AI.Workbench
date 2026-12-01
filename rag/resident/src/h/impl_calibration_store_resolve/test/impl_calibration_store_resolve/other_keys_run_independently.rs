use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::a::fingerprint::Fingerprint;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::gate_calibration::GateCalibration;
use crate::d::job_future::JobFuture;
use crate::b::persist_error::PersistError;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::finish::finish;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::clone::Clone;
use std::convert::Into;
use std::default::Default;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn other_keys_run_independently() {
    let t = TempDirCalibration::new("keys");
    let s = storeCalibration(&t);
    let gate = GateCalibration::new();
    let slow = requestCalibration(
        "1",
        TestBackend {
            gate: Some(Arc::clone(&gate)),
            ..TestBackend::default()
        },
    );
    let first = s.request_calibration(slow.clone()).unwrap().unwrap();
    let mut other = slow.clone();
    other.fingerprint.subengine = "gpu".into();
    let second = s.request_calibration(other).unwrap();
    assert!(second.is_some());
    gate.release();
    let _ = finish(first);
    let _ = finish(second.unwrap());
}
