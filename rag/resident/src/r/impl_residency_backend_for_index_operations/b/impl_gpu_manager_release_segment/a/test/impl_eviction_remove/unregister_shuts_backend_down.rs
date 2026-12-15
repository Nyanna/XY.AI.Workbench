use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_residency::MockBackendResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::manager_residency::managerResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::registered::registered;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_residency::specResidency;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::atomic::Ordering;

#[test]
fn unregister_shuts_backend_down() {
    let (factory, controller) = registered(&["a"]);
    controller.ensure(&idResidency("a"), &All).unwrap();
    let backend = factory.backend(&idResidency("a"));
    backend.shutdown_count.store(5, SeqCst);
    assert_eq!(controller.unregister(& idResidency("a")), Ok(5));
    assert_eq!(backend.shutdown_calls.load(Ordering::SeqCst), 1);
    assert_eq!(controller.registered_count(), 0);
    assert_eq!(controller.active_count(), 0);
    assert_eq!(
        controller.ensure(& idResidency("a"), & Scope::All),
        Err(ResidencyErrorResidency::UnknownIndex(idResidency("a")))
    );
    controller.register(idResidency("a"), managerResidency("a"), specResidency()).unwrap();
}
