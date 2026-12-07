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
use std::collections::{HashSet, VecDeque};
use std::mem;

const CHUNKS_PER_BATCH: usize = 32;
const MAX_IN_FLIGHT: usize = 4;

pub(crate) struct IngestBatches<'a> {
    core: &'a ResidentCore,
    store: &'a IndexStore,
    planned: HashSet<EntryId>,
    texts: Vec<String>,
    entries: Vec<(EntryId, Vec<u8>)>,
    pending: VecDeque<(TaskResultKind, ResidentTaskHandle, usize)>,
    pub(crate) entries_written: usize,
}

impl<'a> IngestBatches<'a> {
    pub(crate) fn new(core: &'a ResidentCore, store: &'a IndexStore) -> Self {
        Self {
            core,
            store,
            planned: HashSet::new(),
            texts: Vec::new(),
            entries: Vec::new(),
            pending: VecDeque::new(),
            entries_written: 0,
        }
    }

    pub(crate) fn push(&mut self, text: String, meta: &ChunkMeta) -> Result<(), ResidentError> {
        let id = entry_id_for(&self.store.id.0, &meta.path, meta.chunk);
        if !self.planned.insert(id) {
            return Err(ResidentError::Index(format!(
                "duplicate planned entry id {} for {}#{}", id.0, meta.path, meta.chunk
            )));
        }
        check_entry_owner(self.store.store.as_ref(), id, meta)?;
        self.texts.push(text);
        self.entries.push((id, meta.encode()));
        if self.texts.len() == CHUNKS_PER_BATCH {
            self.submit()?;
        }
        Ok(())
    }

    pub(crate) fn submit(&mut self) -> Result<(), ResidentError> {
        if self.texts.is_empty() {
            return Ok(());
        }
        if self.pending.len() == MAX_IN_FLIGHT {
            self.finish_next()?;
        }
        let count = self.texts.len();
        let task = ResidentTask::Embed {
            texts: mem::take(&mut self.texts),
            mode: EmbeddingMode::Passage,
            model: self.core.model.clone(),
            target: Some(IndexWriteRequest {
                index: self.store.id.clone(),
                entries: mem::take(&mut self.entries),
            }),
        };
        let (kind, task) = self.core.enqueue(task)
            .map_err(|error| ResidentError::Task(format!("cannot enqueue index write: {error}")))?;
        self.pending.push_back((kind, task, count));
        Ok(())
    }

    pub(crate) fn drain(&mut self) -> Result<(), ResidentError> {
        let mut result = Ok(());
        while !self.pending.is_empty() {
            result = result.and(self.finish_next());
        }
        result
    }

    fn finish_next(&mut self) -> Result<(), ResidentError> {
        let Some((kind, task, expected)) = self.pending.pop_front() else {
            return Ok(());
        };
        match self.core.finish(kind, &task)? {
            TaskResult::EntryRefs(refs) if refs.len() == expected => {
                self.entries_written += refs.len();
                Ok(())
            }
            TaskResult::EntryRefs(refs) => Err(ResidentError::Task(format!(
                "expected {expected} written entries, got {}", refs.len()
            ))),
            _ => Err(ResidentError::Task("index write must yield entry references".to_owned())),
        }
    }
}
