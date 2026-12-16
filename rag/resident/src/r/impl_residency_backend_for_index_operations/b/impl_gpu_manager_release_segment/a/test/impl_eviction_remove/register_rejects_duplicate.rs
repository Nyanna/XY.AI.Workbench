use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::manager_residency::managerResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::registered::registered;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_residency::specResidency;
use std::result::Result::Err;

#[test]
fn register_rejects_duplicate() {
    let (_, controller) = registered(&["a"]);
    assert_eq!(
        controller.register(idResidency("a"), managerResidency("a"), specResidency()),
        Err(ResidencyErrorResidency::AlreadyRegistered(idResidency("a")))
    );
    assert_eq!(controller.registered_count(), 1);
}
