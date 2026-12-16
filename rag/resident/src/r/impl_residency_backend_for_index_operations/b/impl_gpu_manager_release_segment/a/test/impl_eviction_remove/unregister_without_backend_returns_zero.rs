use crate::a::index_id::IndexId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::registered::registered;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

#[test]
fn unregister_without_backend_returns_zero() {
    let (factory, controller) = registered(&["a"]);
    assert_eq!(controller.unregister(& idResidency("a")), Ok(0));
    assert_eq!(controller.registered_count(), 0);
    assert_eq!(factory.create_calls.load(Ordering::SeqCst), 0);
}
