use crate::c::calibration_config::CalibrationConfig;
use crate::g::run_calibration::a::runner::Runner;
use std::cmp::PartialOrd;
use std::option::Option::Some;
use std::string::ToString;

impl<'a> Runner<'a> {
    pub(crate) fn out_of_budget(&mut self) -> bool {
        if self.exhausted {
            return true;
        }
        if let Some(limit) = self.cfg.total_budget {
            if self.start.elapsed() >= limit {
                self.exhausted = true;
                self.log.push("total budget exhausted".to_string());
                return true;
            }
        }
        false
    }
}
