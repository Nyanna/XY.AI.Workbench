use crate::c::calibration_config::CalibrationConfig;
use crate::g::run_calibration::a::runner::Runner;

impl<'a> Runner<'a> {
    pub(crate) fn pause(&self) {
        std::thread::sleep(self.cfg.backoff);
    }
}
