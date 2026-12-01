use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::e::index_slot::IndexSlot;
use std::sync::Arc;
use std::sync::OnceLock;

pub(crate) fn attachedIndex(index: Arc<EntryStore>) -> IndexSlot {
    let slot: IndexSlot = Arc::new(OnceLock::new());
    let dynamic: Arc<dyn Index> = index;
    assert!(slot.set(dynamic).is_ok());
    slot
}
