use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
use crate::b::reconciliation::Reconciliation;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::vector_fixture::vectorFixture;
use std::option::Option::None;

#[test]
fn changed_entries_move_to_a_new_slot() {
    let f = FixtureFixture::new();
    f.resident(3);
    let old = f.manager.slot_of(EntryId(1)).unwrap();
    let changed = f.put(1, 2, 100.0);
    let outcome = f.manager.reconcile_iteration().unwrap().unwrap();
    assert_eq!(outcome.reconciliation.reload, vec![EntryId(1)]);
    assert_eq!(outcome.reloaded, 1);
    assert_eq!(f.manager.pending_updates(), 1);
    assert!(! f.is_valid(old));
    f.apply();
    let now = f.manager.slot_of(EntryId(1)).unwrap();
    assert_ne!(now, old);
    assert_eq!(f.device_bytes(now), vectorFixture(2, 100.0));
    assert_eq!(lock(f.services.residency()).get(EntryId(1)).unwrap().stamp, changed);
    assert_eq!(f.manager.entry_at_global_slot(0), None);
    let again = f.manager.reconcile_iteration().unwrap().unwrap();
    assert!(again.reconciliation.clean);
}
