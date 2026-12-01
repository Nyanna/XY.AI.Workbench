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
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

#[test]
fn pending_reflects_backend() {
    let (factory, controller) = registered(&["a"]);
    assert_eq!(controller.pending(& idResidency("a")), Ok(false));
    assert_eq!(factory.create_calls.load(Ordering::SeqCst), 0);
    controller.ensure(&idResidency("a"), &Scope::All).unwrap();
    assert_eq!(controller.pending(& idResidency("a")), Ok(false));
    factory.backend(&idResidency("a")).pending.store(true, Ordering::SeqCst);
    assert_eq!(controller.pending(& idResidency("a")), Ok(true));
}
