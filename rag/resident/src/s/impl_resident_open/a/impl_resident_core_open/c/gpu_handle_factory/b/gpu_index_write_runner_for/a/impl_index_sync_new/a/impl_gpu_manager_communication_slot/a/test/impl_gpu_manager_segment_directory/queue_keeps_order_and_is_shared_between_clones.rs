use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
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
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn queue_keeps_order_and_is_shared_between_clones() {
    let f = FixtureFixture::new();
    for id in 1..=20 {
        f.put(id, 2, id as f32);
    }
    let wanted: Vec<u64> = (1..=20).collect();
    let report = f.manager.ensure(&set(&wanted)).unwrap();
    assert_eq!(report.segments_created, 3);
    let clone = f.queue.clone();
    assert_eq!(clone.len(), 3);
    assert!(!f.queue.is_empty());
    let drained = clone.drain();
    let firsts: Vec<u64> = drained.iter().map(|s| s.bindings[0].entry.entry.0).collect();
    assert_eq!(firsts, vec![1, 9, 17]);
    assert!(f.queue.is_empty());
    assert!(f.queue.drain().is_empty());
}
