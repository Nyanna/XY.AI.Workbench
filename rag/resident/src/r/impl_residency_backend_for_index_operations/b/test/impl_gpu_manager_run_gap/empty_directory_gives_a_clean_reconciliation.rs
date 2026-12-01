#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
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
