use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
use crate::h::impl_index_manager_status::a::manager_status::ManagerStatus;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::manager_residency::managerResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::setup_residency::setupResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_residency::specResidency;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn register_is_lazy() {
    let (factory, controller) = setupResidency();
    let mgr = managerResidency("a");
    controller.register(idResidency("a"), Arc::clone(&mgr), specResidency()).unwrap();
    assert_eq!(factory.create_calls.load(Ordering::SeqCst), 0);
    assert_eq!(controller.registered_count(), 1);
    assert_eq!(controller.active_count(), 0);
    assert!(! controller.is_active(& idResidency("a")));
    assert!(! controller.is_resident(& idResidency("a"), EntryId(1)));
    let status = mgr.status();
    assert!(! status.attached);
    assert!(! status.active);
}
