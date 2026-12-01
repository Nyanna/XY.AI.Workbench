use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
use crate::h::impl_index_manager_status::a::manager_status::ManagerStatus;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::id_residency::idResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::manager_residency::managerResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::setup_residency::setupResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::spec_residency::specResidency;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn register_is_lazy() {
    let (factory, controller) = setupResidency();
    let mgr = managerResidency("a");
    controller.register(idResidency("a"), Arc::clone(&mgr), specResidency()).unwrap();
    assert_eq!(factory.create_calls.load(Ordering::SeqCst), 0);
    assert_eq!(controller.registered_count(), 1);
    assert_eq!(controller.active_count(), 0);
    assert!(! controller.is_active(& idResidency("a")));
    assert!(! controller.is_resident(& idResidency("a"), EntryId(1)));
    let status = mgr.status();
    assert!(! status.attached);
    assert!(! status.active);
}
