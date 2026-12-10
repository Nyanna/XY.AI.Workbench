use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::d::residency_directory::ResidencyDirectory;
use crate::b::slot_ref::SlotRef;
use crate::m::slot_updates::SlotUpdates;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::queued::queued;

#[test]
fn the_adapter_reports_and_applies_the_queue() {
    let f = FixtureFixture::new();
    queued(&f, 3);
    let mut updates = f.manager.slot_updates();
    assert_eq!(updates.depth(), 3);
    assert!(updates.is_pending(EntryId(1)));
    assert!(!updates.is_pending(EntryId(9)));
    let applied = {
        let directory = lock(f.services.residency());
        updates.apply(&directory)
    };
    assert_eq!(applied, UpdateOutcome { applied: 3 });
    assert_eq!(updates.depth(), 0);
    assert!(f.manager.slot_of(EntryId(3)).is_some());
}
