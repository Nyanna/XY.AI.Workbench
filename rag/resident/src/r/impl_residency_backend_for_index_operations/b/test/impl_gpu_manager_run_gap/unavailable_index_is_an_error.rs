#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::missing_index::MissingIndex;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::build_fixture::buildFixture;
use std::sync::Arc;

#[test]
fn unavailable_index_is_an_error() {
    let (_services, _queue, manager) = buildFixture(Arc::new(MissingIndex));
    let err = manager.reconcile_iteration().unwrap_err();
    assert!(matches!(err, GpuManagerError::Index(_)));
}
