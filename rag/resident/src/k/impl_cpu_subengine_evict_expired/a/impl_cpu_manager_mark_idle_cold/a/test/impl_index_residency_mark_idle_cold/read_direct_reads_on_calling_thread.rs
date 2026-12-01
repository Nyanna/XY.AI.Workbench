use crate::a::entry_id::EntryId;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
use crate::b::payload_index::PayloadIndex;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::slot_with::slot_with;
use std::clone::Clone;
use std::ops::Deref;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn read_direct_reads_on_calling_thread() {
    let index = Arc::new(MockIndexIndex::new(&[1]));
    let m = IndexResidency::new(slot_with(Some(index.clone())), None, Duration::ZERO);
    let p = m.read_direct(EntryId(1)).unwrap();
    assert_eq!(&* p.vector, & [1u8; 4] [..]);
    assert!(m.read_direct(EntryId(9)).unwrap().vector.is_empty());
    assert_eq!(* index.reads.lock().unwrap(), vec![1, 9]);
}
