use crate::b::outcome::Outcome;
use crate::g::run_calibration::a::runner::Runner;
use crate::g::run_calibration::c::impl_runner_measure_group::a::slot_calibration::SlotCalibration;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::b::outcome::Outcome::Measured;

impl<'a> Runner<'a> {
    pub(crate) fn decide_anchor(&self, a: usize, slots: &[SlotCalibration]) -> Option<Outcome> {
        let mut any_stable = false;
        let mut any_unstable = false;
        for (j, o) in slots.iter().enumerate() {
            if j == a {
                continue;
            }
            match o.result {
                None => return None,
                Some(Measured { stable: true, .. }) => any_stable = true,
                Some(Measured { stable: false, .. }) => any_unstable = true,
                _ => {}
            }
        }
        let s = &slots[a];
        if (any_stable && !any_unstable) || self.is_stable(&s.samples) {
            return Some(self.measured(s, true));
        }
        if self.at_cap(s) {
            return Some(self.measured(s, false));
        }
        None
    }
}
