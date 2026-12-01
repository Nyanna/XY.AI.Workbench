use crate::a::advice::Advice;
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
use std::clone::Clone;
use std::default::Default;
use std::ops::Deref;
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn auto_maps_entries_to_byte_ranges() {
    let advisor = Arc::new(RecordingAdvisor::default());
    let index = Arc::new(
        MockIndexIndex::new(&[10, 11, 12, 20])
            .with_ranges(vec![br(10, 3, 0, 30), br(20, 1, 1000, 10),]),
    );
    let m = residency(index.clone(), &advisor, Duration::ZERO);
    let out = m
        .read_entries_auto(&[EntryId(20), EntryId(11), EntryId(10), EntryId(15)])
        .await
        .unwrap();
    assert_eq!(out, vec![owned(20), owned(11), owned(10), OwnedPayload::default()]);
    assert_eq!(* index.range_calls.lock().unwrap(), vec![(10, 20)]);
    assert_eq!(
        advisor.calls(), vec![(1000, 10, Advice::Random), (0, 30, Advice::Random)]
    );
}
