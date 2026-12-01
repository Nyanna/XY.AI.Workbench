use crate::a::entry_id::EntryId;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
use crate::b::payload_index::PayloadIndex;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::slot_with::slot_with;
use std::option::Option::None;
use std::time::Duration;

#[test]
fn read_direct_without_index_is_none() {
    let m = IndexResidency::new(slot_with(None), None, Duration::ZERO);
    assert!(m.read_direct(EntryId(1)).is_none());
}
