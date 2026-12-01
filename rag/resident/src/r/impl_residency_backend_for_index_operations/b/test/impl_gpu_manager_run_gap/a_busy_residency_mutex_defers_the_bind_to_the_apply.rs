use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::payload_ref::PayloadRef;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::m::slot_updates::SlotUpdates;
use crate::a::stamp::Stamp;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
use crate::a::lock::lock;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::payload::payload;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::vector_fixture::vectorFixture;

#[test]
fn a_busy_residency_mutex_defers_the_bind_to_the_apply() {
    let f = FixtureFixture::new();
    f.resident(2);
    let slot = f.fill_slot(100);
    let mirrored = f.manager.mirrored_index().unwrap();
    let held = lock(f.services.residency());
    let stamp = mirrored.write(EntryId(100), payload(&vectorFixture(1, 1.0))).unwrap();
    assert_eq!(f.manager.pending_updates(), 0);
    let mut updates = f.manager.slot_updates();
    assert_eq!(updates.apply(&held).applied, 1);
    let resident = held.get(EntryId(100)).unwrap();
    assert_eq!((resident.slot, resident.stamp), (slot, stamp));
}
