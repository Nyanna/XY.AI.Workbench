use crate::e::calibration_request::CalibrationRequest;
use crate::e::calibration_store::CalibrationStore;
use crate::d::impl_model_descriptor_e5_small_default::a::e5_small_model_id::E5_SMALL_MODEL_ID;
use crate::i::impl_calibration_store_resolve::a::missing_policy::MissingPolicy;
use crate::i::impl_calibration_store_resolve::a::missing_resolution::MissingResolution;
use crate::i::impl_calibration_store_resolve::b::resolution_calibration::ResolutionCalibration;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::temp_dir_calibration::TempDirCalibration;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::request_calibration::requestCalibration;
use crate::i::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::store_calibration::storeCalibration;
use std::default::Default;
use std::fs::create_dir_all;
use std::fs::write;
use std::fs;

#[test]
fn resolve_unreadable_file_is_missing() {
    let t = TempDirCalibration::new("unreadable_resolve");
    let s = storeCalibration(&t);
    create_dir_all(&t.0).unwrap();
    let req = requestCalibration("1", TestBackend::default());
    let path = s.path_for("cpu", E5_SMALL_MODEL_ID);
    write(&path, "garbage").unwrap();
    assert!(
        matches!(s.resolve(& req, MissingPolicy::ExplicitCalibrate),
        ResolutionCalibration::Missing(MissingResolution::CalibrateCommand))
    );
    assert_eq!(fs::read_to_string(& path).unwrap(), "garbage");
}
