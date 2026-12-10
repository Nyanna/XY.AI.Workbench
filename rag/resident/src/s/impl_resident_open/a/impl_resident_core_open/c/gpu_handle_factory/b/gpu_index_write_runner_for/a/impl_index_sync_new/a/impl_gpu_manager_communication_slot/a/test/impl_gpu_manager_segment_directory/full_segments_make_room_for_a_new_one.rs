use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::slots_per_segment::SLOTS_PER_SEGMENT;
use crate::a::segment_id::SegmentId;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;
use std::option::Option::Some;

#[test]
fn full_segments_make_room_for_a_new_one() {
    let f = FixtureFixture::new();
    f.resident(SLOTS_PER_SEGMENT as u64);
    f.put(9, 2, 9.0);
    let report = f.manager.ensure(&set(&[9])).unwrap();
    assert_eq!(report.segments_created, 1);
    assert_eq!(f.queue.len(), 1);
    f.publish_queued();
    f.apply();
    assert_eq!(f.manager.global_slot_of(EntryId(9)), Some(SLOTS_PER_SEGMENT));
}
