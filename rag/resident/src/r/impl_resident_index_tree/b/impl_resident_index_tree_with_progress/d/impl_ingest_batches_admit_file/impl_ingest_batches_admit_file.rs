use crate::a::entry_id::EntryId;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::b::ingest_batches::IngestBatches;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_result_kind::TaskResultKind;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::d::impl_ingest_batches_admit_file::a::next_for_admission::next_for_admission;
use futures::executor::block_on;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;

impl<'a> IngestBatches<'a> {
    pub(crate) fn admit_file(&mut self) -> Result<(), ResidentError> {
        while let Some(write) = block_on(
            next_for_admission(&mut self.pending, FILE_ADMISSION_WATERMARK),
        ) {
            self.finish(write)?;
        }
        Ok(())
    }
}

pub(crate) const FILE_ADMISSION_WATERMARK: usize = 128;
