use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::r::impl_residency_backend_for_index_operations::a::gap_report_types::GapReportTypes;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::loaded_queue::LoadedQueue;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::slots_per_segment::SLOTS_PER_SEGMENT;
use crate::a::segment_id::SegmentId;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::vector_fixture::vectorFixture;

#[test]
fn reload_into_another_segment_hides_the_old_slot_in_the_gap() {
    let f = FixtureFixture::new();
    f.resident(SLOTS_PER_SEGMENT as u64);
    let old = f.manager.slot_of(EntryId(1)).unwrap();
    f.put(1, 2, 100.0);
    let outcome = f.manager.reconcile_iteration().unwrap().unwrap();
    assert_eq!(outcome.reloaded, 1);
    assert_eq!(f.queue.len(), 1);
    f.publish_queued();
    f.apply();
    let now = f.manager.slot_of(EntryId(1)).unwrap();
    assert_eq!(now.segment, SegmentId(1));
    assert!(f.is_valid(old));
    assert_eq!(f.manager.run_gap().slots_hidden, 1);
    assert!(! f.is_valid(old));
    assert_eq!(f.device_bytes(now), vectorFixture(2, 100.0));
}
