use crate::a::chunk_meta::ChunkMeta;
use crate::r::impl_resident_index_file::file_index::{FileIndex, LineHit};
use crate::a::chunking_config::ChunkingConfig;
use crate::a::device_selection::DeviceSelection;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::a::entry_id::EntryId;
use crate::a::normalize_error::NormalizeError;
use crate::a::resident_error::ResidentError;
use crate::a::shared_bytes::SharedBytes;
use crate::a::snapshot_token::SnapshotToken;
use crate::a::source_ref::SourceRef;
use crate::a::stamp::Stamp;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use crate::b::entry_data::EntryData;
use crate::b::index_header::IndexHeader;
use crate::b::task_options::TaskOptions;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::c::task_result::TaskResult;
use crate::c::text_normalizer::TextNormalizer;
use crate::d::model_revision::model_revision;
use crate::d::snapshot::Snapshot;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::e::resident_descriptor::resident_descriptor;
use crate::n::index_write_step::a::encode_vector::encode_vector;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::r::impl_resident_index_file::file_index_result::FileIndexResult;
use crate::r::impl_resident_index_file::file_source::FileSource;
use crate::a::resident_error::ResidentError::{Config, Index, Model, Task};
use crate::c::passage_chunking::{chunk_tokenizer, passage_chunker};
use crate::c::task_result::TaskResult::Embeddings;
use crate::r::impl_resident_index_file::file_indexer::FileIndexOutcome::{
    Indexed, NoText,
};
use std::borrow::Cow;
use std::borrow::Cow::Owned;
use std::ops::Range;
use crate::d::index::Index as IndexAccess;
use crate::r::impl_resident_index_file::file_source::line_offsets;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokenizers::Tokenizer;
use crate::a::task_result_kind::TaskResultKind;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::r::impl_resident_index_file::file_indexer::FileIndexSubmission::{
    Pending, Ready,
};
use futures::executor::block_on;
/// Explicit configuration for an indexer with no persistent corpus stores.
#[derive(Debug, Clone)]
pub struct FileIndexConfig {
    pub model_dir: PathBuf,
    pub devices: DeviceSelection,
    pub chunking: ChunkingConfig,
    pub max_file_bytes: u64,
    pub workers: Option<usize>,
}
#[derive(Debug, Clone, Copy)]
pub struct FileIndexRequest<'a> {
    pub document_root: &'a Path,
    pub relative_path: &'a Path,
}
#[derive(Debug)]
pub enum FileIndexOutcome {
    /// No searchable text (empty, blank, binary, non-UTF-8 or normalized to no chunks).
    NoText,
    Indexed(FileIndexResult),
}
/// Result of enqueueing a file: either already final or waiting for embedding tasks.
pub enum FileIndexSubmission {
    Ready(FileIndexOutcome),
    Pending(PendingFileIndex),
}
/// Embedding tasks of one file that are enqueued but not yet collected.
pub struct PendingFileIndex {
    source: FileSource,
    offsets: Vec<usize>,
    entries: Vec<SnapshotEntry>,
    groups: Vec<EmbedGroup>,
}
struct EmbedGroup {
    kind: TaskResultKind,
    task: ResidentTaskHandle,
    lines: Vec<Range<usize>>,
}
/// Runs explicit embedding jobs without discovering sources or managing index files.
pub struct FileIndexer {
    core: ResidentCore,
    header: IndexHeader,
    descriptor: ModelDescriptor,
    tokenizer: Tokenizer,
    preprocessor: TextPreprocessor,
    chunking: ChunkingConfig,
    max_file_bytes: u64,
    devices: DeviceSelection,
    workers: Option<usize>,
    embedding_progress: Option<Box<dyn Fn(usize) + Send + Sync>>,
}
struct ExtraNormalizer<F>(F);
impl<F: Fn(&str) -> String + Send + Sync> TextNormalizer for ExtraNormalizer<F> {
    fn normalize<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, NormalizeError> {
        Ok(Owned((self.0)(text)))
    }
}
impl FileIndexer {
    pub fn open(config: FileIndexConfig) -> Result<Self, ResidentError> {
        Self::start(config, "identity", None)
    }
    /// Reports the number of passages embedded in each completed batch.
    pub fn with_embedding_progress(
        mut self,
        report: impl Fn(usize) + Send + Sync + 'static,
    ) -> Self {
        self.embedding_progress = Some(Box::new(report));
        self
    }
    /// Installs the same extra normalizer for passages and queries. It receives text without
    /// model prefixes. For files it must preserve the number and order of lines. Change `id`
    /// when the normalizer's behavior changes; it is part of the artifact compatibility key.
    pub fn open_with_text_normalizer(
        config: FileIndexConfig,
        id: &str,
        normalize: impl Fn(&str) -> String + Send + Sync + 'static,
    ) -> Result<Self, ResidentError> {
        if id.trim().is_empty() {
            return Err(Config("the normalizer ID must not be empty".to_owned()));
        }
        Self::start(
            config,
            &format!("hook:{id}"),
            Some(Arc::new(ExtraNormalizer(normalize))),
        )
    }
    fn start(
        config: FileIndexConfig,
        normalizer_id: &str,
        external: Option<Arc<dyn TextNormalizer>>,
    ) -> Result<Self, ResidentError> {
        let descriptor = resident_descriptor(&config.model_dir)?;
        let loaded = LoadedTokenizer::from_descriptor(&descriptor)
            .map_err(|error| Model(format!("cannot load tokenizer: {error}")))?;
        let fingerprint = TokenizerFingerprint::from_loaded(&loaded)
            .map_err(|error| Model(format!("cannot fingerprint tokenizer: {error}")))?;
        let mut chunking = config.chunking;
        chunking.max_tokens = chunking.max_tokens.min(descriptor.max_seq_len);
        let preprocessing_id = format!(
            "resident.file.v1:{}:{}:{normalizer_id}", chunking.max_tokens, chunking
            .overlap_tokens
        );
        let revision = model_revision(&descriptor).map_err(Model)?;
        let header = IndexHeader::from_descriptor(
                &descriptor,
                &revision,
                fingerprint,
                &preprocessing_id,
            )
            .map_err(|error| Index(format!("model cannot back a file index: {error}")))?;
        let tokenizer = chunk_tokenizer(loaded)?;
        passage_chunker(&tokenizer, chunking, &descriptor)?;
        let core = ResidentCore::open_without_indexes(
            descriptor.clone(),
            config.devices,
            config.workers,
        )?;
        Ok(Self {
            core,
            header,
            descriptor,
            tokenizer,
            preprocessor: TextPreprocessor { external },
            chunking,
            max_file_bytes: config.max_file_bytes,
            devices: config.devices,
            workers: config.workers,
            embedding_progress: None,
        })
    }
    /// Reads only the requested source and returns a complete, unpublished index.
    pub fn index_file(
        &self,
        request: FileIndexRequest<'_>,
        options: TaskOptions,
    ) -> Result<FileIndexOutcome, ResidentError> {
        let Some(source) = self.read_source(request)? else { return Ok(NoText) };
        let normalized = self.normalize(&source.text)?;
        if normalized.bytes().filter(|&b| b == b'\n').count()
            != source.text.bytes().filter(|&b| b == b'\n').count()
        {
            return Err(
                Task(
                    format!(
                        "normalizer changed the line count of {}", request.relative_path
                        .display()
                    ),
                ),
            );
        }
        let submission = self.submit_full(&source, &normalized, options)?;
        self.wait(submission)
    }
    /// Indexes a physical text mirror already processed by the configured extra normalizer.
    /// Model-specific processing still runs; the extra hook is used for queries only on this path.
    pub fn index_normalized_file(
        &self,
        request: FileIndexRequest<'_>,
        options: TaskOptions,
    ) -> Result<FileIndexOutcome, ResidentError> {
        let submission = self.submit_normalized_file(request, options)?;
        self.wait(submission)
    }
    /// Like `index_normalized_file`, but returns as soon as the embedding tasks are enqueued.
    pub fn submit_normalized_file(
        &self,
        request: FileIndexRequest<'_>,
        options: TaskOptions,
    ) -> Result<FileIndexSubmission, ResidentError> {
        let Some(source) = self.read_source(request)? else {
            return Ok(Ready(NoText));
        };
        self.submit_full(&source, &source.text, options)
    }
    /// Stages an update from a caller-verified baseline. Ranges are one-based and half-open.
    /// For shifted lines the caller must invalidate both suffixes starting at the first shift.
    /// A missing, incompatible, or unreadable baseline falls back to full indexing.
    /// The caller decides when to publish the result, normally at the same Parquet path.
    pub fn update_normalized_file(
        &self,
        request: FileIndexRequest<'_>,
        parquet: &Path,
        remove: &[Range<usize>],
        add: &[Range<usize>],
        options: TaskOptions,
    ) -> Result<FileIndexOutcome, ResidentError> {
        let submission = self
            .submit_normalized_update(request, parquet, remove, add, options)?;
        self.wait(submission)
    }
    /// Like `update_normalized_file`, but returns as soon as the embedding tasks are enqueued.
    pub fn submit_normalized_update(
        &self,
        request: FileIndexRequest<'_>,
        parquet: &Path,
        remove: &[Range<usize>],
        add: &[Range<usize>],
        options: TaskOptions,
    ) -> Result<FileIndexSubmission, ResidentError> {
        let Some(source) = self.read_source(request)? else {
            return Ok(Ready(NoText));
        };
        let offsets = source.line_offsets();
        let end = offsets.len();
        if remove.iter().any(|r| r.start == 0 || r.is_empty())
            || add.iter().any(|r| r.start == 0 || r.is_empty() || r.end > end)
        {
            return Err(Config("invalid file index delta line ranges".into()));
        }
        let Ok(baseline) = self.open_file_index(parquet) else {
            return self.submit_full(&source, &source.text, options);
        };
        let mut ranges = add.to_vec();
        let mut entries = Vec::new();
        let stamps = baseline.stamps();
        if stamps.is_empty() {
            return self.submit_full(&source, &source.text, options);
        }
        for (id, _) in stamps {
            let payload = baseline.read(id);
            let Ok(meta) = ChunkMeta::decode(&payload.meta) else {
                return self.submit_full(&source, &source.text, options);
            };
            let lines = meta.line_start as usize..meta.line_end as usize;
            if !source.matches(&meta) || lines.start == 0 || lines.is_empty()
                || payload.vector.len() != self.header.vector_bytes()
            {
                return self.submit_full(&source, &source.text, options);
            }
            if remove.iter().any(|old| lines.start < old.end && old.start < lines.end) {
                let remaining = lines.start..lines.end.min(end);
                if !remaining.is_empty() {
                    ranges.push(remaining);
                }
            } else if lines.end <= end {
                push_entry(&mut entries, &source, lines, &offsets, payload.vector)?;
            } else {
                return self.submit_full(&source, &source.text, options);
            }
        }
        self.submit_ranges(
            &source,
            &source.text,
            &offsets,
            merge_ranges(ranges),
            entries,
            options,
        )
    }
    fn read_source(
        &self,
        request: FileIndexRequest<'_>,
    ) -> Result<Option<FileSource>, ResidentError> {
        FileSource::read(
            request.document_root,
            request.relative_path,
            self.max_file_bytes,
        )
    }
    fn submit_full(
        &self,
        source: &FileSource,
        text: &str,
        options: TaskOptions,
    ) -> Result<FileIndexSubmission, ResidentError> {
        let offsets = line_offsets(text);
        let ranges = (offsets.len() > 1).then(|| 1..offsets.len());
        self.submit_ranges(source, text, &offsets, ranges, Vec::new(), options)
    }
    fn wait(
        &self,
        submission: FileIndexSubmission,
    ) -> Result<FileIndexOutcome, ResidentError> {
        match submission {
            Ready(outcome) => Ok(outcome),
            Pending(pending) => block_on(self.complete(pending)),
        }
    }
    fn submit_ranges(
        &self,
        source: &FileSource,
        text: &str,
        offsets: &[usize],
        ranges: impl IntoIterator<Item = Range<usize>>,
        entries: Vec<SnapshotEntry>,
        options: TaskOptions,
    ) -> Result<FileIndexSubmission, ResidentError> {
        let chunker = passage_chunker(&self.tokenizer, self.chunking, &self.descriptor)?;
        let group_rows = (EMBED_TOKEN_BUDGET / self.chunking.max_tokens).max(1);
        let mut groups = Vec::new();
        for range in ranges {
            let line_offset = range.start - 1;
            let slice = &text[offsets[line_offset]..offsets[range.end - 1]];
            let chunks = chunker.split(slice).map_err(Task)?;
            for group in chunks.chunks(group_rows) {
                let texts = group
                    .iter()
                    .map(|chunk| slice[chunk.byte_range.clone()].to_owned())
                    .collect();
                let (kind, task) = self
                    .core
                    .submit_embed(texts, Passage, options.precision)?;
                let lines = group
                    .iter()
                    .map(|chunk| {
                        (chunk.line_range.start
                            + line_offset)..(chunk.line_range.end + line_offset)
                    })
                    .collect();
                groups.push(EmbedGroup { kind, task, lines });
            }
        }
        if groups.is_empty() {
            return Ok(Ready(self.outcome(entries)));
        }
        Ok(
            Pending(PendingFileIndex {
                source: source.detached(),
                offsets: source.line_offsets(),
                entries,
                groups,
            }),
        )
    }
    /// Awaits all embedding tasks of a submitted file and assembles its index.
    /// Awaiting does not block the thread, so many files can be completed side by side.
    pub async fn complete(
        &self,
        pending: PendingFileIndex,
    ) -> Result<FileIndexOutcome, ResidentError> {
        let PendingFileIndex { source, offsets, mut entries, groups } = pending;
        for group in groups {
            let count = group.lines.len();
            let result = self.core.finish_async(group.kind, &group.task).await?;
            let rows = checked_rows(result, count, self.header.dimension)?;
            if let Some(report) = &self.embedding_progress {
                report(count);
            }
            for (lines, values) in group.lines.into_iter().zip(rows) {
                let vector = encode_vector(self.header.storage_dtype, &values)?;
                push_entry(
                    &mut entries,
                    &source,
                    lines,
                    &offsets,
                    SharedBytes(vector.into()),
                )?;
            }
        }
        Ok(self.outcome(entries))
    }
    fn outcome(&self, entries: Vec<SnapshotEntry>) -> FileIndexOutcome {
        if entries.is_empty() {
            return NoText;
        }
        Indexed(FileIndexResult {
            header: self.header.clone(),
            snapshot: Snapshot {
                token: SnapshotToken(0),
                max_stamp: entries.len() as u64,
                entries,
            },
        })
    }
    pub(crate) fn embed_query(
        &self,
        query: &str,
        options: TaskOptions,
    ) -> Result<Option<Vec<f32>>, ResidentError> {
        let normalized = self.normalize(query)?;
        if normalized.trim().is_empty() {
            return Ok(None);
        }
        self.core.embed_query(&normalized, options.precision).map(Some)
    }
    fn normalize<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, ResidentError> {
        self.preprocessor.apply(text).map_err(|error| Task(error.0))
    }
    /// Opens exactly this existing Parquet, checking the configured model and preprocessing.
    pub fn open_file_index(&self, path: &Path) -> Result<FileIndex, ResidentError> {
        FileIndex::open(path, &self.header)
    }
    /// Encodes the query once and searches the supplied ordinary index with one global top-k.
    /// A pure search never saves the index or reads source snippets.
    pub fn search(
        &self,
        index: &FileIndex,
        query: &str,
        top_k: usize,
        options: TaskOptions,
    ) -> Result<Vec<LineHit>, ResidentError> {
        if index.header.as_ref().is_some_and(|header| header != &self.header) {
            return Err(Index("incompatible file index header".into()));
        }
        if top_k == 0 || index.index.stamps().is_empty() {
            return Ok(Vec::new());
        }
        let Some(vector) = self.embed_query(query, options)? else {
            return Ok(Vec::new());
        };
        let core = ResidentCore::open_index(
            self.descriptor.clone(),
            self.devices,
            self.workers,
            Arc::clone(&index.index),
        )?;
        let index_name = index.index.id();
        let hits = core.similarity(vector, &index_name.0, top_k, options.precision)?;
        let mut resolved = Vec::with_capacity(hits.len());
        for hit in hits {
            let payload = index.index.read(hit.id);
            let meta = ChunkMeta::decode(&payload.meta)
                .map_err(|error| Index(
                    format!("entry {:?}: invalid line metadata: {error}", hit.id),
                ))?;
            if meta.line_start == 0 || meta.line_end <= meta.line_start {
                return Err(Index("invalid source line interval".into()));
            }
            resolved
                .push(LineHit {
                    source: (index.source)(hit.id)?,
                    line_range: meta.line_start as usize..meta.line_end as usize,
                    score: hit.score,
                });
        }
        Ok(resolved)
    }
    /// Stops the engine. There are no stores to save.
    pub fn shutdown(self) -> Result<(), ResidentError> {
        self.core.shutdown()
    }
}
const EMBED_TOKEN_BUDGET: usize = 1024;
fn push_entry(
    entries: &mut Vec<SnapshotEntry>,
    source: &FileSource,
    lines: Range<usize>,
    offsets: &[usize],
    vector: SharedBytes,
) -> Result<(), ResidentError> {
    let local = u32::try_from(entries.len() + 1)
        .map_err(|_| Index("too many chunks in one file".into()))? as u64;
    let meta = source.chunk_meta(lines, entries.len(), offsets)?;
    let reference = SourceRef::from_meta(&meta.encode())
        .map_err(|error| Index(format!("cannot encode chunk metadata: {error}")))?;
    entries
        .push(SnapshotEntry {
            id: EntryId(local),
            stamp: Stamp(local),
            data: EntryData::new(vector, reference),
        });
    Ok(())
}
fn merge_ranges(mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    ranges.sort_unstable_by_key(|r| r.start);
    let mut merged: Vec<Range<usize>> = Vec::new();
    for range in ranges {
        if let Some(last) = merged.last_mut().filter(|last| range.start <= last.end) {
            last.end = last.end.max(range.end);
        } else {
            merged.push(range);
        }
    }
    merged
}
fn checked_rows(
    result: TaskResult,
    count: usize,
    dimension: usize,
) -> Result<Vec<Vec<f32>>, ResidentError> {
    match result {
        Embeddings(
            rows,
        ) if rows.len() == count && rows.iter().all(|row| row.len() == dimension) => {
            Ok(rows)
        }
        _ => {
            Err(
                Task(
                    format!(
                        "expected {count} passage embeddings of dimension {dimension}"
                    ),
                ),
            )
        }
    }
}
#[cfg(test)]
#[path = "test/file_indexer.rs"]
mod tests;
