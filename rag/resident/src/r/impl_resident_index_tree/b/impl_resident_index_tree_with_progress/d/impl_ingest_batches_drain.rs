use crate::a::entry_id::EntryId;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::b::ingest_batches::IngestBatches;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_result_kind::TaskResultKind;
use futures::StreamExt;
use futures::executor::block_on;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;

impl<'a> IngestBatches<'a> {
    pub(crate) fn drain(&mut self) -> Result<(), ResidentError> {
        let mut result = Ok(());
        while let Some(write) = block_on(self.pending.next()) {
            result = result.and(self.finish(write));
        }
        result
    }
}
