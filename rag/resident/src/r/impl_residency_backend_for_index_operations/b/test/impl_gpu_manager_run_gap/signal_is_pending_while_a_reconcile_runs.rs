#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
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
