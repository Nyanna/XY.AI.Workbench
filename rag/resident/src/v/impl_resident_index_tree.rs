use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::index_report::IndexReport;
use crate::t::resident_descriptor::resident_descriptor;
use crate::t::resident_error::ResidentError;
use crate::u::resident::Resident;
use crate::v::chunk_text::Chunker;
use crate::v::ingest_batches::IngestBatches;
use crate::v::walk_tree::visit_tree;
use std::path::{self, Path};
use std::time::Instant;
use tokenizers::Tokenizer;
impl Resident {
    /// Writes passage embeddings to an open index. Reported writes are in the overlay until
    /// `save` or `shutdown`. A failed batch stops new submissions but does not roll back writes.
    pub fn index_tree(
        &self,
        index: &str,
        root: &Path,
    ) -> Result<IndexReport, ResidentError> {
        let started = Instant::now();
        let store = self
            .core
            .store(index)
            .map_err(|error| match error {
                ResidentError::Index(message) => ResidentError::Config(message),
                other => other,
            })?;
        let _ingest = store.ingest.lock();
        let root_path = path::absolute(root)
            .map_err(|source| ResidentError::Io {
                path: root.to_path_buf(),
                source,
            })?;
        let root_name = root_path
            .to_str()
            .ok_or_else(|| {
                ResidentError::Config(
                    format!("index root is not UTF-8: {}", root_path.display()),
                )
            })?;
        let descriptor = resident_descriptor(&self.config.model_dir)?;
        let tokenizer_path = self.config.model_dir.join(TOKENIZER_FILE_NAME);
        let model_error = |error| ResidentError::Model(
            format!("{}: {error}", tokenizer_path.display()),
        );
        let mut tokenizer = Tokenizer::from_file(&tokenizer_path)
            .map_err(|error| model_error(error.to_string()))?;
        tokenizer.with_padding(None);
        tokenizer.with_truncation(None).map_err(|error| model_error(error.to_string()))?;
        let mut cfg = self.config.chunking;
        cfg.max_tokens = cfg.max_tokens.min(descriptor.max_seq_len);
        let chunker = Chunker::with_prefix(&tokenizer, cfg, &descriptor.passage_prefix)
            .map_err(ResidentError::Config)?;
        let mut report = IndexReport::default();
        let mut batches = IngestBatches::new(&self.core, store);
        let result = visit_tree(
                root,
                &self.config.filter,
                |file, text| {
                    let chunks = chunker
                        .split(&text)
                        .map_err(|error| {
                            ResidentError::Task(
                                format!("{}: {error}", file.abs_path.display()),
                            )
                        })?;
                    if chunks.is_empty() {
                        report.files_skipped += 1;
                        return Ok(());
                    }
                    for chunk in chunks {
                        let range_error = |_| {
                            ResidentError::Index(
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
                        batches.push(text[chunk.byte_range].to_owned(), &meta)?;
                        report.chunks += 1;
                    }
                    report.files_indexed += 1;
                    Ok(())
                },
            )
            .and_then(|skipped| {
                report.files_skipped += skipped;
                batches.submit()
            });
        let drained = batches.drain();
        report.entries_written = batches.entries_written;
        if let Err(error) = result.and(drained) {
            return Err(
                match error {
                    ResidentError::Task(message) => {
                        ResidentError::Task(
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
        report.files_seen = report.files_indexed + report.files_skipped;
        report.elapsed = started.elapsed();
        Ok(report)
    }
}
#[cfg(test)]
#[path = "test/impl_resident_index_tree.rs"]
mod tests;
