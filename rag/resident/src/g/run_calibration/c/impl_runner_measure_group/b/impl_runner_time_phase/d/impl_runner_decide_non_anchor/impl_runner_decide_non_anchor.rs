use crate::c::calibration_config::CalibrationConfig;
use crate::b::outcome::Outcome;
use crate::g::run_calibration::a::runner::Runner;
use crate::g::run_calibration::c::impl_runner_measure_group::a::slot_calibration::SlotCalibration;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::b::outcome::Outcome::Dominated;

impl<'a> Runner<'a> {
    pub(crate) fn decide_non_anchor(&self, i: usize, slots: &[SlotCalibration]) -> Option<Outcome> {
        let s = &slots[i];
        let min = self.cfg.min_repeats;
        if s.samples.len() >= min {
            if let Some(ei) = self.estimate(&s.samples) {
                let limit = ei * (1.0 - self.cfg.dominance_margin);
                let dominated = slots
                    .iter()
                    .enumerate()
                    .any(|(j, o)| {
                        j != i && o.alive() && o.samples.len() >= min
                            && o.deviation <= s.deviation
                            && self.estimate(&o.samples).map_or(false, |ej| ej < limit)
                    });
                if dominated {
                    return Some(Dominated);
                }
            }
        }
        if self.is_stable(&s.ratios) {
            return Some(self.measured(s, true));
        }
        if self.at_cap(s) {
            return Some(self.measured(s, false));
        }
        None
    }
}
