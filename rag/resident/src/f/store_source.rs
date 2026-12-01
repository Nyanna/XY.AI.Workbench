use crate::e::entry_store::EntryStore;
use std::sync::Arc;

/// Snapshot source backed by an `EntryStore`.
pub(crate) struct StoreSource {
    pub(crate) store: Arc<EntryStore>,
}
