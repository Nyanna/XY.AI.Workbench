use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use std::cmp::PartialEq;

pub(crate) fn same_ram(a: &StepOutput, b: &RamData) -> bool {
    matches!(a, StepOutput::Ram(d) if d == b)
}
