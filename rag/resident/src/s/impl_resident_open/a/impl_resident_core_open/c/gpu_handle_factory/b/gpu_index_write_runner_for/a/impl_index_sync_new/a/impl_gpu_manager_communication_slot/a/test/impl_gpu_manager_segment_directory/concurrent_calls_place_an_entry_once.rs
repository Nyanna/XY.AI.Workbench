use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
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
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::all_ensure::allEnsure;
use std::iter::Iterator;

#[test]
fn concurrent_calls_place_an_entry_once() {
    let f = FixtureFixture::new();
    for id in 1..=16 {
        f.put(id, 2, id as f32);
    }
    let wanted = allEnsure(16);
    let (a, b) = std::thread::scope(|scope| {
        let first = scope.spawn(|| f.manager.ensure(&wanted).unwrap());
        let second = scope.spawn(|| f.manager.ensure(&wanted).unwrap());
        (first.join().unwrap(), second.join().unwrap())
    });
    assert_eq!(a.loaded.len() + b.loaded.len(), 16);
    let placed: usize = f.queue.drain().iter().map(|s| s.bindings.len()).sum();
    assert_eq!(placed, 16);
}
