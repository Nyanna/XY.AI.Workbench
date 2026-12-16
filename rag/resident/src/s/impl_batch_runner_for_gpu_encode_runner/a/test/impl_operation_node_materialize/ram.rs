use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::f::step_output::StepOutput::Ram;

pub(crate) fn ram(data: RamData) -> StepOutput {
    Ram(data)
}
