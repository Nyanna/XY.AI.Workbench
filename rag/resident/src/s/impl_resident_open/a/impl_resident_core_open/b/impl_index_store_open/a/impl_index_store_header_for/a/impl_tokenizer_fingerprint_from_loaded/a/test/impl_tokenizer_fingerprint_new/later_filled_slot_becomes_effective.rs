use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
use crate::b::payload_index::PayloadIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::slot_with::slot_with;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn later_filled_slot_becomes_effective() {
    let slot = slot_with(None);
    let m = IndexResidency::new(slot.clone(), None, Duration::ZERO);
    assert!(m.read_direct(EntryId(1)).is_none());
    let index: Arc<dyn Index> = Arc::new(MockIndexIndex::new(&[1]));
    assert!(slot.set(index).is_ok());
    assert!(m.read_direct(EntryId(1)).is_some());
}
