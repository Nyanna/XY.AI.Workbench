use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
use crate::a::owned_payload::OwnedPayload;
use crate::a::residency_error_index::ResidencyErrorIndex;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::slot_with::slot_with;
use std::option::Option::None;
use std::result::Result::Err;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_entries_not_attached_fails() {
    let m = IndexResidency::new(slot_with(None), None, Duration::ZERO);
    assert_eq!(
        m.read_entries(& [(EntryId(1), None)]). await, Err(ResidencyErrorIndex::NotAttached)
    );
    assert_eq!(
        m.read_entries_auto(& [EntryId(1)]). await, Err(ResidencyErrorIndex::NotAttached)
    );
}
