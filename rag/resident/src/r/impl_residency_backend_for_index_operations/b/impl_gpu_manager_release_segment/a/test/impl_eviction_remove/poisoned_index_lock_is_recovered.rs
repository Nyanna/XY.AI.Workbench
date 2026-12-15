use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_residency::MockBackendResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::registered::registered;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Ok;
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
