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
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_entries_panicking_task_reports_abort() {
    let mut index = MockIndexIndex::new(&[1, 2]);
    index.panic_on = Some(2);
    let m = IndexResidency::new(slot_with(Some(Arc::new(index))), None, Duration::ZERO);
    assert_eq!(
        m.read_entries(& [(EntryId(1), None), (EntryId(2), None)]). await,
        Err(ResidencyErrorIndex::TaskAborted)
    );
}
