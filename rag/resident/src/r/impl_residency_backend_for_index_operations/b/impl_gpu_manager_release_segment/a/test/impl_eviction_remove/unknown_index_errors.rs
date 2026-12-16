use crate::a::ensure_summary::EnsureSummary;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::h::residency_controller::ResidencyController;
use crate::d::scope::Scope;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::setup_residency::setupResidency;
use crate::b::residency_error_residency::ResidencyErrorResidency::UnknownIndex;
use std::clone::Clone;
use std::result::Result::Err;

#[test]
fn unknown_index_errors() {
    let (_, controller) = setupResidency();
    let unknown = UnknownIndex(idResidency("x"));
    assert_eq!(controller.ensure(& idResidency("x"), & Scope::All), Err(unknown.clone()));
    assert_eq!(controller.reconcile(& idResidency("x")), Err(unknown.clone()));
    assert_eq!(controller.pending(& idResidency("x")), Err(unknown.clone()));
    assert_eq!(controller.unregister(& idResidency("x")), Err(unknown));
    assert!(! controller.is_resident(& idResidency("x"), EntryId(1)));
    assert!(! controller.is_active(& idResidency("x")));
}
