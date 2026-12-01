use crate::a::advice::Advice;
use crate::b::byte_range::ByteRange;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::recording_advisor::RecordingAdvisor;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::br_::br;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::residency::residency;
use std::default::Default;
use std::ops::Add;
use std::option::Option::Some;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;

#[test]
fn mark_idle_cold_respects_threshold() {
    let advisor = Arc::new(RecordingAdvisor::default());
    let m = residency(Arc::new(MockIndexIndex::new(&[])), &advisor, Duration::from_secs(10));
    m.secure_residency(br(0, 1, 0, 8));
    assert_eq!(m.mark_idle_cold(Instant::now()), 0);
    assert_eq!(m.mark_idle_cold(Instant::now() + Duration::from_secs(9)), 0);
    let later = Instant::now() + Duration::from_secs(10);
    assert_eq!(m.mark_idle_cold(later), 1);
    assert_eq!(advisor.calls().last(), Some(& (0, 8, Advice::Cold)));
    assert_eq!(m.mark_idle_cold(later), 0);
}
