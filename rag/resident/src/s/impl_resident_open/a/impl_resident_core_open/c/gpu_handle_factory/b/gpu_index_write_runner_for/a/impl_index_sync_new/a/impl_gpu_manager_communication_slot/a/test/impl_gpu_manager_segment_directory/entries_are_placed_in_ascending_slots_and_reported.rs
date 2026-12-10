use crate::a::addr::Addr;
use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::c::loaded_binding::LoadedBinding;
use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::slot_bytes_fixture::SLOT_BYTESFixture;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::ids_ensure::idsEnsure;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::vector_fixture::vectorFixture;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn entries_are_placed_in_ascending_slots_and_reported() {
    let f = FixtureFixture::new();
    for id in [3u64, 1, 2] {
        f.put(id, 2, id as f32);
    }
    let report = f.manager.ensure(&set(&[1, 2, 3])).unwrap();
    assert_eq!(idsEnsure(& report.loaded), vec![1, 2, 3]);
    assert_eq!(report.bytes_moved, 3 * SLOT_BYTESFixture);
    assert_eq!(report.segments_created, 1);
    assert!(report.failed.is_empty());
    assert!(report.absent_in_index.is_empty());
    assert!(report.already_resident.is_empty());
    let queued = f.queue.drain();
    assert_eq!(queued.len(), 1);
    let seg = &queued[0];
    let placed: Vec<(u64, u32)> = seg
        .bindings
        .iter()
        .map(|b| (b.entry.entry.0, b.slot.0))
        .collect();
    assert_eq!(placed, vec![(1, 0), (2, 1), (3, 2)]);
    for binding in &seg.bindings {
        assert_eq!(binding.stamp, f.stamp_of(binding.entry.entry.0));
        assert_eq!(binding.entry.section, 0);
    }
    let addr = seg.assignment.device_addr(SlotKernel(1)).unwrap();
    assert_eq!(f.services.read_device(addr.0, SLOT_BYTESFixture as usize), vectorFixture(2, 2.0));
    assert!(seg.writer.is_some());
}
