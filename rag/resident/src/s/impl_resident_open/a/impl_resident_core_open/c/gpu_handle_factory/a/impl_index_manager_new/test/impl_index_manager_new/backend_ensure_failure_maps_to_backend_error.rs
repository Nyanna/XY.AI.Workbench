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
use std::result::Result::Err;
use std::string::ToString;
use std::sync::atomic::Ordering;

#[test]
fn backend_ensure_failure_maps_to_backend_error() {
    let (factory, controller) = registered(&["a"]);
    factory.backend(&idResidency("a")).fail_ensure.store(true, Ordering::SeqCst);
    assert_eq!(
        controller.ensure(& idResidency("a"), & Scope::All),
        Err(ResidencyErrorResidency::Backend("ensure failed".to_string()))
    );
    assert!(controller.is_active(& idResidency("a")));
}
