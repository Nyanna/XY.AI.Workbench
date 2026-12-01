use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::mock_factory::MockFactory;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::id_residency::idResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::registered::registered;
use std::default::Default;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

#[test]
fn reconcile_without_backend_does_not_activate() {
    let (factory, controller) = registered(&["a"]);
    assert_eq!(controller.reconcile(& idResidency("a")), Ok(ReconcileSummary::default()));
    assert_eq!(factory.create_calls.load(Ordering::SeqCst), 0);
    assert!(! controller.is_active(& idResidency("a")));
}
