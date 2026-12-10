use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

#[test]
fn unregister_without_backend_returns_zero() {
    let (factory, controller) = registered(&["a"]);
    assert_eq!(controller.unregister(& idResidency("a")), Ok(0));
    assert_eq!(controller.registered_count(), 0);
    assert_eq!(factory.create_calls.load(Ordering::SeqCst), 0);
}
