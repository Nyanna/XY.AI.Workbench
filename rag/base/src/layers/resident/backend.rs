use std::fs::remove_file;
use resident::FileIndexOutcome::Indexed;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;
use anyhow::Result;
use resident::{FileIndex, FileIndexRequest, FileIndexer, LineHit, TaskOptions};
pub(super) const NORMALIZER_ID: &str = "rag.trigram.v1";
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Delta {
    pub(super) remove: Vec<Range<usize>>,
    pub(super) add: Vec<Range<usize>>,
}
pub(super) trait Backend {
    type Index;
    fn open(&self, path: &Path) -> Result<Self::Index>;
    fn publish(
        &self,
        mirror: &Path,
        parquet: &Path,
        delta: Option<&Delta>,
    ) -> Result<bool>;
    fn search(
        &self,
        indexes: Vec<Self::Index>,
        query: &str,
        top_k: usize,
    ) -> Result<Vec<LineHit>>;
}
pub(super) struct ResidentBackend {
    pub(super) indexer: Arc<FileIndexer>,
    pub(super) options: TaskOptions,
}
impl Backend for ResidentBackend {
    type Index = FileIndex;
    fn open(&self, path: &Path) -> Result<FileIndex> {
        Ok(self.indexer.open_file_index(path)?)
    }
    fn publish(
        &self,
        mirror: &Path,
        parquet: &Path,
        delta: Option<&Delta>,
    ) -> Result<bool> {
        let request = FileIndexRequest {
            document_root: mirror.parent().expect("mirror has a parent"),
            relative_path: Path::new(mirror.file_name().expect("mirror has a filename")),
        };
        let result = match delta {
            Some(delta) => {
                self.indexer
                    .update_normalized_file(
                        request,
                        parquet,
                        &delta.remove,
                        &delta.add,
                        self.options,
                    )?
            }
            None => self.indexer.index_normalized_file(request, self.options)?,
        };
        let Indexed(result) = result else { return Ok(false) };
        if let Err(error) = result.write_parquet(parquet) {
            let _ = remove_file(parquet.with_file_name(".index.parquet.tmp"));
            return Err(error.into());
        }
        Ok(true)
    }
    fn search(
        &self,
        indexes: Vec<FileIndex>,
        query: &str,
        top_k: usize,
    ) -> Result<Vec<LineHit>> {
        let view = FileIndex::compose("rag.resident", indexes)?;
        Ok(self.indexer.search(&view, query, top_k, self.options)?)
    }
}
