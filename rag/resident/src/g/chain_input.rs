use crate::a::output_handle::OutputHandle;
use crate::f::step_output::StepOutput;
use std::clone::Clone;
use std::string::String;
use std::sync::Arc;
use crate::g::file_write_batch::FileWriteBatch;
use crate::c::file_task::FileTask;
/// Input of a node: actual data, the output of a planned predecessor, or an inference text pair.
#[derive(Debug, Clone)]
pub(crate) enum ChainInput {
    Data(StepOutput),
    Upstream(OutputHandle<StepOutput>),
    TextPair(String, String),
    File(FileTask),
    FileWrite(OutputHandle<StepOutput>, Arc<FileWriteBatch>),
}
