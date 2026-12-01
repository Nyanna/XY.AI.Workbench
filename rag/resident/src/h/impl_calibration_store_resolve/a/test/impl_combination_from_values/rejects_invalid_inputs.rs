use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::f::calibration_report::CalibrationReport;
use crate::c::capability_set::CapabilitySet;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::mock_backend_calibration::MockBackendCalibration;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::target_calibration::TargetCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::backend_calibration::backendCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::caps_calibration::capsCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::config_calibration::configCalibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::model_calibration::modelCalibration;
use crate::g::run_calibration::run_calibration::run_calibration;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::target::target;
use std::convert::Into;

#[test]
fn rejects_invalid_inputs() {
    let b = backendCalibration();
    let empty = CapabilitySet::new();
    assert_eq!(
        run_calibration(target(), & empty, & modelCalibration(), & b, & configCalibration()).unwrap_err(),
        CalibrationError::Capability
    );
    let mut t = target();
    t.model_id = "other".into();
    assert_eq!(
        run_calibration(t, & capsCalibration(), & modelCalibration(), & b, & configCalibration()).unwrap_err(),
        CalibrationError::TargetMismatch
    );
    let mut m = modelCalibration();
    m.max_seq_len = 0;
    assert!(
        matches!(run_calibration(target(), & capsCalibration(), & m, & b, & configCalibration()).unwrap_err(),
        CalibrationError::Model(_))
    );
}
