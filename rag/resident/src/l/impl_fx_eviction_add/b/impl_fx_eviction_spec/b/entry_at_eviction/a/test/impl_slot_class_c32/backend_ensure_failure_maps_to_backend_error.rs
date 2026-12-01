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
use std::string::ToString;
use std::sync::atomic::Ordering;

#[test]
fn backend_ensure_failure_maps_to_backend_error() {
    let (factory, controller) = registered(&["a"]);
    factory.backend(&idResidency("a")).fail_ensure.store(true, Ordering::SeqCst);
    assert_eq!(
        controller.ensure(& idResidency("a"), & Scope::All),
        Err(ResidencyErrorResidency::Backend("ensure failed".to_string()))
    );
    assert!(controller.is_active(& idResidency("a")));
}
