use crate::b::byte_range::ByteRange;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::br_::br;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::slot_with::slot_with;
use std::option::Option::None;
use std::time::Duration;
use std::time::Instant;

#[test]
fn without_advisor_nothing_happens() {
    let m = IndexResidency::new(slot_with(None), None, Duration::ZERO);
    m.secure_residency(br(0, 1, 0, 8));
    assert_eq!(m.mark_idle_cold(Instant::now()), 0);
}
