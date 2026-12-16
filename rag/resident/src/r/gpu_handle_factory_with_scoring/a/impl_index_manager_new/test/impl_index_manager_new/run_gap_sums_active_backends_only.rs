use crate::d::scope::Scope::All;
use std::sync::atomic::Ordering::SeqCst;
use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;

#[test]
fn run_gap_sums_active_backends_only() {
    let (factory, controller) = registered(&["a", "b", "c"]);
    assert_eq!(controller.run_gap(), 0);
    factory.backend(&idResidency("a")).gap_units.store(3, SeqCst);
    factory.backend(&idResidency("b")).gap_units.store(4, SeqCst);
    factory.backend(&idResidency("c")).gap_units.store(100, SeqCst);
    controller.ensure(&idResidency("a"), &All).unwrap();
    controller.ensure(&idResidency("b"), &All).unwrap();
    assert_eq!(controller.run_gap(), 7);
    assert_eq!(controller.run_gap(), 7);
    assert_eq!(controller.active_count(), 2);
    assert_eq!(controller.registered_count(), 3);
}
