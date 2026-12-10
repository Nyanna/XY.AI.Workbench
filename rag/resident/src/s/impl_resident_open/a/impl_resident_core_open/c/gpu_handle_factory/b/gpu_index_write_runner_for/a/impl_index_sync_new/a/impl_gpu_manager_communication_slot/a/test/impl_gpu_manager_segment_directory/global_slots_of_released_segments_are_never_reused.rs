use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::r::impl_residency_backend_for_index_operations::a::released_segment::ReleasedSegment;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::slots_per_segment::SLOTS_PER_SEGMENT;
use crate::a::segment_id::SegmentId;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;
use std::option::Option::Some;

#[test]
fn global_slots_of_released_segments_are_never_reused() {
    let f = FixtureFixture::new();
    f.resident(SLOTS_PER_SEGMENT as u64);
    f.manager.release_segment(SegmentId(0)).unwrap();
    f.put(100, 2, 1.0);
    f.manager.ensure(&set(&[100])).unwrap();
    f.publish_queued();
    f.apply();
    assert_eq!(f.manager.global_slot_of(EntryId(100)), Some(SLOTS_PER_SEGMENT));
    assert_eq!(f.manager.segment_ids(), vec![SegmentId(1)]);
}
