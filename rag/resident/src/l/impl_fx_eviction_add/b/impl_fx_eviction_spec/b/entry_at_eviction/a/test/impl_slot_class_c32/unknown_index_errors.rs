use crate::a::ensure_summary::EnsureSummary;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::mock_factory::MockFactory;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::id_residency::idResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::setup_residency::setupResidency;
use std::clone::Clone;
use std::result::Result::Err;

#[test]
fn unknown_index_errors() {
    let (_, controller) = setupResidency();
    let unknown = ResidencyErrorResidency::UnknownIndex(idResidency("x"));
    assert_eq!(controller.ensure(& idResidency("x"), & Scope::All), Err(unknown.clone()));
    assert_eq!(controller.reconcile(& idResidency("x")), Err(unknown.clone()));
    assert_eq!(controller.pending(& idResidency("x")), Err(unknown.clone()));
    assert_eq!(controller.unregister(& idResidency("x")), Err(unknown));
    assert!(! controller.is_resident(& idResidency("x"), EntryId(1)));
    assert!(! controller.is_active(& idResidency("x")));
}
