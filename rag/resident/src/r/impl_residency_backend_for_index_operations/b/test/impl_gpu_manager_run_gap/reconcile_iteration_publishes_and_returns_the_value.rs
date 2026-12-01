use crate::f::ensure_report::EnsureReport;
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
fn reconcile_iteration_publishes_and_returns_the_value() {
    let r = rigIndexOps(MIBIndex);
    r.put(1..=3);
    let out = r
        .ops
        .reconcile_iteration(|_, queue| {
            assert!(queue.is_empty());
            r.gpu.ensure(&r.range(1..=3))?;
            Ok(5)
        });
    assert_eq!(out, Ok(5));
    assert!(r.queue.is_empty());
    assert_eq!(r.gpu.segment_count(), 1);
}
