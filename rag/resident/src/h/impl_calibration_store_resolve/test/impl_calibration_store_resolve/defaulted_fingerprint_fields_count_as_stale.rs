use crate::e::calibration_record::CalibrationRecord;
use crate::h::impl_calibration_store_resolve::a::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::d::job_future::JobFuture;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy;
use crate::b::persist_error::PersistError;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::finish::finish;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::default::Default;
use std::fs;
use crate::h::impl_calibration_store_resolve::a::missing_policy::MissingPolicy::ExplicitCalibrate;
use crate::h::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration::Stale;
use std::fs::create_dir_all;
use std::fs::write;

#[test]
fn defaulted_fingerprint_fields_count_as_stale() {
    let t = TempDirCalibration::new("defaulted");
    let s = storeCalibration(&t);
    create_dir_all(&t.0).unwrap();
    write(
            s.path_for("cpu", E5_SMALL_MODEL_ID),
            format!(
                "subengine=cpu\nmodel_id={E5_SMALL_MODEL_ID}\nprofile=0|batch_size=8\n"
            ),
        )
        .unwrap();
    let req = requestCalibration("1", TestBackend::default());
    let Stale { recalibration, .. } = s
        .resolve(&req, ExplicitCalibrate) else {
        panic!("expected stale");
    };
    assert!(finish(recalibration.unwrap()).is_ok());
}
