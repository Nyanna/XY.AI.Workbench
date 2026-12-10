use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::d::index::Index;
use crate::h::loaded_queue::LoadedQueue;
use crate::r::impl_residency_backend_for_index_operations::a::reconcile_outcome::ReconcileOutcome;
use crate::b::reconciliation::Reconciliation;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;

#[test]
fn the_iteration_never_loads_non_resident_entries() {
    let f = FixtureFixture::new();
    for id in 1..=5 {
        f.put(id, 2, id as f32);
    }
    let before = f.index.stamps();
    let outcome = f.manager.reconcile_iteration().unwrap().unwrap();
    assert!(outcome.reconciliation.clean);
    assert!(f.queue.is_empty());
    assert_eq!(f.index.stamps(), before);
    assert_eq!(f.manager.pending_updates(), 0);
    assert_eq!(f.manager.segment_count(), 0);
}
