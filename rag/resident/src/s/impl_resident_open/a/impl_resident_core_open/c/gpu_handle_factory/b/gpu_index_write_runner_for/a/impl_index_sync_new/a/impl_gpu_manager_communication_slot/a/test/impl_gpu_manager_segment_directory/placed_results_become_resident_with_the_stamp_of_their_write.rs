use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::n::impl_gpu_manager_write_back::a::mirror_item::MirrorItem;
use crate::n::impl_gpu_manager_write_back::a::mirror_report::MirrorReport;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::c::update::Update;
use crate::a::update_kind::UpdateKind;
use crate::d::update_queue::UpdateQueue;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::item_fn::item;
use crate::a::lock::lock;
use std::ops::Index;
use std::option::Option::Some;

#[test]
fn placed_results_become_resident_with_the_stamp_of_their_write() {
    let f = FixtureFixture::new();
    f.resident(2);
    let slot = f.fill_slot(100);
    let report = f.manager.write_back(&[item(100, 1, 3.0, Some(slot))]).unwrap();
    let stamp = report.written[0].1;
    let update = f.services.updates().get(EntryId(100)).unwrap();
    assert_eq!((update.kind, update.slot, update.stamp), (UpdateKind::Bind, slot, stamp));
    assert!(f.manager.slot_of(EntryId(100)).is_none());
    f.apply();
    assert_eq!(f.manager.slot_of(EntryId(100)), Some(slot));
    assert_eq!(lock(f.services.residency()).get(EntryId(100)).unwrap().stamp, stamp);
}
