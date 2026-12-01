use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::mock_backend_residency::MockBackendResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::id_residency::idResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::registered::registered;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::atomic::Ordering;

#[test]
fn unregister_failure_keeps_registration() {
    let (factory, controller) = registered(&["a"]);
    controller.ensure(&idResidency("a"), &Scope::All).unwrap();
    let backend = factory.backend(&idResidency("a"));
    backend.fail_shutdown.store(true, Ordering::SeqCst);
    assert_eq!(
        controller.unregister(& idResidency("a")), Err(ResidencyErrorResidency::Backend("shutdown failed"
        .to_string()))
    );
    assert_eq!(controller.registered_count(), 1);
    assert!(controller.is_active(& idResidency("a")));
    backend.fail_shutdown.store(false, Ordering::SeqCst);
    assert_eq!(controller.unregister(& idResidency("a")), Ok(0));
    assert_eq!(controller.registered_count(), 0);
}
