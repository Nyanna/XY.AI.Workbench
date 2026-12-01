use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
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
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::manager_residency::managerResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::registered::registered;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::spec_residency::specResidency;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

#[test]
fn unregister_shuts_backend_down() {
    let (factory, controller) = registered(&["a"]);
    controller.ensure(&idResidency("a"), &Scope::All).unwrap();
    let backend = factory.backend(&idResidency("a"));
    backend.shutdown_count.store(5, Ordering::SeqCst);
    assert_eq!(controller.unregister(& idResidency("a")), Ok(5));
    assert_eq!(backend.shutdown_calls.load(Ordering::SeqCst), 1);
    assert_eq!(controller.registered_count(), 0);
    assert_eq!(controller.active_count(), 0);
    assert_eq!(
        controller.ensure(& idResidency("a"), & Scope::All),
        Err(ResidencyErrorResidency::UnknownIndex(idResidency("a")))
    );
    controller.register(idResidency("a"), managerResidency("a"), specResidency()).unwrap();
}
