use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::loaded_queue::LoadedQueue;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::ids_placement::idsPlacement;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;
use std::option::Option::Some;

#[test]
fn free_slots_of_a_published_segment_are_filled_first() {
    let f = FixtureFixture::new();
    f.resident(3);
    f.put(4, 2, 4.0);
    let report = f.manager.ensure(&set(&[4])).unwrap();
    assert_eq!(idsPlacement(& report.loaded), vec![4]);
    assert_eq!(report.segments_created, 0);
    assert!(f.queue.is_empty());
    assert_eq!(f.manager.pending_updates(), 1);
    f.apply();
    assert_eq!(f.manager.global_slot_of(EntryId(4)), Some(3));
}
