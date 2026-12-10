use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::manager_residency::managerResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::setup_residency::setupResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::spec_residency::specResidency;
use std::result::Result::Err;

#[test]
fn register_rejects_invalid_spec() {
    let (_, controller) = setupResidency();
    let zero_dim = IndexSpec { dim: 0, ..specResidency() };
    let small = IndexSpec {
        segment_bytes: 511,
        ..specResidency()
    };
    let overflow = IndexSpec {
        dim: u32::MAX,
        ..specResidency()
    };
    for bad in [zero_dim, small, overflow] {
        assert_eq!(
            controller.register(idResidency("a"), managerResidency("a"), bad),
            Err(ResidencyErrorResidency::InvalidSpec)
        );
    }
    assert_eq!(controller.registered_count(), 0);
    let exact = IndexSpec {
        segment_bytes: 512,
        ..specResidency()
    };
    controller.register(idResidency("a"), managerResidency("a"), exact).unwrap();
}
