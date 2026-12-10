use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;
use std::sync::atomic::Ordering;

#[test]
fn run_gap_sums_active_backends_only() {
    let (factory, controller) = registered(&["a", "b", "c"]);
    assert_eq!(controller.run_gap(), 0);
    factory.backend(&idResidency("a")).gap_units.store(3, Ordering::SeqCst);
    factory.backend(&idResidency("b")).gap_units.store(4, Ordering::SeqCst);
    factory.backend(&idResidency("c")).gap_units.store(100, Ordering::SeqCst);
    controller.ensure(&idResidency("a"), &Scope::All).unwrap();
    controller.ensure(&idResidency("b"), &Scope::All).unwrap();
    assert_eq!(controller.run_gap(), 7);
    assert_eq!(controller.run_gap(), 7);
    assert_eq!(controller.active_count(), 2);
    assert_eq!(controller.registered_count(), 3);
}
