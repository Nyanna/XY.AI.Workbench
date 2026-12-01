use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
use crate::a::owned_payload::OwnedPayload;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::recording_advisor::RecordingAdvisor;
use crate::a::residency_error_index::ResidencyErrorIndex;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::br_::br;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::owned::owned;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::residency::residency;
use std::default::Default;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_entry_survives_advisor_failure() {
    let advisor = Arc::new(RecordingAdvisor {
        fail: true,
        ..Default::default()
    });
    let m = residency(Arc::new(MockIndexIndex::new(&[3])), &advisor, Duration::ZERO);
    assert_eq!(m.read_entry(EntryId(3), Some(br(3, 1, 0, 8))). await, Ok(owned(3)));
}
