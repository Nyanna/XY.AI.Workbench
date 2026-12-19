use crate::a::access_method::AccessMethod;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::a::payload_ref::PayloadRef;
use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::Index as ResidentIndexError;
use crate::a::save_outcome::SaveOutcome;
use crate::a::stamp::Stamp;
use crate::b::index_error::IndexError;
use crate::b::index_header::IndexHeader;
use crate::b::payload_index::PayloadIndex;
use crate::c::stamp_observer::StampObserver;
use crate::d::index::Index;
use crate::g::index_store::IndexStore;
use crate::i::file_index_view::FileIndexView;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;
/// An ordinary index handle, backed by one Parquet or an ordered delegate wrapper.
pub struct FileIndex {
    pub(super) index: Arc<dyn Index>,
    pub(super) header: Option<IndexHeader>,
    pub(super) source: Arc<
        dyn Fn(EntryId) -> Result<usize, ResidentError> + Send + Sync,
    >,
    sources: usize,
}
#[derive(Debug, Clone, PartialEq)]
pub struct LineHit {
    /// Ordinal in the caller's ordered file-index list (zero for a single file).
    pub source: usize,
    /// One-based, half-open lines in the input source, never normalized byte offsets.
    pub line_range: Range<usize>,
    pub score: f32,
}
impl FileIndex {
    pub(super) fn open(
        path: &Path,
        header: &IndexHeader,
    ) -> Result<Self, ResidentError> {
        let index = Arc::new(IndexStore::open_path(path, header)?);
        Ok(Self {
            index,
            header: Some(header.clone()),
            source: Arc::new(|_| Ok(0)),
            sources: 1,
        })
    }
    pub(super) fn from_store(index: Arc<IndexStore>) -> Self {
        let header = index.store.header.clone();
        Self {
            index,
            header: Some(header),
            source: Arc::new(|_| Ok(0)),
            sources: 1,
        }
    }
    /// Enables saving on a write when the last save is more than 180 seconds old.
    pub fn set_lazy_persistence(&self, enabled: bool) -> Result<(), ResidentError> {
        if self.index.set_lazy_persistence(enabled) {
            Ok(())
        } else {
            Err(
                ResidentIndexError(
                    "lazy persistence requires an individual index".into(),
                ),
            )
        }
    }
    /// Consumes the children so their mutations cannot bypass the wrapper's stamp mapping.
    /// Saves remain directed at each child's existing Parquet path; there is no aggregate file.
    pub fn compose(name: &str, children: Vec<Self>) -> Result<Self, ResidentError> {
        if name.trim().is_empty() {
            return Err(ResidentIndexError("index name must not be empty".into()));
        }
        let header = children.iter().find_map(|child| child.header.clone());
        let mut routes = Vec::with_capacity(children.len());
        let mut sources = 0usize;
        for child in &children {
            if let (Some(expected), Some(actual)) = (&header, &child.header) {
                if expected != actual {
                    return Err(
                        ResidentIndexError("incompatible file index headers".into()),
                    );
                }
            }
            routes.push((sources, Arc::clone(&child.source)));
            sources = sources
                .checked_add(child.sources)
                .ok_or_else(|| ResidentIndexError("too many sources".into()))?;
        }
        let children = children
            .into_iter()
            .map(|child| Box::new(child) as Box<dyn Index>)
            .collect();
        let view = Arc::new(
            FileIndexView::named(IndexId(name.to_owned()), children)
                .map_err(|error| ResidentIndexError(
                    format!("cannot compose file indexes: {error:?}"),
                ))?,
        );
        let routing = Arc::clone(&view);
        let source = Arc::new(move |id| {
            let (ordinal, local) = routing
                .split(id)
                .ok_or_else(|| ResidentIndexError("invalid view entry ID".into()))?;
            let (offset, source) = &routes[ordinal];
            Ok(offset + source(local)?)
        });
        Ok(Self {
            index: view,
            header,
            source,
            sources,
        })
    }
    pub fn name(&self) -> String {
        self.index.id().0
    }
    /// Explicitly persists delegated mutations. A search does not call this operation.
    pub fn save(&self) -> Result<(), ResidentError> {
        self.index
            .save()
            .map(|_| ())
            .map_err(|error| ResidentIndexError(
                format!("saving {}: {error:?}", self.name()),
            ))
    }
}
impl Index for FileIndex {
    fn id(&self) -> IndexId {
        self.index.id()
    }
    fn dtype(&self) -> DTypeD {
        self.index.dtype()
    }
    fn access_methods(&self) -> &[AccessMethod] {
        &[]
    }
    fn read(&self, id: EntryId) -> PayloadIndex {
        self.index.read(id)
    }
    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.index.stamp(id)
    }
    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        self.index.stamps()
    }
    fn subscribe(&self) -> StampObserver {
        self.index.subscribe()
    }
    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        self.index.write(id, payload)
    }
    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        self.index.delete(id)
    }
    fn save(&self) -> Result<SaveOutcome, IndexError> {
        self.index.save()
    }
}
#[cfg(test)]
#[path = "test/file_index.rs"]
mod tests;
