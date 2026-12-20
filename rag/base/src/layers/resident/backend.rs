use std::fs::{copy, remove_file, rename};
use std::io::ErrorKind::NotFound;
use resident::FileIndexStatus::{Indexed, NoText, RebuildRequired};
use resident::ResidentError::IncompatibleFileIndex;
use Submitted::Enqueued;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use anyhow::{bail, Context, Result};
use futures::future::LocalBoxFuture;
use resident::{
    FileIndex, FileIndexDelta, FileIndexRequest, FileIndexStatus, FileIndexTicket,
    LineHit, Resident, TaskOptions,
};
use tempfile::{Builder, TempPath};
use std::time::Instant;
use std::fmt::Arguments;
pub(super) const NORMALIZER_ID: &str = "rag.trigram.v1";
pub(crate) type ResidentProgress = Arc<dyn Fn(Arguments<'_>) + Send + Sync>;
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
    fn submit(
        &self,
        mirror: &Path,
        parquet: &Path,
        delta: Option<&Delta>,
    ) -> Result<Submitted<Self::Pending>>;
    fn complete(&self, pending: Self::Pending) -> LocalBoxFuture<'static, Result<bool>>;
    fn search(
        &self,
        indexes: Vec<Self::Index>,
        query: &str,
        top_k: usize,
    ) -> Result<Vec<LineHit>>;
}
pub(super) struct ResidentBackend {
    pub(super) resident: Arc<Resident>,
    pub(super) options: TaskOptions,
    pub(super) search_progress: Option<ResidentProgress>,
    pub(super) progress: Option<Arc<dyn Fn(usize) + Send + Sync>>,
}
pub(super) struct Publication {
    ticket: FileIndexTicket,
    stage: Arc<TempPath>,
    mirror: PathBuf,
    parquet: PathBuf,
    incremental: bool,
}
fn submit_file(
    resident: &Resident,
    mirror: &Path,
    stage: &Arc<TempPath>,
    delta: Option<FileIndexDelta>,
    options: TaskOptions,
) -> Result<FileIndexTicket> {
    Ok(
        resident
            .submit_file_index_with_guard(
                FileIndexRequest {
                    document_root: mirror.parent().context("mirror has no parent")?,
                    relative_path: Path::new(
                        mirror.file_name().context("mirror has no filename")?,
                    ),
                    index_path: stage,
                    delta,
                    persist: true,
                },
                options,
                Arc::<TempPath>::clone(stage),
            )?,
    )
}
impl Backend for ResidentBackend {
    type Index = FileIndex;
    type Pending = Publication;
    fn open(&self, path: &Path) -> Result<FileIndex> {
        Ok(self.resident.open_file_index(path)?)
    }
    fn submit(
        &self,
        mirror: &Path,
        parquet: &Path,
        delta: Option<&Delta>,
    ) -> Result<Submitted<Publication>> {
        let stage = Builder::new()
            .prefix(".index-stage-")
            .tempfile_in(parquet.parent().context("index has no parent")?)?
            .into_temp_path();
        let delta = if let Some(delta) = delta {
            match copy(parquet, &stage) {
                Ok(_) => {
                    Some(FileIndexDelta {
                        remove: delta.remove.clone(),
                        add: delta.add.clone(),
                    })
                }
                Err(error) if error.kind() == NotFound => {
                    remove_file(&stage)?;
                    None
                }
                Err(error) => return Err(error.into()),
            }
        } else {
            remove_file(&stage)?;
            None
        };
        let stage = Arc::new(stage);
        let incremental = delta.is_some();
        let ticket = submit_file(&self.resident, mirror, &stage, delta, self.options)?;
        Ok(
            Enqueued(Publication {
                ticket,
                stage,
                mirror: mirror.to_owned(),
                parquet: parquet.to_owned(),
                incremental,
            }),
        )
    }
    fn complete(
        &self,
        publication: Publication,
    ) -> LocalBoxFuture<'static, Result<bool>> {
        let resident = Arc::clone(&self.resident);
        let options = self.options;
        let progress = self.progress.clone();
        Box::pin(async move {
            let Publication { ticket, stage, mirror, parquet, incremental } = publication;
            let mut status = Resident::complete_file_index(ticket).await;
            if incremental && matches!(status, Err(IncompatibleFileIndex)) {
                remove_file(stage.as_ref())?;
                status = Resident::complete_file_index(
                        submit_file(&resident, &mirror, &stage, None, options)?,
                    )
                    .await;
            }
            match status? {
                Indexed { embedded } => {
                    rename(stage.as_ref(), &parquet)?;
                    if let Some(report) = progress {
                        report(embedded);
                    }
                    Ok(true)
                }
                NoText => Ok(false),
                RebuildRequired => bail!("fresh staging index is incompatible"),
            }
        })
    }
    fn search(
        &self,
        indexes: Vec<FileIndex>,
        query: &str,
        top_k: usize,
    ) -> Result<Vec<LineHit>> {
        let Some(report) = &self.search_progress else {
            let view = FileIndex::compose("rag.resident", indexes)?;
            return Ok(
                self.resident.search_file_index(&view, query, top_k, self.options)?,
            );
        };
        let started = Instant::now();
        let view = FileIndex::compose("rag.resident", indexes);
        let mut phases = vec![
            format!("compose_view_us={}", started.elapsed().as_micros())
        ];
        let result = view
            .and_then(|view| {
                self.resident
                    .search_file_index_with_timings(
                        &view,
                        query,
                        top_k,
                        self.options,
                        |phase, elapsed| {
                            phases.push(format!("{phase}_us={}", elapsed.as_micros()));
                        },
                    )
            });
        report(format_args!("Resident search timings: {}", phases.join(" ")));
        Ok(result?)
    }
}
