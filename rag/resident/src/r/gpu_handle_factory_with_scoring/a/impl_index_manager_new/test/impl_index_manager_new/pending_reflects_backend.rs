use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

#[test]
fn pending_reflects_backend() {
    let (factory, controller) = registered(&["a"]);
    assert_eq!(controller.pending(& idResidency("a")), Ok(false));
    assert_eq!(factory.create_calls.load(Ordering::SeqCst), 0);
    controller.ensure(&idResidency("a"), &Scope::All).unwrap();
    assert_eq!(controller.pending(& idResidency("a")), Ok(false));
    factory.backend(&idResidency("a")).pending.store(true, Ordering::SeqCst);
    assert_eq!(controller.pending(& idResidency("a")), Ok(true));
}
