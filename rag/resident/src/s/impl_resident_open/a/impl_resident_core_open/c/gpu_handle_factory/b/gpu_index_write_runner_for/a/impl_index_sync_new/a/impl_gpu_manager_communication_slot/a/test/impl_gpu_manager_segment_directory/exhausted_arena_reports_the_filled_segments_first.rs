use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::c::loaded_binding::LoadedBinding;
use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::all_ensure::allEnsure;
use std::iter::Iterator;

#[test]
fn exhausted_arena_reports_the_filled_segments_first() {
    let f = FixtureFixture::with_capacity(2048);
    for id in 1..=40 {
        f.put(id, 2, id as f32);
    }
    let err = f.manager.ensure(&allEnsure(40)).unwrap_err();
    assert!(matches!(err, GpuManagerError::Arena(SegmentArenaError::Exhausted { .. })));
    let placed: usize = f.queue.drain().iter().map(|s| s.bindings.len()).sum();
    assert!(placed > 0 && placed < 40);
    let again = f.manager.ensure(&allEnsure(40)).unwrap_err();
    assert!(
        matches!(again, GpuManagerError::Arena(SegmentArenaError::Exhausted { .. }))
    );
    assert!(f.queue.is_empty());
}
