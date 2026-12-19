use crate::g::chain_input::ChainInput;
use crate::b::index_write_request::IndexWriteRequest;
use crate::c::resident_task::ResidentTask;
use crate::g::chain_input::ChainInput::Data;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::TextList;
use crate::c::resident_task::ResidentTask::Embed;
use crate::c::resident_task::ResidentTask::Search;
use crate::f::step_output::StepOutput::Ram;
use std::option::Option::None;
use std::option::Option;
use crate::c::resident_task::ResidentTask::File;
use crate::g::chain_input::ChainInput::File as FileInput;
impl ResidentTask {
    /// Splits the task into the input of its first step and its write plan.
    pub(crate) fn into_parts(self) -> (ChainInput, Option<IndexWriteRequest>) {
        match self {
            Embed { texts, target, .. } => (Data(Ram(TextList(texts))), target),
            File { request, .. } => (FileInput(request), None),
            Search { query, .. } => (Data(Ram(Floats(query))), None),
        }
    }
}
