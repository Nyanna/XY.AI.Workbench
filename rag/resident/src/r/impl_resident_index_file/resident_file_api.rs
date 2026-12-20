use std::path::Path;
use std::sync::OnceLock;
use crate::a::extensions::Extensions;
use crate::c::file_task::FileTaskGuard;
use crate::c::file_index_status::FileIndexStatus::RebuildRequired;
use crate::a::resident_error::ResidentError::IncompatibleFileIndex;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::{Config, Index as IndexError, Model, Task};
use crate::a::tree_filter::TreeFilter;
use crate::b::resident_config::ResidentConfig;
use crate::b::task_options::TaskOptions;
use crate::c::file_index_status::FileIndexStatus;
use crate::c::file_task::{FileIndexDelta, FileTask};
use crate::c::resident_task::ResidentTask;
use crate::d::index::Index;
use crate::d::model_revision::model_revision;
use crate::d::ram_data::RamData;
use crate::e::resident_descriptor::resident_descriptor;
use crate::f::step_output::StepOutput;
use crate::g::index_store::IndexStore;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::p::file_settings::{FileIndexConfig, FileSettings};
use crate::p::resident_core::resident_core::ResidentCore;
use crate::q::impl_resident_core_finish::a::wait_task::wait_task_async;
use crate::q::resident::Resident;
use super::file_index::{FileIndex, LineHit};
use crate::c::resident_task::ResidentTask::File;
use crate::f::step_output::StepOutput::Ram;
use crate::d::ram_data::RamData::FileIndex as FileIndexResult;
use crate::b::index_header::IndexHeader;
pub struct FileIndexRequest<'a> {
    pub document_root: &'a Path,
    pub relative_path: &'a Path,
    pub index_path: &'a Path,
    pub delta: Option<FileIndexDelta>,
    pub persist: bool,
}
pub(super) type FileHandleSlot = Arc<OnceLock<Arc<FileIndex>>>;
pub struct FileIndexTicket {
    task: ResidentTaskHandle,
    index: Option<FileHandleSlot>,
}
impl FileIndexTicket {
    async fn wait(&self) -> Result<FileIndexStatus, ResidentError> {
        match wait_task_async(&self.task).await? {
            Ram(FileIndexResult(RebuildRequired)) => Err(IncompatibleFileIndex),
            Ram(FileIndexResult(status)) => Ok(status),
            _ => Err(Task("unexpected file indexing result".into())),
        }
    }
}
impl Resident {
    pub fn open_files(
        config: FileIndexConfig,
        normalizer_id: &str,
        normalize_query: impl Fn(&str) -> String + Send + Sync + 'static,
    ) -> Result<Self, ResidentError> {
        if normalizer_id.trim().is_empty() {
            return Err(Config("the normalizer ID must not be empty".into()));
        }
        let descriptor = resident_descriptor(&config.model_dir)?;
        let mut header = IndexStore::header_for(&descriptor)?;
        header.model_revision = model_revision(&descriptor).map_err(Model)?;
        let max_tokens = config.chunking.max_tokens.min(descriptor.max_seq_len);
        header.preprocessing_id = format!(
            "resident.file.v1:{max_tokens}:{}:hook:{normalizer_id}", config.chunking
            .overlap_tokens
        );
        let core = ResidentCore::open_without_indexes(
            descriptor.clone(),
            config.devices,
            config.workers,
        )?;
        let files = FileSettings {
            descriptor,
            header,
            normalize_query: Arc::new(normalize_query),
        };
        Ok(Self {
            config: ResidentConfig {
                model_dir: config.model_dir,
                index_dir: Default::default(),
                devices: config.devices,
                chunking: config.chunking,
                filter: TreeFilter {
                    max_file_bytes: config.max_file_bytes,
                    ..TreeFilter::default()
                },
                workers: config.workers,
                indexes: Vec::new(),
            },
            core,
            files: Some(files),
            discarded_search_hits: AtomicU64::new(0),
        })
    }
    pub fn submit_file_index(
        &self,
        request: FileIndexRequest<'_>,
        options: TaskOptions,
    ) -> Result<FileIndexTicket, ResidentError> {
        self.enqueue_file_index(request, options, Extensions::default())
    }
    /// Holds caller-owned staging resources until file processing no longer uses them.
    pub fn submit_file_index_with_guard(
        &self,
        request: FileIndexRequest<'_>,
        options: TaskOptions,
        guard: Arc<dyn Send + Sync>,
    ) -> Result<FileIndexTicket, ResidentError> {
        let mut extensions = Extensions::default();
        extensions.insert::<FileTaskGuard>(guard);
        self.enqueue_file_index(request, options, extensions)
    }
    fn enqueue_file_index(
        &self,
        request: FileIndexRequest<'_>,
        options: TaskOptions,
        mut extensions: Extensions,
    ) -> Result<FileIndexTicket, ResidentError> {
        let files = self.file_settings()?;
        let index = (!request.persist).then(|| Arc::new(OnceLock::new()));
        if let Some(slot) = &index {
            extensions.insert::<FileHandleSlot>(Arc::clone(slot));
        }
        let request = FileTask {
            root: request.document_root.to_owned(),
            relative: request.relative_path.to_owned(),
            destination: request.index_path.to_owned(),
            header: files.header.clone(),
            chunking: self.config.chunking,
            max_bytes: self.config.filter.max_file_bytes,
            delta: request.delta,
            persist: request.persist,
            extensions,
        };
        let (_, task) = self
            .core
            .enqueue(File {
                request,
                model: self.core.model.clone(),
                precision: options.precision,
            })?;
        Ok(FileIndexTicket { task, index })
    }
    pub async fn complete_file_index(
        ticket: FileIndexTicket,
    ) -> Result<FileIndexStatus, ResidentError> {
        ticket.wait().await
    }
    /// Returns the store of a non-persisting task so its caller can save it explicitly.
    pub async fn complete_file_index_with_handle(
        ticket: FileIndexTicket,
    ) -> Result<(FileIndexStatus, Option<Arc<FileIndex>>), ResidentError> {
        let status = ticket.wait().await?;
        let index = ticket.index.as_ref().and_then(|slot| slot.get()).cloned();
        Ok((status, index))
    }
    pub fn open_file_index(&self, path: &Path) -> Result<FileIndex, ResidentError> {
        FileIndex::open(path, &self.file_settings()?.header)
    }
    /// Gets a direct reference to a managed index without reopening its Parquet file.
    pub fn index_handle(&self, name: &str) -> Result<FileIndex, ResidentError> {
        self.core
            .indexes
            .iter()
            .find(|index| index.id.0 == name)
            .cloned()
            .map(FileIndex::from_store)
            .ok_or_else(|| IndexError(format!("index {name:?} is not open")))
    }
    pub fn search_file_index(
        &self,
        index: &FileIndex,
        query: &str,
        top_k: usize,
        options: TaskOptions,
    ) -> Result<Vec<LineHit>, ResidentError> {
        self.search_file_index_with_timings(index, query, top_k, options, |_, _| {})
    }
    /// Reports wall time for each search phase that runs, including failed phases.
    pub fn search_file_index_with_timings(
        &self,
        index: &FileIndex,
        query: &str,
        top_k: usize,
        options: TaskOptions,
        mut report: impl FnMut(&'static str, Duration),
    ) -> Result<Vec<LineHit>, ResidentError> {
        let files = self.file_settings()?;
        if index
            .header
            .as_ref()
            .is_some_and(|header| !compatible_vector(header, &files.header))
        {
            return Err(IndexError("incompatible file index header".into()));
        }
        if top_k == 0 || index.index.stamps().is_empty() {
            return Ok(Vec::new());
        }
        let query = (files.normalize_query)(query);
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        let started = Instant::now();
        let vector = self.core.embed_query(&query, options.precision);
        report("query_embedding", started.elapsed());
        let vector = vector?;
        let started = Instant::now();
        let core = ResidentCore::open_index(
            files.descriptor.clone(),
            self.config.devices,
            self.config.workers,
            Arc::clone(&index.index),
        );
        report("search_init", started.elapsed());
        let core = core?;
        let started = Instant::now();
        let hits = core
            .similarity(vector, &index.index.id().0, top_k, options.precision);
        report("similarity", started.elapsed());
        let hits = hits
            .and_then(|hits| {
                let started = Instant::now();
                let lines = hits
                    .into_iter()
                    .map(|hit| {
                        let payload = index.index.read(hit.id);
                        let meta = ChunkMeta::decode(&payload.meta)
                            .map_err(|error| IndexError(
                                format!(
                                    "entry {:?}: invalid line metadata: {error}", hit.id
                                ),
                            ))?;
                        if meta.line_start == 0 || meta.line_end <= meta.line_start {
                            return Err(
                                IndexError("invalid source line interval".into()),
                            );
                        }
                        Ok(LineHit {
                            source: (index.source)(hit.id)?,
                            line_range: meta.line_start as usize..meta.line_end as usize,
                            score: hit.score,
                        })
                    })
                    .collect();
                report("decode_hits", started.elapsed());
                lines
            });
        let started = Instant::now();
        drop(core);
        report("search_shutdown", started.elapsed());
        hits
    }
    fn file_settings(&self) -> Result<&FileSettings, ResidentError> {
        self.files
            .as_ref()
            .ok_or_else(|| Config("Resident is not configured for file tasks".into()))
    }
}
fn compatible_vector(current: &IndexHeader, expected: &IndexHeader) -> bool {
    let mut current = current.clone();
    current.preprocessing_id.clone_from(&expected.preprocessing_id);
    current.max_stamp = expected.max_stamp;
    current == *expected
}
#[cfg(test)]
#[path = "test/resident_file_api.rs"]
mod tests;
use std::time::{Duration, Instant};
