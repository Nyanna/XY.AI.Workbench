use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_residency::MockBackendResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::registered::registered;
use crate::d::scope::Scope::All;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn unregister_failure_keeps_registration() {
    let (factory, controller) = registered(&["a"]);
    controller.ensure(&idResidency("a"), &All).unwrap();
    let backend = factory.backend(&idResidency("a"));
    backend.fail_shutdown.store(true, SeqCst);
    assert_eq!(
        controller.unregister(& idResidency("a")), Err(ResidencyErrorResidency::Backend("shutdown failed"
        .to_string()))
    );
    assert_eq!(controller.registered_count(), 1);
    assert!(controller.is_active(& idResidency("a")));
    backend.fail_shutdown.store(false, SeqCst);
    assert_eq!(controller.unregister(& idResidency("a")), Ok(0));
    assert_eq!(controller.registered_count(), 0);
}
