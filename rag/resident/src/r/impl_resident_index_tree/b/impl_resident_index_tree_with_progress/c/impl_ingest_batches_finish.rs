use crate::a::entry_id::EntryId;
use crate::r::impl_resident_index_tree::a::index_progress::IndexProgress;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::b::ingest_batches::IngestBatches;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::a::pending_write::PendingWrite;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_result_kind::TaskResultKind;
use crate::a::resident_error::ResidentError::Task as ResidentErrorTask;
use crate::c::task_result::TaskResult::EntryRefs;
use std::borrow::ToOwned;
use std::cmp::PartialEq;
use std::ops::FnMut;
use std::ops::Index;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl<'a> IngestBatches<'a> {
    pub(crate) fn finish(
        &mut self,
        (id, kind, task, source_bytes): PendingWrite,
    ) -> Result<(), ResidentError> {
        self.in_flight.remove(&id);
        match self.core.finish(kind, &task)? {
            EntryRefs(refs) if refs.len() == 1 && refs[0] == id => {
                self.progress.chunks_written += 1;
                self.progress.bytes_processed += source_bytes;
                (self.observe)(self.progress);
                Ok(())
            }
            EntryRefs(refs) => {
                Err(
                    ResidentErrorTask(
                        format!("expected one reference to entry {}, got {refs:?}", id.0),
                    ),
                )
            }
            _ => {
                Err(
                    ResidentErrorTask(
                        "index write must yield entry references".to_owned(),
                    ),
                )
            }
        }
    }
}
