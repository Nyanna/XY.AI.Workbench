use crate::c::calibration_config::CalibrationConfig;
use crate::g::run_calibration::a::runner::Runner;
use std::thread::sleep;

impl<'a> Runner<'a> {
    pub(crate) fn pause(&self) {
        sleep(self.cfg.backoff);
    }
}
