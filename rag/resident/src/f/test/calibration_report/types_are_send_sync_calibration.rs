use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::f::calibration_report::CalibrationReport;
use crate::c::combination::Combination;
use crate::a::probe_error::ProbeError;
use crate::a::target_calibration::TargetCalibration;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncCalibration() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<TargetCalibration>();
    assert_send_sync::<Combination>();
    assert_send_sync::<CalibrationConfig>();
    assert_send_sync::<CalibrationReport>();
    assert_send_sync::<CalibrationError>();
    assert_send_sync::<ProbeError>();
}
