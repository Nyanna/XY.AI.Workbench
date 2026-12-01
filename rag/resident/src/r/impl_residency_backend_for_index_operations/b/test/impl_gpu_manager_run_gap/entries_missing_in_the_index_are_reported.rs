use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::ids_ensure::idsEnsure;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;

#[test]
fn entries_missing_in_the_index_are_reported() {
    let f = FixtureFixture::new();
    f.put(1, 2, 1.0);
    let report = f.manager.ensure(&set(&[1, 99])).unwrap();
    assert_eq!(idsEnsure(& report.loaded), vec![1]);
    assert_eq!(idsEnsure(& report.absent_in_index), vec![99]);
}
