use crate::a::ensure_summary::EnsureSummary;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::b::index_spec::IndexSpec;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::id_residency::idResidency;
use crate::a::lock::lock;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::registered::registered;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::spec_residency::specResidency;
use std::ops::Deref;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn ensure_creates_backend_once_and_loads() {
    let (factory, controller) = registered(&["a"]);
    let first = controller.ensure(&idResidency("a"), &Scope::All).unwrap();
    assert_eq!(first.loaded, 3);
    let second = controller.ensure(&idResidency("a"), &Scope::All).unwrap();
    assert_eq!(second.loaded, 0);
    assert_eq!(second.already_resident, 3);
    assert_eq!(factory.create_calls.load(Ordering::SeqCst), 1);
    assert_eq!(* lock(& factory.last_spec), Some(specResidency()));
    assert!(controller.is_active(& idResidency("a")));
    assert_eq!(controller.active_count(), 1);
    assert!(controller.is_resident(& idResidency("a"), EntryId(2)));
    assert!(! controller.is_resident(& idResidency("a"), EntryId(9)));
}
