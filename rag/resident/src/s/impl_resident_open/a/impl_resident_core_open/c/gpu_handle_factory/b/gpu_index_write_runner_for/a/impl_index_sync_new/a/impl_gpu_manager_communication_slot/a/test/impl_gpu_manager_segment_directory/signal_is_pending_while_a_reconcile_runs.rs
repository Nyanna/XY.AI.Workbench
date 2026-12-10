#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
use crate::e::reconciler::Reconciler;
use crate::a::lock::lock;

#[test]
fn signal_is_pending_while_a_reconcile_runs() {
    let f = FixtureFixture::new();
    f.manager.reconcile_iteration().unwrap();
    let _running = lock(&f.manager.inner.reconciler);
    assert!(f.manager.signal_pending());
}
