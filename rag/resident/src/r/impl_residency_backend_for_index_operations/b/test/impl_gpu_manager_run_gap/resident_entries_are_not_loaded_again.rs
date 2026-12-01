use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::all_ensure::allEnsure;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::ids_ensure::idsEnsure;

#[test]
fn resident_entries_are_not_loaded_again() {
    let f = FixtureFixture::new();
    f.resident(3);
    let report = f.manager.ensure(&allEnsure(3)).unwrap();
    assert!(report.loaded.is_empty());
    assert_eq!(idsEnsure(& report.already_resident), vec![1, 2, 3]);
    assert_eq!(report.segments_created, 0);
    assert_eq!(report.bytes_moved, 0);
    assert!(f.queue.is_empty());
}
