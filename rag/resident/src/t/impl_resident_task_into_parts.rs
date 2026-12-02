use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::resident_task::ResidentTask;
use std::option::Option::None;
use std::option::Option;

impl ResidentTask {
    /// Splits the task into the input of its first step and its write plan.
    pub(crate) fn into_parts(self) -> (ChainInput, Option<IndexWriteRequest>) {
        match self {
            ResidentTask::Embed { texts, target, .. } => {
                (ChainInput::Data(StepOutput::Ram(RamData::TextList(texts))), target)
            }
            ResidentTask::Search { query, .. } => {
                (ChainInput::Data(StepOutput::Ram(RamData::Floats(query))), None)
            }
        }
    }
}

#[cfg(test)]
#[path = "test/impl_resident_task_into_parts.rs"]
mod tests;
