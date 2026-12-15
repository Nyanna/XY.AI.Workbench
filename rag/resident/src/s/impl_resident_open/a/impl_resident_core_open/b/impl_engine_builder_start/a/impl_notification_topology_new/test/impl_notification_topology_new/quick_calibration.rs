use crate::c::calibration_config::CalibrationConfig;
use std::default::Default;
use std::time::Duration;

pub(crate) fn quick_calibration() -> CalibrationConfig {
    CalibrationConfig {
        backoff: Duration::ZERO,
        ..CalibrationConfig::default()
    }
}
