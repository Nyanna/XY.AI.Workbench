use crate::d::index::Index;
use crate::e::index_slot::IndexSlot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
use std::option::Option::Some;
use std::option::Option;
use std::sync::Arc;
use std::sync::OnceLock;

pub(crate) fn slot_with(index: Option<Arc<MockIndexIndex>>) -> IndexSlot {
    let slot: IndexSlot = Arc::new(OnceLock::new());
    if let Some(index) = index {
        let dynamic: Arc<dyn Index> = index;
        assert!(slot.set(dynamic).is_ok());
    }
    slot
}
