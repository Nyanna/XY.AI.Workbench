use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;
use std::result::Result::Ok;

#[test]
fn load_publishes_the_reported_segments_on_success() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    let report = r.ops.load(|_, _| Ok(r.gpu.ensure(&r.range(1..=3))?)).unwrap();
    assert_eq!(report.loaded.len(), 3);
    assert!(r.queue.is_empty());
    assert_eq!(r.gpu.segment_count(), 1);
}
