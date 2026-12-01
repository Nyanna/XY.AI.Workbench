use crate::a::access_method::AccessMethod;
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
use std::result::Result::Ok;
use std::sync::Arc;
use std::time::Duration;
use std::vec::Vec;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn auto_without_range_method_reads_without_hint() {
    let advisor = Arc::new(RecordingAdvisor::default());
    let mut index = MockIndexIndex::new(&[1]).with_ranges(vec![br(1, 1, 0, 10)]);
    index.methods = Vec::new();
    let index = Arc::new(index);
    let m = residency(index.clone(), &advisor, Duration::ZERO);
    assert_eq!(m.read_entries_auto(& [EntryId(1)]). await, Ok(vec![owned(1)]));
    assert!(index.range_calls.lock().unwrap().is_empty());
    assert!(advisor.calls().is_empty());
}
