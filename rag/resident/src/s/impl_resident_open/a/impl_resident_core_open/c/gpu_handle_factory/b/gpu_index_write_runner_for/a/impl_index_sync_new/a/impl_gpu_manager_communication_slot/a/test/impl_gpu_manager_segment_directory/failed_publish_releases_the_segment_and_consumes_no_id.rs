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
use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_id::SegmentId;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::switch_sink::SwitchSink;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::wanted::wanted;
use std::sync::atomic::Ordering;

#[test]
fn failed_publish_releases_the_segment_and_consumes_no_id() {
    let f = FixtureFixture::new();
    for id in 1..=3 {
        f.put(id, 2, id as f32);
    }
    f.manager.ensure(&wanted(3)).unwrap();
    let seg = f.queue.drain().pop().unwrap();
    f.services.sink.fail.store(true, Ordering::SeqCst);
    let err = f.manager.publish_segment(seg).unwrap_err();
    assert!(matches!(err, GpuManagerError::Publish(TableSwapError::Write(_))));
    assert_eq!(f.services.arena().stats().live_segments, 0);
    assert_eq!(f.manager.segment_count(), 0);
    assert_eq!(f.manager.pending_updates(), 0);
    f.services.sink.fail.store(false, Ordering::SeqCst);
    let report = f.manager.ensure(&wanted(3)).unwrap();
    assert_eq!(report.loaded.len(), 3);
    assert_eq!(f.publish_queued(), vec![SegmentId(0)]);
}
