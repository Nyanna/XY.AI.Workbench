use crate::a::chunk_meta::ChunkMeta;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::b::ingest_batches::IngestBatches;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_result_kind::TaskResultKind;
use crate::e::check_entry_owner::check_entry_owner;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::c::impl_ingest_batches_push::a::entry_id_for::entry_id_for;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::a::resident_error::ResidentError::Index;
use crate::a::resident_error::ResidentError::Task as ResidentErrorTask;
use crate::c::resident_task::ResidentTask::Embed;
use futures::FutureExt;
use std::clone::Clone;
use std::convert::AsRef;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl<'a> IngestBatches<'a> {
    pub(crate) fn push(
        &mut self,
        text: String,
        meta: &ChunkMeta,
        source_bytes: u64,
    ) -> Result<(), ResidentError> {
        let id = entry_id_for(&self.store.id.0, &meta.path, meta.chunk);
        if self.in_flight.contains(&id) {
            return Err(
                Index(
                    format!(
                        "duplicate planned entry id {} for {}#{}", id.0, meta.path, meta
                        .chunk
                    ),
                ),
            );
        }
        check_entry_owner(self.store.store.as_ref(), id, meta)?;
        let task = Embed {
            texts: vec![text],
            mode: Passage,
            precision: self.precision,
            model: self.core.model.clone(),
            target: Some(IndexWriteRequest {
                index: self.store.id.clone(),
                entries: vec![(id, meta.encode())],
            }),
        };
        let (kind, task) = self
            .core
            .enqueue(task)
            .map_err(|error| ResidentErrorTask(
                format!("cannot enqueue index write: {error}"),
            ))?;
        self.in_flight.insert(id);
        self.pending
            .push(
                async move {
                    let _ = task.wait().await;
                    (id, kind, task, source_bytes)
                }
                    .boxed(),
            );
        Ok(())
    }
}
