use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::f::calibration_report::CalibrationReport;
use crate::c::capability_set::CapabilitySet;
use crate::g::run_calibration::run_calibration::tests::mock_backend_calibration::MockBackendCalibration;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::outcome::Outcome;
use crate::d::report_entry::ReportEntry;
use crate::a::skip_reason::SkipReason;
use crate::a::target_calibration::TargetCalibration;
use crate::g::run_calibration::run_calibration::tests::backend_calibration::backendCalibration;
use crate::g::run_calibration::run_calibration::tests::caps_calibration::capsCalibration;
use crate::g::run_calibration::run_calibration::tests::config_calibration::configCalibration;
use crate::g::run_calibration::run_calibration::tests::model_calibration::modelCalibration;
use crate::g::run_calibration::run_calibration::run_calibration;
use crate::g::run_calibration::run_calibration::tests::target::target;
use std::cmp::PartialEq;
use std::iter::Iterator;

#[test]
fn unavailable_device_is_skipped() {
    let mut b = backendCalibration();
    b.unavailable_time = true;
    let cfg = CalibrationConfig {
        full_product: true,
        ..configCalibration()
    };
    let r = run_calibration(target(), &capsCalibration(), &modelCalibration(), &b, &cfg).unwrap();
    assert!(
        r.entries.iter().all(| e | e.outcome ==
        Outcome::Skipped(SkipReason::DeviceUnavailable))
    );
}
