use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::all_ensure::allEnsure;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::ids_ensure::idsEnsure;

#[test]
fn stale_resident_entries_are_left_to_reconcile() {
    let f = FixtureFixture::new();
    f.resident(2);
    f.put(1, 2, 99.0);
    let report = f.manager.ensure(&allEnsure(2)).unwrap();
    assert!(report.loaded.is_empty());
    assert_eq!(idsEnsure(& report.already_resident), vec![1, 2]);
}
