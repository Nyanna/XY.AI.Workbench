use crate::b::outcome::Outcome;
use crate::g::run_calibration::c::impl_runner_measure_group::a::slot_calibration::SlotCalibration;
use std::option::Option::None;
use std::vec::Vec;

impl SlotCalibration {
    pub(crate) fn new() -> Self {
        SlotCalibration {
            samples: Vec::new(),
            ratios: Vec::new(),
            attempts: 0,
            first: None,
            deviation: 0.0,
            result: None,
        }
    }
}
