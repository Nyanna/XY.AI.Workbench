use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::g::index_store::IndexStore;
use std::clone::Clone;
use std::sync::Arc;

impl IndexStore {
    /// The index as handed to the engine builder.
    pub(crate) fn index(&self) -> Arc<dyn Index> {
        Arc::clone(&self.store) as Arc<dyn Index>
    }
}
