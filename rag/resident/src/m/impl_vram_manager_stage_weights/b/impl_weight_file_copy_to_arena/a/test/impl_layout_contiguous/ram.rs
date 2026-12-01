use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;

pub(crate) fn ram(data: RamData) -> StepOutput {
    StepOutput::Ram(data)
}
