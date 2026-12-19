use crate::e::entry_store::EntryStore;
use crate::a::index_id::IndexId;
use crate::f::index_saver::IndexSaver;
use parking_lot::Mutex;
use std::sync::Arc;
use std::time::{Instant, SystemTime};
use std::fs::metadata;
use std::path::Path;
/// A named, persistent index: entries live in `store`, `saver` writes them back to its file.
pub(crate) struct IndexStore {
    pub(crate) id: IndexId,
    pub(crate) store: Arc<EntryStore>,
    pub(crate) saver: IndexSaver,
    pub(crate) ingest: Mutex<()>,
    pub(crate) persistence: Mutex<IndexPersistence>,
}
#[derive(Default)]
pub(crate) struct IndexPersistence {
    pub(crate) lazy: bool,
    pub(crate) last_save: Option<Instant>,
}
impl IndexPersistence {
    pub(crate) fn for_path(path: &Path) -> Self {
        let now = Instant::now();
        let last_save = metadata(path)
            .ok()
            .and_then(|meta| meta.modified().ok())
            .and_then(|modified| {
                now.checked_sub(
                    SystemTime::now().duration_since(modified).unwrap_or_default(),
                )
            });
        Self { lazy: false, last_save }
    }
}
