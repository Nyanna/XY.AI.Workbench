use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::d::residency_directory::ResidencyDirectory;
use crate::b::slot_ref::SlotRef;
use crate::m::slot_updates::SlotUpdates;
use crate::e::update_applier::UpdateApplier;
use crate::a::update_outcome::UpdateOutcome;
use crate::a::lock::lock;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::queued::queued;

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
