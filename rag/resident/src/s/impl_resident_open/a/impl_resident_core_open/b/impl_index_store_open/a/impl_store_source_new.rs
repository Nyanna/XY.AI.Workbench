use crate::e::entry_store::EntryStore;
use crate::f::store_source::StoreSource;
use std::sync::Arc;

impl StoreSource {
    pub(crate) fn new(store: Arc<EntryStore>) -> Self {
        StoreSource { store }
    }
}

#[cfg(test)]
#[path = "test/impl_store_source_new.rs"]
mod tests;
