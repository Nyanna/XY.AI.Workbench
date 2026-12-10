use crate::b::eviction_decision::EvictionDecision;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;

#[test]
fn make_room_without_need_changes_nothing() {
    let f = FixtureFixture::new();
    f.resident(3);
    let outcome = f.manager.make_room(1).unwrap();
    assert!(outcome.decisions.is_empty());
    assert_eq!(f.manager.segment_count(), 1);
}
