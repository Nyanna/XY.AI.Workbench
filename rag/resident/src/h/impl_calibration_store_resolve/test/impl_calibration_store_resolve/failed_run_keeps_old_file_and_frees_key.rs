use crate::a::calibration_error::CalibrationError;
use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::d::impl_model_descriptor_e5_small_repo_default::a::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::d::job_future::JobFuture;
use crate::b::persist_error::PersistError;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::finish::finish;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::record_calibration::recordCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::clone::Clone;
use std::convert::Into;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn failed_run_keeps_old_file_and_frees_key() {
    let t = TempDirCalibration::new("failrun");
    let s = storeCalibration(&t);
    let old = recordCalibration("old");
    s.save(&old).unwrap();
    let req = requestCalibration(
        "new",
        TestBackend {
            fail: true,
            ..TestBackend::default()
        },
    );
    let f = s.request_calibration(req.clone()).unwrap().unwrap();
    assert_eq!(
        finish(f), Err(PersistError::Calibration(CalibrationError::Backend("boom"
        .into())))
    );
    assert_eq!(s.load("cpu", E5_SMALL_MODEL_ID).unwrap(), old);
    assert!(s.request_calibration(req).unwrap().is_some());
}
