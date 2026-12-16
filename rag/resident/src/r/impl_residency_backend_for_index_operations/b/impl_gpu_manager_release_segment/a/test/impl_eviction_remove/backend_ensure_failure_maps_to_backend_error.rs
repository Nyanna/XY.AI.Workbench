use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_residency::MockBackendResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::registered::registered;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn backend_ensure_failure_maps_to_backend_error() {
    let (factory, controller) = registered(&["a"]);
    factory.backend(&idResidency("a")).fail_ensure.store(true, SeqCst);
    assert_eq!(
        controller.ensure(& idResidency("a"), & Scope::All),
        Err(ResidencyErrorResidency::Backend("ensure failed".to_string()))
    );
    assert!(controller.is_active(& idResidency("a")));
}
