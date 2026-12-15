use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_residency::MockBackendResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::registered::registered;
use std::result::Result::Ok;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::atomic::Ordering;

#[test]
fn pending_reflects_backend() {
    let (factory, controller) = registered(&["a"]);
    assert_eq!(controller.pending(& idResidency("a")), Ok(false));
    assert_eq!(factory.create_calls.load(Ordering::SeqCst), 0);
    controller.ensure(&idResidency("a"), &All).unwrap();
    assert_eq!(controller.pending(& idResidency("a")), Ok(false));
    factory.backend(&idResidency("a")).pending.store(true, SeqCst);
    assert_eq!(controller.pending(& idResidency("a")), Ok(true));
}
