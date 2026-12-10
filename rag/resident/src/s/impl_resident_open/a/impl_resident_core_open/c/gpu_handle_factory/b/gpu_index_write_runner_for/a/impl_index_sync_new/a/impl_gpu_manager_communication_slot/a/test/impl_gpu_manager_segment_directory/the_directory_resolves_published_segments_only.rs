use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::r::impl_residency_backend_for_index_operations::a::released_segment::ReleasedSegment;
use crate::f::segment_binding::SegmentBinding;
use crate::g::segment_directory::SegmentDirectory;
use crate::a::segment_id::SegmentId;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use std::option::Option::Some;

#[test]
fn the_directory_resolves_published_segments_only() {
    let f = FixtureFixture::new();
    f.resident(3);
    let directory = f.manager.segment_directory();
    let binding = directory.binding(SegmentId(0)).unwrap();
    assert_eq!(
        binding.assignment.lookup(SlotKernel(0)),
        Some(EntryRef { entry: EntryId(1), section: 0 })
    );
    assert!(binding.states.is_valid(SlotKernel(0)));
    assert!(directory.binding(SegmentId(5)).is_none());
    f.manager.release_segment(SegmentId(0)).unwrap();
    assert!(directory.binding(SegmentId(0)).is_none());
}
