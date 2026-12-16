use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::atomic::Ordering;

#[test]
fn unregister_failure_keeps_registration() {
    let (factory, controller) = registered(&["a"]);
    controller.ensure(&idResidency("a"), &Scope::All).unwrap();
    let backend = factory.backend(&idResidency("a"));
    backend.fail_shutdown.store(true, Ordering::SeqCst);
    assert_eq!(
        controller.unregister(& idResidency("a")), Err(ResidencyErrorResidency::Backend("shutdown failed"
        .to_string()))
    );
    assert_eq!(controller.registered_count(), 1);
    assert!(controller.is_active(& idResidency("a")));
    backend.fail_shutdown.store(false, Ordering::SeqCst);
    assert_eq!(controller.unregister(& idResidency("a")), Ok(0));
    assert_eq!(controller.registered_count(), 0);
}
