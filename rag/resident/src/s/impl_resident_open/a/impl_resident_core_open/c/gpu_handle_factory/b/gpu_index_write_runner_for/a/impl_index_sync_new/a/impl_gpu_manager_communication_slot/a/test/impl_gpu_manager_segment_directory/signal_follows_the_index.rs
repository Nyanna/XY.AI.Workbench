#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
use crate::a::stamp::Stamp;

#[test]
fn signal_follows_the_index() {
    let f = FixtureFixture::new();
    assert!(! f.manager.signal_pending());
    f.manager.reconcile_iteration().unwrap();
    assert!(! f.manager.signal_pending());
    f.put(1, 2, 1.0);
    assert!(f.manager.signal_pending());
    f.manager.reconcile_iteration().unwrap();
    assert!(! f.manager.signal_pending());
}
