use crate::b::outcome::Outcome;
use crate::g::run_calibration::c::impl_runner_measure_group::a::slot_calibration::SlotCalibration;
use std::option::Option::None;
use std::option::Option::Some;

impl SlotCalibration {
    pub(crate) fn alive(&self) -> bool {
        matches!(self.result, None | Some(Outcome::Measured { .. }))
    }
}
