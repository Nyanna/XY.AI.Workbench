use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::segment_id::SegmentId;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::set::set;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn queued(f: &FixtureFixture, count: u64) {
    for id in 1..=count {
        f.put(id, 2, id as f32);
    }
    let list: Vec<u64> = (1..=count).collect();
    f.manager.ensure(&set(&list)).unwrap();
    f.publish_queued();
}
