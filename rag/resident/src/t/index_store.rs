use crate::a::index_id::IndexId;
use crate::e::entry_store::EntryStore;
use crate::f::index_saver::IndexSaver;
use std::sync::Arc;
use parking_lot::Mutex;
/// A named, persistent index: entries live in `store`, `saver` writes them back to its file.
pub(crate) struct IndexStore {
    pub(crate) id: IndexId,
    pub(crate) store: Arc<EntryStore>,
    pub(crate) saver: IndexSaver,
    pub(crate) ingest: Mutex<()>,
}
