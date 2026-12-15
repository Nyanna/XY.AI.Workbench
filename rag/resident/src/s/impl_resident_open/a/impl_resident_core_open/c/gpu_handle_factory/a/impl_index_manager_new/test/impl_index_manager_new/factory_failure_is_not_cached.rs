use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn factory_failure_is_not_cached() {
    let (factory, controller) = registered(&["a"]);
    factory.fail_remaining.store(1, SeqCst);
    assert_eq!(
        controller.ensure(& idResidency("a"), & Scope::All),
        Err(ResidencyErrorResidency::Backend("factory failed".to_string()))
    );
    assert!(! controller.is_active(& idResidency("a")));
    assert_eq!(controller.active_count(), 0);
    assert_eq!(controller.ensure(& idResidency("a"), & Scope::All).unwrap().loaded, 3);
    assert_eq!(factory.create_calls.load(Ordering::SeqCst), 2);
}
