#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
use crate::b::reconciliation::Reconciliation;

#[test]
fn empty_directory_gives_a_clean_reconciliation() {
    let f = FixtureFixture::new();
    let outcome = f.manager.reconcile_iteration().unwrap().unwrap();
    assert!(outcome.reconciliation.clean);
    assert_eq!(
        (outcome.queued_unbinds, outcome.reloaded, outcome.skipped_pending, outcome
        .failed), (0, 0, 0, 0)
    );
}
