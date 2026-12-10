use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::payload_ref::PayloadRef;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::c::update::Update;
use crate::d::update_queue::UpdateQueue;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::payload::payload;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::vector_fixture::vectorFixture;

#[test]
fn write_many_binds_gpu_built_entries() {
    let f = FixtureFixture::new();
    f.resident(2);
    let slot = f.fill_slot(100);
    let mirrored = f.manager.mirrored_index().unwrap();
    let written = mirrored
        .write_many(&[(EntryId(100), payload(&vectorFixture(1, 1.0)))])
        .unwrap();
    let update = f.services.updates().get(EntryId(100)).unwrap();
    assert_eq!((update.slot, update.stamp), (slot, written[0].1));
}
