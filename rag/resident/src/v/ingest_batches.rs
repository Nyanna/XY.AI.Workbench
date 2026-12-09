use crate::a::embedding_mode::EmbeddingMode;
use crate::a::entry_id::EntryId;
use crate::c::task_result::TaskResult;
use crate::t::check_entry_owner::check_entry_owner;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::entry_id_for::entry_id_for;
use crate::t::index_store::IndexStore;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_error::ResidentError;
use crate::t::resident_task::ResidentTask;
use crate::t::task_result_kind::TaskResultKind;
use crate::u::resident_core::ResidentCore;
use futures::executor::block_on;
use futures::future::BoxFuture;
use futures::stream::{FuturesUnordered, StreamExt};
use futures::FutureExt;
use std::collections::HashSet;
use std::future::Future;
const FILE_ADMISSION_WATERMARK: usize = 128;
type PendingWrite = (EntryId, TaskResultKind, ResidentTaskHandle);
pub(crate) struct IngestBatches<'a> {
    core: &'a ResidentCore,
    store: &'a IndexStore,
    in_flight: HashSet<EntryId>,
    pending: FuturesUnordered<BoxFuture<'static, PendingWrite>>,
    pub(crate) entries_written: usize,
}
impl<'a> IngestBatches<'a> {
    pub(crate) fn new(core: &'a ResidentCore, store: &'a IndexStore) -> Self {
        Self {
            core,
            store,
            in_flight: HashSet::new(),
            pending: FuturesUnordered::new(),
            entries_written: 0,
        }
    }
    pub(crate) fn admit_file(&mut self) -> Result<(), ResidentError> {
        while let Some(write) = block_on(
            next_for_admission(&mut self.pending, FILE_ADMISSION_WATERMARK),
        ) {
            self.finish(write)?;
        }
        Ok(())
    }
    pub(crate) fn push(
        &mut self,
        text: String,
        meta: &ChunkMeta,
    ) -> Result<(), ResidentError> {
        let id = entry_id_for(&self.store.id.0, &meta.path, meta.chunk);
        if self.in_flight.contains(&id) {
            return Err(
                ResidentError::Index(
                    format!(
                        "duplicate planned entry id {} for {}#{}", id.0, meta.path, meta
                        .chunk
                    ),
                ),
            );
        }
        check_entry_owner(self.store.store.as_ref(), id, meta)?;
        let task = ResidentTask::Embed {
            texts: vec![text],
            mode: EmbeddingMode::Passage,
            model: self.core.model.clone(),
            target: Some(IndexWriteRequest {
                index: self.store.id.clone(),
                entries: vec![(id, meta.encode())],
            }),
        };
        let (kind, task) = self
            .core
            .enqueue(task)
            .map_err(|error| ResidentError::Task(
                format!("cannot enqueue index write: {error}"),
            ))?;
        self.in_flight.insert(id);
        self.pending
            .push(
                async move {
                    let _ = task.wait().await;
                    (id, kind, task)
                }
                    .boxed(),
            );
        Ok(())
    }
    pub(crate) fn drain(&mut self) -> Result<(), ResidentError> {
        let mut result = Ok(());
        while let Some(write) = block_on(self.pending.next()) {
            result = result.and(self.finish(write));
        }
        result
    }
    fn finish(&mut self, (id, kind, task): PendingWrite) -> Result<(), ResidentError> {
        self.in_flight.remove(&id);
        match self.core.finish(kind, &task)? {
            TaskResult::EntryRefs(refs) if refs.len() == 1 && refs[0] == id => {
                self.entries_written += 1;
                Ok(())
            }
            TaskResult::EntryRefs(refs) => {
                Err(
                    ResidentError::Task(
                        format!("expected one reference to entry {}, got {refs:?}", id.0),
                    ),
                )
            }
            _ => {
                Err(
                    ResidentError::Task(
                        "index write must yield entry references".to_owned(),
                    ),
                )
            }
        }
    }
}
async fn next_for_admission<F: Future>(
    pending: &mut FuturesUnordered<F>,
    watermark: usize,
) -> Option<F::Output> {
    if pending.len() >= watermark {
        pending.next().await
    } else {
        pending.next().now_or_never().flatten()
    }
}
#[cfg(test)]
#[path = "test/ingest_batches.rs"]
mod tests;
