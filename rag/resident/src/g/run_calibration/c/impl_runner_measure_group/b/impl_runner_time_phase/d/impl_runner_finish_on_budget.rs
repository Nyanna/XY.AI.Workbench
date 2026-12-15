use crate::b::outcome::Outcome;
use crate::g::run_calibration::a::runner::Runner;
use crate::a::skip_reason::SkipReason;
use crate::g::run_calibration::c::impl_runner_measure_group::a::slot_calibration::SlotCalibration;
use std::option::Option::Some;
use crate::a::skip_reason::SkipReason::Budget;
use crate::b::outcome::Outcome::Skipped;

impl<'a> Runner<'a> {
    pub(crate) fn finish_on_budget(&self, slots: &mut [SlotCalibration]) {
        for i in 0..slots.len() {
            if slots[i].result.is_none() {
                let outcome = if slots[i].samples.is_empty() {
                    Skipped(Budget)
                } else {
                    self.measured(&slots[i], false)
                };
                slots[i].result = Some(outcome);
            }
        }
    }
}
