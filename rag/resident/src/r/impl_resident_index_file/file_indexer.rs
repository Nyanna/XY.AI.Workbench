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
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokenizers::Tokenizer;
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
        })
    }
    /// Reads only the requested source and waits for every embedding before returning a result.
    /// Does not write an index to disk.
    pub fn index_file(
        &self,
        request: FileIndexRequest<'_>,
        options: TaskOptions,
    ) -> Result<FileIndexOutcome, ResidentError> {
        let Some(source) = FileSource::read(
            request.document_root,
            request.relative_path,
            self.max_file_bytes,
        )? else {
            return Ok(NoText);
        };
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
        let chunker = passage_chunker(&self.tokenizer, self.chunking, &self.descriptor)?;
        let chunks = chunker.split(&normalized).map_err(Task)?;
        if chunks.is_empty() {
            return Ok(NoText);
        }
        let count = u32::try_from(chunks.len())
            .map_err(|_| Index("too many chunks in one file".to_owned()))?;
        let offsets = source.line_offsets();
        let batch_rows = (EMBED_TOKEN_BUDGET / self.chunking.max_tokens).max(1);
        let mut entries = Vec::with_capacity(chunks.len());
        for batch in chunks.chunks(batch_rows) {
            let texts = batch
                .iter()
                .map(|chunk| normalized[chunk.byte_range.clone()].to_owned())
                .collect();
            let result = self.core.embed(texts, Passage, None, options.precision)?;
            let rows = checked_rows(result, batch.len(), self.header.dimension)?;
            for (chunk, values) in batch.iter().zip(rows) {
                let meta = source.chunk_meta(chunk, &offsets)?;
                let reference = SourceRef::from_meta(&meta.encode())
                    .map_err(|error| Index(
                        format!("cannot encode chunk metadata: {error}"),
                    ))?;
                let vector = encode_vector(self.header.storage_dtype, &values)?;
                let local = u64::from(meta.chunk) + 1;
                entries
                    .push(SnapshotEntry {
                        id: EntryId(local),
                        stamp: Stamp(local),
                        data: EntryData::new(SharedBytes(vector.into()), reference),
                    });
            }
        }
        Ok(
            Indexed(FileIndexResult {
                header: self.header.clone(),
                snapshot: Snapshot {
                    token: SnapshotToken(0),
                    max_stamp: u64::from(count),
                    entries,
                },
            }),
        )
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
