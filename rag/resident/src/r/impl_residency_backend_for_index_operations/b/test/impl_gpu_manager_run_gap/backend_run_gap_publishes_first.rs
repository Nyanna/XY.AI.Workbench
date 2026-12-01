use crate::f::ensure_report::EnsureReport;
use crate::c::entry_set::EntrySet;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::mib_index::MIBIndex;
use crate::e::residency_backend::ResidencyBackend;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops::RigIndexOps;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::rig_index_ops_fn::rigIndexOps;

#[test]
fn backend_run_gap_publishes_first() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    r.gpu.ensure(&r.range(1..=3)).unwrap();
    assert_eq!(r.queue.len(), 1);
    assert!(r.ops.run_gap() >= 1);
    assert!(r.queue.is_empty());
    assert_eq!(r.gpu.segment_count(), 1);
}
