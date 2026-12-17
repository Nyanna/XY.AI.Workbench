use crate::a::chunk_chunk::ChunkChunk;
use crate::a::chunk_meta::ChunkMeta;
use crate::b::chunker::Chunker;
use crate::a::chunking_config::ChunkingConfig;
use crate::r::impl_resident_index_tree::a::index_report::IndexReport;
use crate::g::index_store::IndexStore;
use crate::r::impl_resident_index_tree::b::ingest_batches::IngestBatches;
use crate::c::model_descriptor::ModelDescriptor;
use crate::q::resident::Resident;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::a::source_file::SourceFile;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::a::tree_filter::TreeFilter;
use crate::e::resident_descriptor::resident_descriptor;
use crate::a::resident_error::ResidentError::Config;
use crate::a::resident_error::ResidentError::Index as ResidentErrorIndex;
use crate::a::resident_error::ResidentError::Io;
use crate::a::resident_error::ResidentError::Model;
use crate::a::resident_error::ResidentError::Task;
use std::borrow::ToOwned;
use std::clone::Clone;
use std::cmp::Ord;
use std::convert::TryFrom;
use std::default::Default;
use std::ops::Fn;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::path::Path;
use std::path::absolute;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::time::Instant;
use tokenizers::Tokenizer;
use crate::a::task_options::TaskOptions;
use std::sync::atomic::Ordering::SeqCst;
use crate::b::visit_tree::b::impl_tree_walker_directory::read_source;
use crate::b::visit_tree::visit_tree::visit_source_paths;
use crate::r::impl_resident_index_tree::a::index_progress::IndexProgress;
use std::ops::FnMut;
use std::vec::Vec;
use std::fs::metadata;
impl Resident {
    /// Writes passage embeddings using one precision wish for the ingest tasks.
    /// The wish does not change chunking, device placement, or the document storage format.
    pub fn index_tree(
        &self,
        index: &str,
        root: &Path,
        options: TaskOptions,
    ) -> Result<IndexReport, ResidentError> {
        self.index_tree_with_progress(index, root, options, |_| {})
    }
    /// Reports candidate discovery, chunk preparation and confirmed overlay writes.
    pub fn index_tree_with_progress(
        &self,
        index: &str,
        root: &Path,
        options: TaskOptions,
        mut observe: impl FnMut(IndexProgress),
    ) -> Result<IndexReport, ResidentError> {
        let started = Instant::now();
        let store = self
            .core
            .store(index)
            .map_err(|error| match error {
                ResidentErrorIndex(message) => Config(message),
                other => other,
            })?;
        let _ingest = store.ingest.lock();
        let root_path = absolute(root)
            .map_err(|source| Io {
                path: root.to_path_buf(),
                source,
            })?;
        let root_name = root_path
            .to_str()
            .ok_or_else(|| {
                Config(format!("index root is not UTF-8: {}", root_path.display()))
            })?;
        let descriptor = resident_descriptor(&self.config.model_dir)?;
        let tokenizer_path = self.config.model_dir.join(TOKENIZER_FILE_NAME);
        let model_error = |error| Model(
            format!("{}: {error}", tokenizer_path.display()),
        );
        let mut tokenizer = Tokenizer::from_file(&tokenizer_path)
            .map_err(|error| model_error(error.to_string()))?;
        tokenizer.with_padding(None);
        tokenizer.with_truncation(None).map_err(|error| model_error(error.to_string()))?;
        let mut cfg = self.config.chunking;
        cfg.max_tokens = cfg.max_tokens.min(descriptor.max_seq_len);
        let chunker = Chunker::with_prefix(&tokenizer, cfg, &descriptor.passage_prefix)
            .map_err(Config)?;
        let filter = &self.config.filter;
        let mut paths = Vec::new();
        let mut bytes_total = 0;
        let skipped = visit_source_paths(
            root,
            filter,
            |abs, rel| {
                let bytes = metadata(&abs)
                    .ok()
                    .filter(|meta| meta.is_file() && meta.len() <= filter.max_file_bytes)
                    .map_or(0, |meta| meta.len());
                bytes_total += bytes;
                paths.push((abs, rel.to_path_buf(), bytes));
                Ok(())
            },
        )?;
        let mut report = IndexReport {
            files_skipped: skipped,
            ..IndexReport::default()
        };
        let mut batches = IngestBatches::new(
            &self.core,
            store,
            options.precision,
            &mut observe,
        );
        batches.progress.files_total = Some(paths.len());
        batches.progress.bytes_total = Some(bytes_total);
        (batches.observe)(batches.progress);
        let result = (|| {
            for (abs, rel, discovered_bytes) in paths {
                let prepared = read_source(abs, &rel, filter)
                    .map(|(file, text)| {
                        chunker
                            .split(&text)
                            .map_err(|error| Task(
                                format!("{}: {error}", file.abs_path.display()),
                            ))
                            .map(|chunks| (file, text, chunks))
                    })
                    .transpose()?;
                let chunk_count = prepared
                    .as_ref()
                    .map_or(0, |(_, _, chunks)| chunks.len());
                let prepared = prepared.filter(|_| chunk_count != 0);
                let source_bytes = prepared.as_ref().map_or(0, |(file, _, _)| file.len);
                bytes_total = bytes_total - discovered_bytes + source_bytes;
                batches.progress.bytes_total = Some(bytes_total);
                batches.progress.files_prepared += 1;
                batches.progress.chunks_prepared += chunk_count;
                (batches.observe)(batches.progress);
                let Some((file, text, chunks)) = prepared else {
                    report.files_skipped += 1;
                    continue;
                };
                batches.admit_file()?;
                let mut chunks = chunks.into_iter().peekable();
                let mut accounted_bytes = 0;
                while let Some(chunk) = chunks.next() {
                    let next_byte = chunks
                        .peek()
                        .map_or(file.len, |next| next.byte_range.start as u64);
                    let source_bytes = next_byte - accounted_bytes;
                    accounted_bytes = next_byte;
                    let range_error = |_| {
                        ResidentErrorIndex(
                            format!(
                                "{}: chunk location exceeds metadata limits", file.abs_path
                                .display()
                            ),
                        )
                    };
                    let meta = ChunkMeta {
                        path: file.rel_path.clone(),
                        root: root_name.to_owned(),
                        byte_start: chunk.byte_range.start as u64,
                        byte_end: chunk.byte_range.end as u64,
                        line_start: u32::try_from(chunk.line_range.start)
                            .map_err(range_error)?,
                        line_end: u32::try_from(chunk.line_range.end)
                            .map_err(range_error)?,
                        chunk: u32::try_from(chunk.index).map_err(range_error)?,
                        file_len: file.len,
                        mtime_secs: file.mtime_secs,
                        mtime_nanos: Some(file.mtime_nanos),
                    };
                    batches
                        .push(text[chunk.byte_range].to_owned(), &meta, source_bytes)?;
                    report.chunks += 1;
                }
                report.files_indexed += 1;
            }
            Ok(())
        })();
        let drained = batches.drain();
        report.entries_written = batches.progress.chunks_written;
        if let Err(error) = result.and(drained) {
            return Err(
                match error {
                    Task(message) => {
                        Task(
                            format!(
                                "{message}; {} writes confirmed, any successful writes remain in the overlay until saved",
                                report.entries_written,
                            ),
                        )
                    }
                    other => other,
                },
            );
        }
        if store.store.file.is_none() {
            store.store.change_seq.fetch_max(1, SeqCst);
        }
        report.files_seen = report.files_indexed + report.files_skipped;
        report.elapsed = started.elapsed();
        Ok(report)
    }
}
