use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::loaded_queue::LoadedQueue;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::ids_ensure::idsEnsure;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;

#[test]
fn entries_waiting_for_publication_count_as_present() {
    let f = FixtureFixture::new();
    for id in 1..=3 {
        f.put(id, 2, id as f32);
    }
    f.manager.ensure(&set(&[1, 2])).unwrap();
    let second = f.manager.ensure(&set(&[1, 2, 3])).unwrap();
    assert_eq!(idsEnsure(& second.loaded), vec![3]);
    assert_eq!(idsEnsure(& second.already_resident), vec![1, 2]);
    assert_eq!(second.segments_created, 1);
    assert_eq!(f.queue.len(), 2);
}
