#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
use crate::a::stamp::Stamp;

#[test]
fn entries_with_a_pending_update_are_skipped() {
    let f = FixtureFixture::new();
    f.resident(2);
    f.put(1, 2, 50.0);
    assert_eq!(f.manager.reconcile_iteration().unwrap().unwrap().reloaded, 1);
    f.put(1, 2, 60.0);
    let outcome = f.manager.reconcile_iteration().unwrap().unwrap();
    assert_eq!(outcome.skipped_pending, 1);
    assert_eq!(outcome.reloaded, 0);
    assert_eq!(f.manager.pending_updates(), 1);
}
