use std::fs::remove_file;
use resident::FileIndexOutcome::Indexed;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use anyhow::Result;
use futures::future::LocalBoxFuture;
use self::Submitted::{Enqueued, Finished};
use resident::FileIndexSubmission::{Pending, Ready};
use resident::{
    FileIndex, FileIndexOutcome, FileIndexRequest, FileIndexer, LineHit,
    PendingFileIndex, TaskOptions,
};
pub(super) const NORMALIZER_ID: &str = "rag.trigram.v1";
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Delta {
    pub(super) remove: Vec<Range<usize>>,
    pub(super) add: Vec<Range<usize>>,
}
pub(super) enum Submitted<P> {
    Finished(bool),
    Enqueued(P),
}
pub(super) trait Backend {
    type Index;
    type Pending;
    fn open(&self, path: &Path) -> Result<Self::Index>;
    /// Enqueues the publication without waiting for embeddings.
    fn submit(
        &self,
        mirror: &Path,
        parquet: &Path,
        delta: Option<&Delta>,
    ) -> Result<Submitted<Self::Pending>>;
    /// Resolves to whether a Parquet was published.
    fn complete(&self, pending: Self::Pending) -> LocalBoxFuture<'static, Result<bool>>;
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
pub(super) struct Publication {
    pending: PendingFileIndex,
    parquet: PathBuf,
}
fn write_outcome(outcome: FileIndexOutcome, parquet: &Path) -> Result<bool> {
    let Indexed(result) = outcome else { return Ok(false) };
    if let Err(error) = result.write_parquet(parquet) {
        let _ = remove_file(parquet.with_file_name(".index.parquet.tmp"));
        return Err(error.into());
    }
    Ok(true)
}
impl Backend for ResidentBackend {
    type Index = FileIndex;
    type Pending = Publication;
    fn open(&self, path: &Path) -> Result<FileIndex> {
        Ok(self.indexer.open_file_index(path)?)
    }
    fn submit(
        &self,
        mirror: &Path,
        parquet: &Path,
        delta: Option<&Delta>,
    ) -> Result<Submitted<Publication>> {
        let request = FileIndexRequest {
            document_root: mirror.parent().expect("mirror has a parent"),
            relative_path: Path::new(mirror.file_name().expect("mirror has a filename")),
        };
        let submission = match delta {
            Some(delta) => {
                self.indexer
                    .submit_normalized_update(
                        request,
                        parquet,
                        &delta.remove,
                        &delta.add,
                        self.options,
                    )?
            }
            None => self.indexer.submit_normalized_file(request, self.options)?,
        };
        match submission {
            Ready(outcome) => write_outcome(outcome, parquet).map(Finished),
            Pending(pending) => {
                Ok(
                    Enqueued(Publication {
                        pending,
                        parquet: parquet.to_owned(),
                    }),
                )
            }
        }
    }
    fn complete(
        &self,
        publication: Publication,
    ) -> LocalBoxFuture<'static, Result<bool>> {
        let indexer = Arc::clone(&self.indexer);
        Box::pin(async move {
            let outcome = indexer.complete(publication.pending).await?;
            write_outcome(outcome, &publication.parquet)
        })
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
