use crate::g::chain_input::ChainInput;
use crate::b::index_write_request::IndexWriteRequest;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::f::step_output::StepOutput;
use std::option::Option::None;
use std::option::Option;

impl ResidentTask {
    /// Splits the task into the input of its first step and its write plan.
    pub(crate) fn into_parts(self) -> (ChainInput, Option<IndexWriteRequest>) {
        match self {
            Embed { texts, target, .. } => {
                (Data(Ram(TextList(texts))), target)
            }
            Search { query, .. } => {
                (Data(Ram(Floats(query))), None)
            }
        }
    }
}
