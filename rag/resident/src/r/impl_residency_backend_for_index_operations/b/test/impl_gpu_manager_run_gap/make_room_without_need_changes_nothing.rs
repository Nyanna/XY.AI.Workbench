use crate::b::eviction_decision::EvictionDecision;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;

#[test]
fn make_room_without_need_changes_nothing() {
    let f = FixtureFixture::new();
    f.resident(3);
    let outcome = f.manager.make_room(1).unwrap();
    assert!(outcome.decisions.is_empty());
    assert_eq!(f.manager.segment_count(), 1);
}
