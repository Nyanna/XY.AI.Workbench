use crate::c::calibration_config::CalibrationConfig;
use crate::g::run_calibration::a::runner::Runner;
use crate::g::run_calibration::c::impl_runner_measure_group::a::slot_calibration::SlotCalibration;
use std::cmp::PartialOrd;
use std::option::Option::Some;

impl<'a> Runner<'a> {
    pub(crate) fn at_cap(&self, s: &SlotCalibration) -> bool {
        s.attempts >= self.cfg.max_attempts
            || match (self.cfg.max_duration, s.first) {
                (Some(max), Some(first)) => first.elapsed() >= max,
                _ => false,
            }
    }
}
