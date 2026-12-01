#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fresh_index::FreshIndex;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::loaded_queue::LoadedQueue;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::build_fixture::buildFixture;
use std::sync::Arc;

#[test]
fn vanished_index_ends_the_iteration() {
    let (_services, _queue, manager) = buildFixture(Arc::new(FreshIndex));
    assert!(manager.reconcile_iteration().unwrap().is_some());
    assert!(manager.reconcile_iteration().unwrap().is_none());
}
