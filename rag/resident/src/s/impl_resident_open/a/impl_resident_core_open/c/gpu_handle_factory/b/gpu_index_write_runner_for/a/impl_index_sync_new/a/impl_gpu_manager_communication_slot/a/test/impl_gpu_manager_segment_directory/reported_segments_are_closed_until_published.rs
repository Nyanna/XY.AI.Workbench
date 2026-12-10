use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::c::loaded_binding::LoadedBinding;
use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;
use std::ops::Index;

#[test]
fn reported_segments_are_closed_until_published() {
    let f = FixtureFixture::new();
    f.put(1, 2, 1.0);
    f.put(2, 2, 2.0);
    f.manager.ensure(&set(&[1])).unwrap();
    f.manager.ensure(&set(&[2])).unwrap();
    let queued = f.queue.drain();
    assert_eq!(queued.len(), 2);
    assert_eq!(queued[0].bindings.len(), 1);
    assert_eq!(queued[1].bindings.len(), 1);
}
