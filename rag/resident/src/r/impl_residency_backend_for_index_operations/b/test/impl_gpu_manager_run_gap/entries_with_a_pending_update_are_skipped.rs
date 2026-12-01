#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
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
