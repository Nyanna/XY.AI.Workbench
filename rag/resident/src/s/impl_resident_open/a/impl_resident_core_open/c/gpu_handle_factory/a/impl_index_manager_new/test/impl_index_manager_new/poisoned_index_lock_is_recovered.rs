use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use crate::d::scope::Scope::All;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn poisoned_index_lock_is_recovered() {
    let (factory, controller) = registered(&["a"]);
    factory.backend(&idResidency("a")).panic_in_ensure.store(true, SeqCst);
    let result = catch_unwind(
        AssertUnwindSafe(|| {
            let _ = controller.ensure(&idResidency("a"), &All);
        }),
    );
    assert!(result.is_err());
    assert_eq!(controller.ensure(& idResidency("a"), & Scope::All).unwrap().loaded, 3);
    assert!(controller.reconcile(& idResidency("a")).is_ok());
    assert_eq!(controller.unregister(& idResidency("a")), Ok(0));
}
