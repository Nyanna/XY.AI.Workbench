use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::payload::payload;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::vector_fixture::vectorFixture;

#[test]
fn entries_without_a_slot_get_no_bind() {
    let f = FixtureFixture::new();
    f.resident(2);
    let mirrored = f.manager.mirrored_index().unwrap();
    mirrored.write(EntryId(7), payload(&vectorFixture(1, 1.0))).unwrap();
    mirrored
        .write_many(&[(EntryId(8), payload(&vectorFixture(1, 1.0)))])
        .unwrap();
    assert_eq!(f.manager.pending_updates(), 0);
    assert!(f.index.stamp(EntryId(7)).is_some());
    assert!(f.index.stamp(EntryId(8)).is_some());
}
