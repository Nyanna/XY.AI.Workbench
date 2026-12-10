use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;
use std::default::Default;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::atomic::Ordering;

#[test]
fn reconcile_forwards_to_active_backend() {
    let (factory, controller) = registered(&["a"]);
    controller.ensure(&idResidency("a"), &Scope::All).unwrap();
    let expected = ReconcileSummary {
        removed: 1,
        reloaded: 2,
        current: 5,
    };
    let backend = factory.backend(&idResidency("a"));
    *lock(&backend.reconcile_result) = Some(Ok(Some(expected)));
    assert_eq!(controller.reconcile(& idResidency("a")), Ok(expected));
    *lock(&backend.reconcile_result) = Some(Ok(None));
    assert_eq!(controller.reconcile(& idResidency("a")), Ok(ReconcileSummary::default()));
    *lock(&backend.reconcile_result) = Some(Err("boom".to_string()));
    assert_eq!(
        controller.reconcile(& idResidency("a")), Err(ResidencyErrorResidency::Backend("boom".to_string()))
    );
    assert_eq!(backend.reconcile_calls.load(Ordering::SeqCst), 3);
}
