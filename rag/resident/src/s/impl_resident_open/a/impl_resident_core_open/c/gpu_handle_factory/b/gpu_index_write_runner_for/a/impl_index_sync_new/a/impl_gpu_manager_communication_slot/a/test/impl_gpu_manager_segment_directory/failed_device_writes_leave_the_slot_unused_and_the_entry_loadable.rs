use crate::f::allocator::Allocator;
use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::c::loaded_binding::LoadedBinding;
use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::g::segment_arena::SegmentArena;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::a::slot_kernel::SlotKernel;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::all_ensure::allEnsure;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::ids_ensure::idsEnsure;
use std::iter::Iterator;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn failed_device_writes_leave_the_slot_unused_and_the_entry_loadable() {
    let f = FixtureFixture::new();
    for id in 1..=3 {
        f.put(id, 2, id as f32);
    }
    f.services.fail_visible.store(true, Ordering::SeqCst);
    let report = f.manager.ensure(&allEnsure(3)).unwrap();
    assert!(report.loaded.is_empty());
    assert_eq!(report.failed.len(), 3);
    assert!(
        report.failed.iter().all(| (_, e) | matches!(e, GpuManagerError::Memory(_)))
    );
    assert_eq!(report.segments_created, 0);
    assert!(f.queue.is_empty());
    f.services.fail_visible.store(false, Ordering::SeqCst);
    let report = f.manager.ensure(&allEnsure(3)).unwrap();
    assert_eq!(idsEnsure(& report.loaded), vec![1, 2, 3]);
    assert_eq!(report.segments_created, 1);
    assert_eq!(f.services.arena().stats().live_segments, 1);
    let seg = f.queue.drain().pop().unwrap();
    let slots: Vec<u32> = seg.bindings.iter().map(|b| b.slot.0).collect();
    assert_eq!(slots, vec![3, 4, 5]);
}
